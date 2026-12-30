"""Reproduce the fixed-column screen and its separate U4 packet regression."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import challenge_reference
import challenge_scoring
import crossing_reference
import crossing_scoring
import detail_reference
import detail_scoring
import patch_reference
import patch_scoring
from check_reduced import independent
from measure_challenge import SCALES, binary, consistent, discrepancies
from measure_detail import REPORTS, archive, digest
from measure_region import failures, read_probes
from reduced_motion import motion
from reduced_preflight import preflight
from uniform_packet import replay


PACKETS = {
    "lower": (challenge_reference, challenge_scoring),
    "higher": (detail_reference, detail_scoring),
    "crossing": (crossing_reference, crossing_scoring),
    "original": (patch_reference, patch_scoring),
}
CONTROLS = {"cubic": 3, "quintic": 5}
FROZEN = "ecab36579e5f47670d0bfbba2c8ccd9bd85d58a4"


def verify(root):
    controls = preflight()
    if controls != json.loads((REPORTS / "reduced-controls.json").read_bytes()):
        raise ValueError("Frozen column or control mismatch")
    for shear in (None, False, "0", 0j, np.nan, np.inf, -0.5, 0.5):
        try:
            motion("crossing", "O", "reduced", shear=shear)
        except ValueError:
            continue
        raise ValueError("Unsupported shear accepted")
    baseline = subprocess.check_output([
        sys.executable, "-I", "-B", str(HERE / "measure_detail.py"),
        "--archive", str(root / "higher"),
    ])
    if baseline != (REPORTS / "detail-results.json").read_bytes():
        raise ValueError("Original higher and lower reports must reproduce")
    return controls["column"]["sign_status"]


def prior(root, packet, geometry, kind, observed, failed):
    if kind not in CONTROLS or packet == "crossing":
        return None
    degree = CONTROLS[kind]
    if packet == "original":
        old = replay(geometry, f"odd-{degree}", shear=0)
        expected = {key: np.column_stack([old[p][key] for p in ("U", "D")]) for key in SCALES}
        expected["time"] = patch_reference.times(geometry)
        signal = patch_scoring._score(geometry, expected, patch_reference.probe_reference(geometry))
    else:
        directory = root / "higher"
        if packet == "lower":
            directory /= "regression"
        name = "packet" if packet == "lower" else "detail"
        report = json.loads((REPORTS / f"{name}-results.json").read_bytes())
        match, = [r for r in report["runs"]
                  if r["degree"] == degree and r["signal"]["geometry"] == geometry]
        expected = read_probes(directory / f"{geometry}{degree}.bin", match["probe_sha256"])
        signal = match["signal"]
    errors = discrepancies(observed, expected)
    if not consistent(errors) or not np.array_equal(expected["time"], observed["time"]):
        raise ValueError(f"Historical control mismatch {packet} {geometry} {kind}")
    if failures(signal) != failed:
        raise ValueError(f"Historical gate mismatch {packet} {geometry} {kind}")
    return errors


def check_probes(observed, expected):
    if not np.array_equal(observed["time"], expected["time"]):
        raise ValueError("Independent save mismatch")
    errors = discrepancies(observed, expected)
    if not consistent(errors):
        raise ValueError(f"Independent probe mismatch {errors}")
    fault = observed["p"].copy()
    fault[-1, 1] += 1e-6
    if consistent(discrepancies({**observed, "p": fault}, expected)):
        raise ValueError("Missed altered pressure")
    return errors


def measure(root, packet, geometry, kind):
    print(packet, geometry, kind, file=sys.stderr, flush=True)
    ref, scorer = PACKETS[packet]
    time, eta, q, p = motion(packet, geometry, kind, shear=0)
    grid = ref.grid(geometry)
    if not np.array_equal(time, ref.times(geometry)):
        raise ValueError("Candidate saved times")
    fields = {"eta": eta, "q": q, "p": p}
    for values in fields.values():
        if (values.shape != (len(time), len(grid)) or values.dtype != np.float64
                or not np.isfinite(values).all()):
            raise ValueError("Missing or invalid native field")
    initial = ref.fields(grid, time[:1], geometry)
    launch = {
        key: float(np.max(np.abs(fields[key][0] - initial[key][0])) / SCALES[key])
        for key in ("eta", "q")
    }
    if not max(launch.values()) <= 1e-10:
        raise ValueError("Launch disagreement")
    if packet == "original":
        pressure = np.column_stack([ref.probe(p, x) for x in ref.PROBES])
        probes = scorer.observed_from_native(geometry, eta, q, pressure, time=time)
        signal = scorer._score(geometry, probes, ref.probe_reference(geometry))
    else:
        probes = scorer.observed_from_native(geometry, eta, q, p, time=time)
        signal = scorer.score_native(geometry, eta, q, p, time=time)
        if signal["status"] not in ("passed", "failed"):
            raise ValueError("Inconclusive scorer")
    errors = check_probes(probes, independent(packet, geometry, kind))
    failed = failures(signal)
    old = prior(root, packet, geometry, kind, probes, failed)
    name = f"{packet}-{geometry}-{kind}"
    record = {
        "packet": packet, "kind": kind, "geometry": geometry, "native_shape": list(eta.shape),
        "native_sha256": {key: sha256(binary(x)).hexdigest() for key, x in fields.items()},
        "probe_sha256": archive(root / f"{name}.bin", [time, *(probes[key] for key in SCALES)]),
        "launch_scaled_errors": launch, "independent_scaled_errors": errors,
        "regression_scaled_errors": old, "last_pressure_fault_rejected": True,
        "failed_gates": failed, "signal": signal,
    }
    (root / f"{name}.json").write_text(json.dumps(record, sort_keys=True, allow_nan=False, indent=2))
    print("Misses", failed, file=sys.stderr, flush=True)
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path, help="New directory for all probe archives")
    root = parser.parse_args().archive
    root.mkdir(exist_ok=False)
    signs = verify(root)
    kinds = (*CONTROLS, "reduced")
    runs = [measure(root, packet, geometry, kind) for packet in PACKETS
            for kind in kinds for geometry in ("O", "W")]
    passed = {kind: {packet: all(r["signal"]["passed"] for r in runs
                                 if (r["packet"], r["kind"]) == (packet, kind))
                     for packet in PACKETS} for kind in kinds}
    accepted = signs == "passed" and all(v for k, v in passed["reduced"].items() if k != "original")
    sources = ("reduced_motion", "check_reduced", "measure_reduced", "measure_region")
    data = {
        "scope": "Uniform signal and sign screen only. Original U4 regression reported separately.",
        "frozen_protocol": FROZEN, "preflight_sha256": digest(REPORTS / "reduced-controls.json"),
        "sha256": {name: digest(HERE / f"{name}.py") for name in sources},
        "prior_reports_reproduced": True, "unsupported_shear_refused": True,
        "reduced_signs": signs, "signals_passed": passed, "reduced_screen_passed": accepted, "runs": runs,
    }
    print(json.dumps(data, sort_keys=True, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

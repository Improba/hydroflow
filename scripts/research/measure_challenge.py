"""Reproduce the prospective uniform packet diagnostic and save full probe histories."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import challenge_reference as reference
from challenge_motion import motion
from challenge_scoring import observed_from_native, run_controls, score_native
from check_challenge import independent


SOURCES = ("challenge_reference", "challenge_scoring", "patch_reference", "patch_scoring",
           "uniform_packet", "challenge_motion", "check_challenge", "measure_challenge")
REPORTS = HERE.parents[1] / "validation" / "reports" / "research"
SCALES = {
    "eta": reference.A, "q": reference.A * np.sqrt(reference.G * reference.H),
    "p": reference.RHO * reference.G * reference.A, "right": reference.A, "left": reference.A,
}


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def binary(values):
    return np.ascontiguousarray(values, dtype="<f8").tobytes()


def reference_archive(archive, geometry):
    """Keep both complex elevation signals over the full horizon, including the opposite image."""
    time = reference.times(geometry)
    right, left = reference._probe_components(geometry)["eta"]
    records = np.column_stack([time, right.real, right.imag, left.real, left.imag])
    if not np.all(np.isfinite(records)):
        raise ValueError("Nonfinite reference envelope")
    path = archive / f"{geometry}-reference.bin"
    with path.open("xb") as stream:
        stream.write(binary(records))
    saved = np.fromfile(path, dtype="<f8").reshape(len(time), 9)
    for start, expected in ((1, right), (5, left)):
        signal = saved[:, start:start + 2] + 1j * saved[:, start + 2:start + 4]
        if not np.array_equal(signal, expected):
            raise ValueError("Complex reference archive failed verification")
    if not np.array_equal(time, saved[:, 0]):
        raise ValueError("Wrong saved times")
    return digest(path)


def discrepancies(probes, direct):
    values = {}
    for key, scale in SCALES.items():
        lhs, rhs = probes[key], direct[key]
        if lhs.shape != rhs.shape or lhs.shape != (len(probes["time"]), 2):
            raise ValueError(f"{key} probe coverage")
        diff = np.abs(lhs - rhs) / scale
        if not np.all(np.isfinite(diff)):
            raise ValueError(f"{key} nonfinite discrepancy")
        values[key] = [float(x) for x in diff.max(axis=0)]
    return values


def consistent(values):
    return max(max(pair) for pair in values.values()) <= 1e-10


def verify(probes, direct, geometry):
    errors = discrepancies(probes, direct)
    if not consistent(errors):
        raise ValueError(f"Independent replay disagrees {errors}")
    disturbed = probes["p"].copy()
    disturbed[-1, 1] += 0.001 * reference.A
    if consistent(discrepancies({**probes, "p": disturbed}, direct)):
        raise ValueError("Missed altered pressure sample")
    if geometry == "W":
        absent = probes["left"].copy()
        absent[probes["time"] >= 165, 0] = 0.0
        if consistent(discrepancies({**probes, "left": absent}, direct)):
            raise ValueError("Missed omitted return")
    return {
        "maximum_scaled_discrepancies_U_D": errors, "pressure_fault_rejected": True,
        "return_fault_rejected": True if geometry == "W" else None,
    }


def exercise(geometry, degree, archive):
    time, eta, q, p = motion(geometry, degree, shear=0)
    launch = reference.fields(reference.grid(geometry), [0], geometry)
    initial = {
        field: float(np.max(np.abs(values[0] - launch[field][0])))
        for field, values in (("eta", eta), ("q", q))
    }
    if not all(value <= 1e-11 for value in initial.values()):
        raise ValueError("Launch failed")
    probes = observed_from_native(geometry, eta, q, p, time=time)
    comparison = verify(probes, independent(geometry, degree), geometry)
    result = score_native(geometry, eta, q, p, time=time)
    if result["status"] not in ("passed", "failed"):
        raise ValueError("Inconclusive reference")
    records = np.column_stack([time, *(probes[name] for name in SCALES)])
    path = archive / f"{geometry}{degree}.bin"
    with path.open("xb") as stream:
        stream.write(binary(records))
    return {
        "degree": degree, "initial_maximum_SI": initial, "independent": comparison,
        "native_shape": list(eta.shape), "native_sha256": {
            name: sha256(binary(values)).hexdigest() for name, values in (("eta", eta), ("q", q), ("p", p))
        },
        "probe_sha256": digest(path), "signal": result,
    }


def preflight():
    checks = {"packet-reference": reference.self_check(), "packet-controls": run_controls()}
    if not checks["packet-reference"]["eligible"] or not checks["packet-controls"]["passed"]:
        raise ValueError("Inconclusive preflight")
    for name, data in checks.items():
        if data != json.loads((REPORTS / f"{name}.json").read_text()):
            raise ValueError(f"Frozen {name} has changed")
    for value in (None, False, "0", 0.5, -0.5, float("nan")):
        try:
            motion("O", 3, shear=value)
        except ValueError:
            continue
        raise ValueError("Unsupported shear accepted")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path, help="New directory for probe series")
    args = parser.parse_args()
    preflight()
    args.archive.mkdir(exist_ok=False)
    references = {g: reference_archive(args.archive, g) for g in ("O", "W")}
    runs = [exercise(g, d, args.archive) for d in (3, 5) for g in ("O", "W")]
    print(json.dumps({
        "scope": "Uniform signal diagnostic only. No timing, transition or error controller.",
        "frozen_protocol": "9dc3743ab11434b19d63ead7d01a779633b41b90",
        "sha256": {name: digest(HERE / f"{name}.py") for name in SOURCES},
        "preflight_passed": True, "unsupported_shear_refused": True,
        "reference_archive_sha256": references,
        "runs": runs, "eligible_for_transition_study": [
            d for d in (3, 5) if all(r["signal"]["passed"] for r in runs if r["degree"] == d)
        ],
    }, indent=2, allow_nan=False, sort_keys=True))


if __name__ == "__main__":
    main()

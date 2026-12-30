"""Measure the frozen higher-band packet, retaining primary and explanatory runs separately."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import detail_reference as ref
import detail_scoring as scoring
from check_detail import independent
from detail_motion import motion
from measure_challenge import SCALES, binary, consistent, digest, discrepancies


REPORTS = HERE.parents[1] / "validation" / "reports" / "research"
SOURCES = ("patch_reference", "patch_scoring", "challenge_reference", "challenge_scoring",
           "challenge_motion", "uniform_packet", "check_challenge", "measure_challenge",
           "detail_reference", "detail_scoring", "detail_motion", "check_detail", "measure_detail")


def preflight(root):
    for name, result in (("reference", ref.self_check()), ("controls", scoring.run_controls())):
        frozen = json.loads((REPORTS / f"detail-{name}.json").read_bytes())
        if result != frozen or result.get("status") not in {"eligible", "passed"}:
            raise ValueError(f"Inconclusive {name}")
    regression = subprocess.check_output([
        sys.executable, "-I", "-B", str(HERE / "measure_challenge.py"),
        "--archive", str(root / "regression"),
    ])
    if regression != (REPORTS / "packet-results.json").read_bytes():
        raise ValueError("Q12-C did not reproduce")
    for value in (None, False, "0", 0.5, -0.5, float("nan")):
        try:
            motion("O", 3, shear=value)
        except ValueError:
            continue
        raise ValueError("Unsupported shear accepted")
    return sha256(regression).hexdigest()


def archive(path, columns):
    rows = np.column_stack(columns)
    with path.open("xb") as stream:
        stream.write(binary(rows))
    reread = np.fromfile(path, dtype="<f8").reshape(rows.shape)
    if not np.all(np.isfinite(rows)) or not np.array_equal(rows, reread):
        raise ValueError(f"Bad archive {path.name}")
    return digest(path)


def reference_archive(root, geometry):
    fields = ref.probe_components(geometry)
    columns = [ref.times(geometry)]
    for name in ("eta", "q", "p"):
        for signal in fields[name]:
            columns.extend((signal.real, signal.imag))
    return archive(root / f"{geometry}-reference.bin", columns)


def agreement(probes, geometry, degree):
    expected = independent(geometry, degree)
    errors = discrepancies(probes, expected)
    if not consistent(errors):
        raise ValueError(f"Independent replay disagrees {errors}")
    pressure = probes["p"].copy()
    pressure[-1, 1] += 0.001 * ref.A
    if consistent(discrepancies({**probes, "p": pressure}, expected)):
        raise ValueError("Missed altered pressure")
    if geometry == "W":
        left = probes["left"].copy()
        left[probes["time"] >= ref.PASSAGES["W"][-1][3], 0] = 0.0
        if consistent(discrepancies({**probes, "left": left}, expected)):
            raise ValueError("Missed absent return")
    return {"max_scaled_errors_U_D": errors, "pressure_fault_rejected": True,
            "return_fault_rejected": True if geometry == "W" else None}


def exact_errors(geometry, fields, time):
    errors = {}
    grid = ref.grid(geometry)
    for begin in range(0, len(time), 64):
        block = slice(begin, begin + 64)
        truth = ref.fields(grid, time[block], geometry)
        for key, values in fields.items():
            error = float(np.max(np.abs(truth[key] - values[block]))) / SCALES[key]
            if not error <= 1e-10:
                raise ValueError(f"Analytical limit mismatch in {key}")
            errors[key] = max(error, errors.get(key, 0.0))
    return errors


def measure(root, geometry, degree, horizontal=True, midpoint=True):
    time, eta, q, p = motion(geometry, degree, shear=0, horizontal=horizontal, midpoint=midpoint)
    fields = {"eta": eta, "q": q, "p": p}
    launch = ref.fields(ref.grid(geometry), [0], geometry)
    initial = {key: float(np.max(np.abs(fields[key][0] - launch[key][0]))) for key in ("eta", "q")}
    if not all(value <= 1e-11 for value in initial.values()):
        raise ValueError(f"Initial cell discrepancy {initial}")
    score = scoring.score_native(geometry, eta, q, p, time=time)
    if score["status"] not in ("passed", "failed"):
        raise ValueError("Inconclusive reference")
    if degree == "exact" and not horizontal and not midpoint:
        return exact_errors(geometry, fields, time)
    if degree == "exact" or not horizontal or not midpoint:
        return {
            "geometry": geometry, "degree": degree,
            "exact_space": not horizontal, "exact_time": not midpoint,
            "passages": [{
                "name": item["name"], "eta_l2": item["directional_eta"]["relative_l2"],
                "p_l2": item["raw_p"]["relative_l2"], "lag_s": item["directional_eta"]["lag_s"],
                "failed": [name for name, passed in item["gates"].items() if not passed],
            } for item in score["passages"]],
            "spurious_over_A": score["spurious_reflection"]["peak_error_over_a"],
        }
    probes = scoring.observed_from_native(geometry, eta, q, p, time=time)
    checks = agreement(probes, geometry, degree)
    path = root / f"{geometry}{degree}.bin"
    return {
        "degree": degree, "initial_maximum_SI": initial, "independent": checks,
        "native_shape": list(eta.shape),
        "native_sha256": {name: sha256(binary(x)).hexdigest() for name, x in fields.items()},
        "probe_sha256": archive(path, [time, *(probes[name] for name in SCALES)]),
        "signal": score,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path, help="New directory for all probe archives")
    root = parser.parse_args().archive
    root.mkdir(exist_ok=False)
    regression = preflight(root)
    geometries = ("O", "W")
    references = {g: reference_archive(root, g) for g in geometries}
    exact = {g: measure(root, g, "exact", False, False) for g in geometries}
    runs = [measure(root, g, d) for d in (3, 5) for g in geometries]
    diagnostics = [
        measure(root, g, d, x, t) for d in (3, 5) for g in geometries
        for x, t in ((True, False), (False, True), (False, False))
    ]
    diagnostics.extend(measure(root, g, "exact") for g in geometries)
    result = {
        "scope": "Uniform signal diagnostic, including both directions. No patch or timing evidence.",
        "frozen_protocol": "29b2a440e344c1e2db8496fcca1c07de86007f6e",
        "sha256": {name: digest(HERE / f"{name}.py") for name in SOURCES},
        "preflight_passed": True, "unsupported_shear_refused": True,
        "low_band_report_sha256": regression, "reference_archive_sha256": references,
        "all_exact_max_scaled_errors": exact, "runs": runs, "diagnostics_only": diagnostics,
        "qualifying_uniform_degrees": [
            d for d in (3, 5) if all(r["signal"]["passed"] for r in runs if r["degree"] == d)
        ],
    }
    print(json.dumps(result, indent=2, allow_nan=False, sort_keys=True))


if __name__ == "__main__":
    main()

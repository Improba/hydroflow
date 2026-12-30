"""Measure the retrospective phase-only correction against the frozen Q12-P histories."""

import argparse
import json
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from check_path import independent
import detail_reference as ref
from measure_region import REPORTS, digest, read_probes
from path_prediction import predict


HISTORY_LIMIT = 0.35
CONSISTENCY = 1e-10
LAYOUTS = ("east", "west")
PATHS = {"D": (20, 28), "U": (40, 56)}
BASELINE = "6ea66fcf66c1d77303878740a8c130de7e9b3863f0f501e624768776693762c9"


def records(root):
    path = REPORTS / "region-results.json"
    if digest(path) != BASELINE or digest(root.with_suffix(".json")) != BASELINE:
        raise ValueError("Full Q12-P reproduction required")
    report = json.loads(path.read_bytes())
    for name in ("region-controls.json", "region_motion.py", "measure_region.py"):
        prefix = REPORTS if name.endswith(".json") else HERE
        if digest(prefix / name) != report["sha256"][name]:
            raise ValueError(f"Changed input {name}")
    controls = json.loads((REPORTS / "region-controls.json").read_bytes())
    for name, expected in controls["higher_band"]["sources"].items():
        if digest(HERE / f"{name}.py") != expected:
            raise ValueError(f"Changed higher-band input {name}")
    wall = {}
    for run in report["runs"]:
        layout = run["layout"]
        geometry = run["geometry"]
        data = read_probes(root / f"{geometry}-{layout}.bin", run["probe_sha256"])
        if not np.array_equal(data["time"], ref.times(geometry)):
            raise ValueError("Missing or altered probe times")
        if geometry == "W":
            wall[layout] = data
    return wall


def close(name, actual, expected, scale=1):
    if actual.shape != expected.shape:
        raise ValueError(f"Shape mismatch for {name}")
    error = float(np.max(np.abs(actual - expected)) / scale)
    if not error <= CONSISTENCY:
        raise ValueError(f"Inconsistent {name} at {error}")
    return error


def phase(data, field, length):
    factors = np.expm1(1j * np.outer(data["delta_k"], np.atleast_1d(length)))
    correction = (data[field + "_modes"] @ factors).real
    result = data[field][:, None] + correction
    return result[:, 0] if np.ndim(length) == 0 else result


def compare(probe, data, length):
    check = independent(probe, length)
    if not np.array_equal(check["time"], data["time"]):
        raise ValueError("Verifier time mismatch")
    return {
        **{key: close(key, data[key], check[key]) for key in ("omega", "delta_k")},
        **{key: close(key, phase(data, key, length), check[key], ref.A) for key in ("left", "p")},
    }


def norm(x):
    result = float(np.linalg.norm(x))
    if not np.isfinite(result):
        raise ValueError("Nonfinite history")
    return result


def sweep(data, field, limit, exact):
    # Bound the scalar norm variation by the vector derivative's triangle bound.
    rate = np.abs(data[field + "_modes"]) @ np.abs(data["delta_k"])
    lipschitz = norm(rate) / norm(exact)
    grid = np.linspace(0, limit, limit * 16 + 1)
    errors = np.linalg.norm(phase(data, field, grid) - exact[:, None], axis=0) / norm(exact)
    low = float(np.min(errors))
    allowance = lipschitz * float(np.max(np.diff(grid))) / 2
    return {
        "interval_m": [0, limit], "grid_points": grid.size, "sample_min_relative_l2": low,
        "max_slope_per_m": lipschitz, "between_samples_allowance": allowance,
        "estimated_lower_bound": low - allowance,
        "estimated_lower_bound_above_gate": low - allowance > HISTORY_LIMIT,
    }


def diagnose(data, field, measured, exact, length, limit):
    magnitude = norm(exact)
    cubic = measured["cubic"]
    prediction = phase(data, field, length)
    opposite = phase(data, field, -length)
    result = {}
    for layout in LAYOUTS:
        observed = measured[layout]
        residual = norm(prediction - observed)
        change = norm(observed - cubic)
        if change == 0:
            raise ValueError("Unobservable change")
        result[layout] = {
            "measured_relative_l2": norm(observed - exact) / magnitude,
            "measured_change_over_reference": change / magnitude,
            "residual_over_reference": residual / magnitude,
            "residual_over_change": residual / change,
            "wrong_sign_residual_over_change": norm(opposite - observed) / change,
        }
    return {
        "zero_length_scaled_error": close(field, phase(data, field, 0), cubic, ref.A),
        "cubic_relative_l2": norm(cubic - exact) / magnitude,
        "prediction_relative_l2": norm(prediction - exact) / magnitude,
        "layouts": result, "length_diagnostic": sweep(data, field, limit, exact),
    }


def analyse(wall, probe):
    length, limit = PATHS[probe]
    data = predict(probe, shear=0)
    if not np.array_equal(data["k"], ref.spectrum()[0]) or not np.all(data["delta_k"] < 0):
        raise ValueError("Inconsistent cubic band or quintic root")
    truth = ref.probe_reference("W")
    column = tuple(ref.PROBES).index(probe)
    _, _, _, begin, end = next(row for row in ref.PASSAGES["W"] if row[1:3] == ("left", probe))
    rows = (truth["time"] >= begin) & (truth["time"] <= end)
    if not np.array_equal(data["time"], truth["time"][rows]):
        raise ValueError("Wrong saved history window")
    checks = {str(m): compare(probe, data, m) for m in (0, length, -length, limit)}
    result = {
        "independent_max_scaled_errors": checks, "window_s": [begin, end],
        "saves": int(rows.sum()), "nominal_enriched_m": length, "delta_k_per_m": data["delta_k"].tolist(),
    }
    for field in ("left", "p"):
        measured = {layout: saved[field][rows, column] for layout, saved in wall.items()}
        result[field] = diagnose(data, field, measured, truth[field][rows, column], length, limit)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path, help="Q12-P archive with sibling .json report")
    wall = records(parser.parse_args().archive)
    for shear in (None, False, "0", 0.2, -0.2, float("nan"), float("inf"), 0j):
        try:
            predict("U", shear=shear)
        except ValueError:
            continue
        raise ValueError("Unsupported shear accepted")
    sources = ("path_prediction", "check_path", "measure_path", "detail_reference")
    report = {
        "scope": "Retrospective phase-only wall return diagnostic. No physical layout bound.",
        "region_sha256": BASELINE, "unsupported_shear_refused": True,
        "sha256": {name: digest(HERE / f"{name}.py") for name in sources},
        "probes": {probe: analyse(wall, probe) for probe in PATHS},
    }
    print(json.dumps(report, indent=2, allow_nan=False, sort_keys=True))


if __name__ == "__main__":
    main()

"""Cross-check single-interface scattering by independent modal and native matching."""

from hashlib import sha256
import json
import math
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from check_junction import verify as native
from wave_junction import predict, verify as modal_checks


LIMIT = 1e-10
AMPLITUDES = ("R_left", "T_left", "R_right", "T_right")
DIAGNOSTICS = ("residual", "flux_error", "reciprocity_error", "unitarity_error")


def require(value, label):
    value = float(value)
    if not math.isfinite(value) or not 0 <= value <= LIMIT:
        raise ValueError(f"{label} failed at {value}")
    return value


def check_angle(j, theta):
    prescribed = 2 * math.pi * j / (128 * 16)
    return require(abs(theta / prescribed - 1), "cell angle")


def compare(j, left, right):
    mode = predict(j, left, right)
    direct = native(j, left, right)
    errors = {key: require(direct[key], key) for key in DIAGNOSTICS}
    for key in ("sigma", "nu", "theta_left", "theta_right"):
        errors[key] = require(abs(mode[key] - direct[key]) / mode[key], key)
    for key in AMPLITUDES:
        errors[key] = require(abs(mode[key] - direct[key]), key)
    for side in ("left", "right"):
        r, t = mode["R_" + side], mode["T_" + side]
        errors["balance_" + side] = require(abs(abs(r)**2 + abs(t)**2 - 1), "energy")
        if left == right:
            errors["uniform_" + side] = require(max(abs(r), abs(t - 1)), "uniform transmission")
    errors["reciprocity"] = require(abs(mode["T_left"] - mode["T_right"]), "transmission")
    if left == 3:
        errors["cubic_angle"] = check_angle(j, mode["theta_left"])
    row = {"j": j, "sigma": mode["sigma"], "nu": mode["nu"]}
    for key in AMPLITUDES:
        row[key] = [float(mode[key].real), float(mode[key].imag)]
    row["magnitudes"] = [abs(mode[key]) for key in ("R_left", "R_right")]
    return row, errors


def scan(left, right):
    rows, maxima = [], {}
    for j in range(18, 39):
        row, errors = compare(j, left, right)
        rows.append(row)
        for key, value in errors.items():
            maxima[key] = max(maxima.get(key, 0), value)
    return rows, maxima


def main():
    # Confusing the period in metres with the cell count changes the incident frequency.
    angle = 2 * math.pi * 28 / 128
    correct = predict(28)["theta_left"]
    check_angle(28, correct)
    try:
        check_angle(28, angle)
    except ValueError:
        pass
    else:
        raise ValueError("Missed the wrong cell angle")
    omitted = native(28, include_evanescent=False)
    residual = float(omitted["residual"])
    if not math.isfinite(residual) or residual <= LIMIT:
        raise ValueError("Dropping the near-field terms escaped the native residual check")
    controls = {str(d): scan(d, d)[1] for d in (3, 5)}
    checks = modal_checks()
    if not checks["passed"]:
        raise ValueError("Modal checks failed")
    rows, maxima = scan(3, 5)
    sources = ("wave_junction.py", "check_junction.py", "measure_junction.py")
    ranges = {}
    for i, side in enumerate(("left", "right")):
        values = [row["magnitudes"][i] for row in rows]
        ranges[side] = {"min": min(values), "max": max(values), "max_power_fraction": max(values)**2}
    report = {
        "reflection_magnitude_ranges": ranges,
        "magnitudes": "Reflection for left and right incidence, respectively.",
        "scope": "Single stationary junction, flux-normalised amplitudes at face zero",
        "sha256": {file: sha256((HERE / file).read_bytes()).hexdigest() for file in sources},
        "comparison_limit": LIMIT,
        "wrong_cell_angle_rejected": {"j": 28, "correct": correct, "wrong": angle},
        "negative_control": {"j": 28, "omitted_near_field_residual": residual, "rejected": True},
        "identical_orders_max_errors": controls,
        "modal": checks,
        "mixed_max_errors": maxima,
        "amplitudes": "Pairs of real and imaginary parts. Suffix identifies the incident side.",
        "passed": True,
    }
    # Keep one complex scattering record per line for direct comparison across incident modes.
    head = json.dumps(report, indent=2, allow_nan=False, sort_keys=True)
    records = [json.dumps(row, allow_nan=False) for row in rows]
    print(head[:-2] + ',\n  "modes": [\n    ' + ',\n    '.join(records) + '\n  ]\n}')


if __name__ == "__main__":
    main()

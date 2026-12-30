#!/usr/bin/env python3
"""Score the fixed-patch packet replay on the complete prescribed output cadence."""

import argparse
import json
import sys
from pathlib import Path

import numpy as np

if __package__:
    from . import patch_reference as reference
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import patch_reference as reference


PROBES = {"U": 20.0, "D": 52.0}
PASSAGES = {
    "O": (
        ("incident", "right", "U", 0.0, 42.0),
        ("outbound_transmitted", "right", "D", 46.0, 112.0),
    ),
    "W": (
        ("incident", "right", "U", 0.0, 42.0),
        ("outbound_transmitted", "right", "D", 46.0, 112.0),
        ("wall_reflected", "left", "D", 96.0, 166.0),
        ("return_transmitted", "left", "U", 155.0, 224.0),
    ),
}
REFLECTIONS = {"O": ("left", "U", 0.0, 116.0), "W": ("right", "D", 125.0, 203.0)}
FIELDS = ("eta", "q", "p", "right", "left")
LAYOUTS = ("two", "four", "first", "second")
TRACE_DTYPE = np.dtype("<f8")
INITIAL_LIMIT = 1e-11


def _times(geometry):
    if geometry not in PASSAGES:
        raise ValueError(f"Unknown geometry {geometry!r}")
    return reference.times(geometry)


def _check_times(supplied, expected):
    supplied = np.asarray(supplied)
    if supplied.dtype.kind not in "iuf" or not np.array_equal(supplied, expected):
        raise ValueError("Saved times must match the complete reference cadence")


def _array(values, shape, name):
    array = np.asarray(values)
    if array.shape != shape or array.dtype.kind not in "biuf":
        raise ValueError(f"{name} must be a real array of shape {shape}")
    with np.errstate(over="ignore"):
        array = array.astype(np.float64, copy=False)
    if not np.all(np.isfinite(array)):
        raise ValueError(f"{name} contains nonfinite samples")
    return array


def observed_from_native(geometry, eta, q, pressure_probes, *, time=None):
    """Reduce saved native cell histories and native pressure observations at U/D.

    Pressure is the perturbation sampled with the same two-cell averaging operator.
    Rows include every saved time. Columns in the output are ordered U, D.
    """
    times = _times(geometry)
    if time is not None:
        _check_times(time, times)
    shape = (times.size, reference.grid(geometry).size)
    eta = _array(eta, shape, "eta")
    q = _array(q, shape, "q")
    pressure = _array(pressure_probes, (times.size, len(PROBES)), "pressure_probes")
    split = reference.split(eta, q, geometry)
    fields = {"eta": eta, "q": q, "right": split["right"], "left": split["left"]}
    reduced = {
        key: np.column_stack([reference.probe(values, x) for x in PROBES.values()])
        for key, values in fields.items()
    }
    return {
        "time": times,
        "p": pressure,
        **reduced,
        "mean_eta": split["mean_eta"],
        "mean_q": split["mean_q"],
    }


def _window(time, start, end):
    return (time >= start) & (time <= end)


def _number(value):
    return float(value) if np.isfinite(value) else None


def _maximum(values, times, *, absolute=False):
    index = int(np.argmax(np.abs(values) if absolute else values))
    return {"value": _number(values[index]), "time_s": float(times[index])}


def _relative_l2(observed, expected):
    scale = max(np.max(np.abs(observed)), np.max(np.abs(expected)))
    if scale == 0.0:
        return None
    expected_scaled = expected / scale
    denominator = np.linalg.norm(expected_scaled)
    if denominator == 0.0:
        return None
    return _number(np.linalg.norm(observed / scale - expected_scaled) / denominator)


def _rms(values):
    scale = np.max(np.abs(values))
    if scale == 0.0:
        return 0.0
    return float(scale * np.sqrt(np.mean(np.square(values / scale))))


def _at_most(value, bound):
    return value is not None and value <= bound


def _travel(observed, expected, times):
    observed_scale = np.max(np.abs(observed))
    expected_scale = np.max(np.abs(expected))
    half_length = times.size // 2
    result = {
        "lag_s": None,
        "lag_cycles": None,
        "carrier_phase_rad": None,
        "search_limit_s": float(half_length * reference.SAVE_DT),
    }
    if observed_scale == 0.0 or expected_scale == 0.0:
        return {**result, "status": "zero_series"}

    # Constant scaling prevents overflow without changing the linear correlation's maximizing lag.
    observed_scaled = observed / observed_scale
    expected_scaled = expected / expected_scale
    carrier = np.exp(-1j * reference.OMEGA0 * times)
    observed_projection = np.sum(observed_scaled * carrier)
    expected_projection = np.sum(expected_scaled * carrier)
    if observed_projection != 0.0 and expected_projection != 0.0:
        result["carrier_phase_rad"] = float(np.angle(observed_projection * np.conj(expected_projection)))

    center = times.size - 1
    correlation = np.correlate(observed_scaled, expected_scaled, mode="full")
    searched = correlation[center - half_length:center + half_length + 1]
    maxima = np.flatnonzero(searched == np.max(searched))
    if maxima.size != 1:
        return {**result, "status": "ambiguous_maximum", "tied_maxima": int(maxima.size)}
    lag_steps = int(maxima[0]) - half_length
    lag = lag_steps * reference.SAVE_DT
    return {
        **result,
        "lag_s": float(lag),
        "lag_cycles": float(lag * reference.OMEGA0 / (2.0 * np.pi)),
        "status": "search_endpoint" if abs(lag_steps) == half_length else "ok",
    }


def _passage(spec, time, observed, expected):
    name, direction, probe, start, end = spec
    window = _window(time, start, end)
    column = tuple(PROBES).index(probe)
    times = time[window]
    measured = {key: observed[key][window, column] for key in FIELDS}
    baseline = {key: expected[key][window, column] for key in FIELDS}
    wave = measured[direction]
    target_wave = baseline[direction]
    peak = _maximum(wave, times, absolute=True)
    target_peak = _maximum(target_wave, times, absolute=True)
    ratio = _number(abs(peak["value"] / target_peak["value"])) if target_peak["value"] else None
    wave_error = _relative_l2(wave, target_wave)
    travel = _travel(wave, target_wave, times)
    depth = _maximum(reference.H + measured["eta"], times)
    target_depth = _maximum(reference.H + baseline["eta"], times)
    depth_error = _number(abs(depth["value"] - target_depth["value"]))
    q_peak = _maximum(measured["q"], times, absolute=True)
    target_q_peak = _maximum(baseline["q"], times, absolute=True)
    pressure_rms = _rms(measured["p"])
    target_pressure_rms = _rms(baseline["p"])
    pressure_rms_error = abs(pressure_rms - target_pressure_rms)
    pressure_error = _relative_l2(measured["p"], baseline["p"])
    gates = {
        "reference_peak": abs(target_peak["value"]) >= 0.2 * reference.A,
        "amplitude": ratio is not None and 0.90 <= ratio <= 1.10,
        "directional_history": _at_most(wave_error, 0.35),
        "travel": travel["status"] == "ok" and abs(travel["lag_cycles"]) <= 1.0 / 8.0,
        "depth_maximum": _at_most(depth_error, 0.10 * reference.A),
        "pressure_rms": pressure_rms_error <= 0.05 * reference.RHO * reference.G * reference.A,
        "pressure_history": _at_most(pressure_error, 0.35),
    }
    return {
        "name": name,
        "direction": direction,
        "probe": probe,
        "window_s": [start, end],
        "samples": int(times.size),
        "directional_eta": {
            "peak": peak,
            "reference_peak": target_peak,
            "amplitude_ratio": ratio,
            "relative_l2": wave_error,
            **travel,
        },
        "raw_depth": {"maximum": depth, "reference_maximum": target_depth, "absolute_error": depth_error},
        "raw_q": {"peak": q_peak, "reference_peak": target_q_peak},
        "raw_p": {
            "rms": pressure_rms,
            "reference_rms": target_pressure_rms,
            "rms_absolute_error": pressure_rms_error,
            "relative_l2": pressure_error,
        },
        "gates": gates,
        "passed": all(gates.values()),
    }


def _reflection(geometry, times, observed, expected):
    direction, probe, start, end = REFLECTIONS[geometry]
    window = _window(times, start, end)
    column = tuple(PROBES).index(probe)
    difference = observed[direction][window, column] - expected[direction][window, column]
    peak = _maximum(difference, times[window], absolute=True)
    peak_ratio = _number(abs(peak["value"]) / reference.A) if peak["value"] is not None else None
    return {
        "direction": direction,
        "probe": probe,
        "window_s": [start, end],
        "peak_error": peak,
        "peak_error_over_a": peak_ratio,
        "passed": _at_most(peak_ratio, 0.03),
    }


def _probes(data, geometry, description):
    if "time" not in data:
        raise ValueError(f"{description} is missing time")
    time = _times(geometry)
    _check_times(data["time"], time)
    shape = (time.size, len(PROBES))
    out = {"time": time}
    for key in FIELDS:
        if key not in data:
            raise ValueError(f"{description} is missing {key}")
        out[key] = _array(data[key], shape, f"{description}.{key}")
    return out


def _score(geometry, observed, expected):
    measured = _probes(observed, geometry, "observed")
    baseline = _probes(expected, geometry, "reference")
    times = measured["time"]
    with np.errstate(over="ignore", under="ignore"):
        passages = [_passage(spec, times, measured, baseline) for spec in PASSAGES[geometry]]
        reflection = _reflection(geometry, times, measured, baseline)
    means = {
        key: _maximum(_array(observed[key], times.shape, key), times, absolute=True)
        for key in ("mean_eta", "mean_q")
        if key in observed
    }
    return {
        "geometry": geometry,
        "passages": passages,
        "spurious_reflection": reflection,
        "spatial_means": means,
        "passed": reflection["passed"] and all(passage["passed"] for passage in passages),
    }


def _trace_observations(trace, shapes, stride):
    files = {name: trace / f"{name}.bin" for name in shapes}
    for name, shape in shapes.items():
        file = files[name]
        if not file.is_file() or file.stat().st_size != int(np.prod(shape)) * TRACE_DTYPE.itemsize:
            raise ValueError(f"{file} must contain exactly {shape} little-endian binary64 values")

    def mapped(name):
        return np.memmap(files[name], dtype=TRACE_DTYPE, mode="r", shape=shapes[name])

    eta = mapped("eta")[::stride]
    top = mapped("psi")[::stride, :, -1]
    with np.errstate(over="ignore"):
        q = top[:, :-1] / 2.0 + top[:, 1:] / 2.0
    return eta, q, mapped("pressure")


def _initial_state(geometry, eta, q):
    expected = reference.fields(reference.grid(geometry), [0.0], geometry, cell_width=reference.DX)
    maxima = {
        key: float(np.max(np.abs(values[0] - expected[key][0])))
        for key, values in (("eta", eta), ("q", q))
    }
    return {
        "passed": all(value <= INITIAL_LIMIT for value in maxima.values()),
        "max_absolute_errors": maxima,
        "absolute_limit": INITIAL_LIMIT,
    }


def evaluate_trace(trace, geometry, layout):
    """Evaluate native initialization, pressure, budgets and packet observations."""
    times = _times(geometry)
    if layout not in LAYOUTS:
        raise ValueError(f"Unknown layout {layout!r}")
    if __package__:
        from .patch_budget import reduce_budget, shapes
        from .patch_pressure import verify_pressure
    else:
        from patch_budget import reduce_budget, shapes
        from patch_pressure import verify_pressure

    trace = Path(trace)
    stride = round(reference.SAVE_DT / reference.DT)
    trace_shapes = shapes((times.size - 1) * stride, reference.grid(geometry).size)
    eta, q, pressure = _trace_observations(trace, trace_shapes, stride)
    observed = observed_from_native(geometry, eta, q, pressure, time=times)
    evidence = {
        "initial_state": _initial_state(geometry, eta, q),
        "budget": reduce_budget(trace, geometry, layout),
        "native_pressure": verify_pressure(geometry, layout, eta, pressure),
        "packet": _score(geometry, observed, reference.probe_reference(geometry)),
    }
    return {
        "geometry": geometry,
        "layout": layout,
        "passed": all(report["passed"] for report in evidence.values()),
        **evidence,
    }


def _replay(geometry, *, constant_q=None):
    times = reference.times(geometry)
    cells = reference.fields(reference.grid(geometry), times, geometry, cell_width=reference.DX)
    pressure = np.column_stack([reference.probe(cells["p"], x) for x in PROBES.values()])
    q = cells["q"] if constant_q is None else np.full_like(cells["q"], constant_q)
    return observed_from_native(geometry, cells["eta"], q, pressure, time=times)


def _control(report, checks, **injection):
    return {"verified": all(checks.values()), "checks": checks, "injection": injection, "score": report}


def run_controls():
    """Exercise analytical native replays and adverse native-field and probe controls."""
    baselines = {geometry: reference.probe_reference(geometry) for geometry in PASSAGES}
    replays = {geometry: _replay(geometry) for geometry in PASSAGES}
    controls = {}
    for geometry, replay in replays.items():
        report = _score(geometry, replay, baselines[geometry])
        controls[f"clean_{geometry}"] = _control(report, {
            "all_packet_gates_pass": report["passed"],
            "unique_zero_lags": all(
                passage["directional_eta"]["lag_s"] == 0.0
                and passage["directional_eta"]["status"] == "ok"
                for passage in report["passages"]
            ),
            "zero_spurious_reflection": report["spurious_reflection"]["peak_error_over_a"] == 0.0,
        })

    clean = replays["W"]
    missing_return = {**clean, "left": clean["left"].copy()}
    missing_return["left"][_window(clean["time"], 155.0, 224.0), 0] = 0.0
    report = _score("W", missing_return, baselines["W"])
    return_passage = report["passages"][-1]
    controls["absent_return"] = _control(report, {
        "amplitude_rejected": not return_passage["gates"]["amplitude"],
        "history_rejected": not return_passage["gates"]["directional_history"],
        "outbound_passages_pass": all(row["passed"] for row in report["passages"][:2]),
        "rejected": not report["passed"],
    }, probe="U", direction="left", window_s=[155.0, 224.0])

    clean = replays["O"]
    shifted = {**clean, "right": clean["right"].copy()}
    window = _window(clean["time"], 46.0, 112.0)
    lag_steps = round(2.0 * np.pi / (reference.OMEGA0 * reference.SAVE_DT))
    wave = clean["right"][window, 1]
    delayed = np.zeros_like(wave)
    delayed[lag_steps:] = wave[:-lag_steps]
    shifted["right"][window, 1] = delayed
    report = _score("O", shifted, baselines["O"])
    gates = report["passages"][1]["gates"]
    controls["shifted_cycle"] = _control(report, {
        "history_or_travel_rejected": not (gates["directional_history"] and gates["travel"]),
        "rejected": not report["passed"],
    }, probe="D", direction="right", window_s=[46.0, 112.0], lag_s=lag_steps * reference.SAVE_DT)

    hydrostatic = {**clean, "p": reference.RHO * reference.G * clean["eta"]}
    report = _score("O", hydrostatic, baselines["O"])
    controls["hydrostatic_pressure"] = _control(report, {
        "pressure_rejected": any(
            not (row["gates"]["pressure_rms"] and row["gates"]["pressure_history"])
            for row in report["passages"]
        ),
        "rejected": not report["passed"],
    })

    incorrect_q = _replay("O", constant_q=1.0)
    report = _score("O", incorrect_q, baselines["O"])
    controls["constant_native_discharge"] = _control(report, {
        "pressure_and_elevation_unchanged": all(
            np.array_equal(incorrect_q[key], clean[key]) for key in ("eta", "p")
        ),
        "directional_amplitude_rejected": all(not row["gates"]["amplitude"] for row in report["passages"]),
        "directional_history_rejected": all(
            not row["gates"]["directional_history"] for row in report["passages"]
        ),
        "rejected": not report["passed"],
    }, q=1.0)
    return {"passed": all(case["verified"] for case in controls.values()), "controls": controls}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--geometry", choices=tuple(PASSAGES))
    parser.add_argument("--layout", choices=LAYOUTS)
    parser.add_argument("--trace", type=Path, help="Directory containing the complete native binary traces")
    args = parser.parse_args(argv)
    supplied = sum(arg is not None for arg in (args.geometry, args.layout, args.trace))
    if supplied not in (0, 3):
        parser.error("--geometry, --layout and --trace must be supplied together")
    try:
        report = evaluate_trace(args.trace, args.geometry, args.layout) if supplied else run_controls()
    except (OSError, ValueError, TypeError) as error:
        parser.exit(2, f"{parser.prog}: {error}\n")
    print(json.dumps(report, allow_nan=False, sort_keys=True, separators=(",", ":")))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

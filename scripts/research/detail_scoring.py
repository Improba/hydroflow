#!/usr/bin/env python3
"""Reduce higher wavenumber packet histories and apply the U4 signal gates."""

import json
import sys
from functools import cache
from pathlib import Path

import numpy as np

if __package__:
    from . import detail_reference as reference
    from .challenge_scoring import FIELDS, MEANS, _whole_horizon
    from .patch_scoring import (
        _array, _at_most, _check_times, _control, _maximum, _number, _relative_l2, _rms, _window,
    )
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import detail_reference as reference
    from challenge_scoring import FIELDS, MEANS, _whole_horizon
    from patch_scoring import (
        _array, _at_most, _check_times, _control, _maximum, _number, _relative_l2, _rms, _window,
    )


PROBES = reference.PROBES


def observed_from_native(geometry, eta, q, pressure, *, time):
    """Reduce all saved native averages to full-cadence probe fields and spatial means."""
    times = reference.times(geometry)
    _check_times(time, times)
    shape = (times.size, reference.grid(geometry).size)
    eta = _array(eta, shape, "eta")
    q = _array(q, shape, "q")
    pressure = _array(pressure, shape, "pressure")
    reduced = {key: np.empty((times.size, len(PROBES))) for key in FIELDS}
    means = {key: np.empty(times.size) for key in MEANS}
    for start in range(0, times.size, 64):
        rows = slice(start, start + 64)
        parts = reference.split(eta[rows], q[rows], geometry)
        raw = {"eta": eta[rows], "q": q[rows], "p": pressure[rows]}
        for key in FIELDS:
            values = raw[key] if key in raw else parts[key]
            reduced[key][rows] = np.column_stack([reference.probe(values, x) for x in PROBES.values()])
        for key in MEANS:
            means[key][rows] = parts[key]
    for key in FIELDS:
        _array(reduced[key], (times.size, len(PROBES)), f"observed.{key}")
    for key in MEANS:
        _array(means[key], times.shape, f"observed.{key}")
    return {"time": times, **reduced, **means}


def _travel(measured, expected, time, *, cadence, carrier_frequency):
    half_length = time.size // 2
    result = {
        "lag_s": None, "lag_cycles": None, "carrier_phase_rad": None,
        "search_limit_s": float(half_length * cadence),
    }
    measured_scale = np.max(np.abs(measured))
    expected_scale = np.max(np.abs(expected))
    if measured_scale == 0.0 or expected_scale == 0.0:
        return {**result, "status": "zero_series"}

    measured = measured / measured_scale
    expected = expected / expected_scale
    carrier = np.exp(-1j * carrier_frequency * time)
    measured_projection, expected_projection = measured @ carrier, expected @ carrier
    if measured_projection != 0.0 and expected_projection != 0.0:
        result["carrier_phase_rad"] = float(np.angle(measured_projection * np.conj(expected_projection)))

    center = time.size - 1
    correlated = np.correlate(measured, expected, mode="full")
    searched = correlated[center - half_length:center + half_length + 1]
    maxima = np.flatnonzero(searched == np.max(searched))
    if maxima.size != 1:
        return {**result, "status": "ambiguous_maximum", "tied_maxima": int(maxima.size)}
    steps = int(maxima[0]) - half_length
    lag = steps * cadence
    return {
        **result,
        "lag_s": float(lag),
        "lag_cycles": float(lag * carrier_frequency / (2 * np.pi)),
        "status": "search_endpoint" if abs(steps) == half_length else "ok",
    }


def _passage(spec, observed, expected, *, cadence, carrier_frequency, depth, amplitude, pressure_scale):
    name, direction, probe, start, end = spec
    mask = _window(observed["time"], start, end)
    column = tuple(PROBES).index(probe)
    time = observed["time"][mask]
    measured = {key: observed[key][mask, column] for key in FIELDS}
    baseline = {key: expected[key][mask, column] for key in FIELDS}
    wave, target = measured[direction], baseline[direction]
    peak = _maximum(wave, time, absolute=True)
    target_peak = _maximum(target, time, absolute=True)
    ratio = _number(abs(peak["value"] / target_peak["value"])) if target_peak["value"] else None
    wave_error = _relative_l2(wave, target)
    travel = _travel(wave, target, time, cadence=cadence, carrier_frequency=carrier_frequency)
    measured_depth = _maximum(depth + measured["eta"], time)
    target_depth = _maximum(depth + baseline["eta"], time)
    depth_error = _number(abs(measured_depth["value"] - target_depth["value"]))
    pressure_rms = _rms(measured["p"])
    target_pressure_rms = _rms(baseline["p"])
    pressure_rms_error = abs(pressure_rms - target_pressure_rms)
    pressure_error = _relative_l2(measured["p"], baseline["p"])
    gates = {
        "reference_peak": abs(target_peak["value"]) >= 0.2 * amplitude,
        "amplitude": ratio is not None and 0.90 <= ratio <= 1.10,
        "directional_history": _at_most(wave_error, 0.35),
        "travel": travel["status"] == "ok" and abs(travel["lag_cycles"]) <= 1.0 / 8.0,
        "depth_maximum": _at_most(depth_error, 0.10 * amplitude),
        "pressure_rms": pressure_rms_error <= 0.05 * pressure_scale,
        "pressure_history": _at_most(pressure_error, 0.35),
    }
    return {
        "name": name, "direction": direction, "probe": probe, "window_s": [start, end],
        "samples": int(time.size),
        "directional_eta": {
            "peak": peak, "reference_peak": target_peak, "amplitude_ratio": ratio,
            "relative_l2": wave_error, **travel,
        },
        "raw_depth": {
            "maximum": measured_depth, "reference_maximum": target_depth, "absolute_error": depth_error,
        },
        "raw_q": {
            "peak": _maximum(measured["q"], time, absolute=True),
            "reference_peak": _maximum(baseline["q"], time, absolute=True),
        },
        "raw_p": {
            "rms": pressure_rms, "reference_rms": target_pressure_rms,
            "rms_absolute_error": pressure_rms_error, "relative_l2": pressure_error,
        },
        "gates": gates, "passed": all(gates.values()),
    }


def _reflection(spec, observed, expected, *, amplitude):
    direction, probe, start, end = spec
    time = observed["time"]
    mask = _window(time, start, end)
    column = tuple(PROBES).index(probe)
    measured = observed[direction][mask, column]
    target = expected[direction][mask, column]
    peak = _maximum(measured - target, time[mask], absolute=True)
    ratio = _number(abs(peak["value"]) / amplitude) if peak["value"] is not None else None
    return {
        "direction": direction, "probe": probe, "window_s": [start, end],
        "peak_error": peak, "peak_error_over_a": ratio, "passed": _at_most(ratio, 0.03),
    }


def score_observations(
    geometry, observed, expected, *, passages, reflection, cadence, carrier_frequency,
    depth, amplitude, pressure_scale,
):
    """Apply the U4 signal gates to complete two-probe histories using explicit settings."""
    _check_times(observed["time"], expected["time"])
    with np.errstate(over="ignore", under="ignore", invalid="ignore"):
        passage_results = [
            _passage(
                spec, observed, expected, cadence=cadence, carrier_frequency=carrier_frequency,
                depth=depth, amplitude=amplitude, pressure_scale=pressure_scale,
            )
            for spec in passages
        ]
        reflection_result = _reflection(reflection, observed, expected, amplitude=amplitude)
        whole_horizon = _whole_horizon(observed, expected)
    means = {key: _maximum(observed[key], observed["time"], absolute=True) for key in MEANS}
    passed = reflection_result["passed"] and all(row["passed"] for row in passage_results)
    return {
        "geometry": geometry, "status": "passed" if passed else "failed", "passed": passed,
        "passages": passage_results, "spurious_reflection": reflection_result, "spatial_means": means,
        "whole_horizon": whole_horizon,
    }


def _score(geometry, observed, expected):
    return score_observations(
        geometry, observed, expected, passages=reference.PASSAGES[geometry],
        reflection=reference.REFLECTIONS[geometry], cadence=reference.SAVE_DT,
        carrier_frequency=reference.OMEGA0, depth=reference.H, amplitude=reference.A,
        pressure_scale=reference.RHO * reference.G * reference.A,
    )


@cache
def _eligibility():
    return reference.self_check()


@cache
def _scoring_ready():
    return run_controls()["passed"]


def score_native(geometry, eta, q, pressure, *, time):
    """Score only the signal from complete native histories at the frozen save times."""
    reference.domain(geometry)
    if not _scoring_ready():
        return {"geometry": geometry, "status": "abstain", "passed": False}
    observed = observed_from_native(geometry, eta, q, pressure, time=time)
    return _score(geometry, observed, reference.probe_reference(geometry))


def _replay(geometry, *, hydrostatic=False, constant_q=None, reverse_mode=False):
    t, x = reference.times(geometry), reference.grid(geometry)
    raw = reference.fields(x, t, geometry)
    if hydrostatic:
        raw["p"] = reference.RHO * reference.G * raw["eta"]
    if constant_q is not None:
        raw["q"].fill(constant_q)
    if reverse_mode:
        k = 2 * np.pi * 73 / reference.PERIOD
        speed = np.sqrt(reference.G * np.tanh(k * reference.H) / k)
        w = 0.05 * reference.A * np.cos(k * (x - PROBES["U"]))
        row = round(60.0 / reference.SAVE_DT)
        raw["eta"][row] += w
        raw["q"][row] -= speed * w
    return observed_from_native(geometry, raw["eta"], raw["q"], raw["p"], time=t)


def run_controls():
    """Verify eligible clean and adverse analytical replays before candidate scoring."""
    eligibility = _eligibility()
    if not eligibility["eligible"]:
        return {"status": "abstain", "passed": False, "eligibility": eligibility, "controls": {}}
    expected = {geometry: reference.probe_reference(geometry) for geometry in reference.PASSAGES}
    observed = {geometry: _replay(geometry) for geometry in reference.PASSAGES}
    reports = {}
    for geometry, replay in observed.items():
        report = _score(geometry, replay, expected[geometry])
        reports[f"clean_{geometry}"] = _control(report, {
            "all_signal_gates_pass": report["passed"],
            "unique_zero_lags": all(
                row["directional_eta"]["status"] == "ok" and row["directional_eta"]["lag_s"] == 0.0
                for row in report["passages"]
            ),
            "reflection_roundoff_only": (
                report["spurious_reflection"]["peak_error_over_a"] <= reference.IDENTITY_LIMIT
            ),
        })

    geometry = "W"
    clean = observed[geometry]
    name, direction, probe, start, end = reference.PASSAGES[geometry][-1]
    mask = _window(clean["time"], start, end)
    missing_return = {**clean, direction: clean[direction].copy()}
    missing_return[direction][mask, tuple(PROBES).index(probe)] = 0.0
    report = _score(geometry, missing_return, expected[geometry])
    gates = report["passages"][-1]["gates"]
    reports["absent_return"] = _control(report, {
        "amplitude_rejected": not gates["amplitude"], "history_rejected": not gates["directional_history"],
        "outbound_passages_pass": all(row["passed"] for row in report["passages"][:2]),
        "rejected": not report["passed"],
    }, passage=name, direction=direction, probe=probe, window_s=[start, end])

    geometry = "O"
    clean = observed[geometry]
    name, direction, probe, start, end = reference.PASSAGES[geometry][1]
    mask = _window(clean["time"], start, end)
    column = tuple(PROBES).index(probe)
    steps = round(2 * np.pi / (reference.OMEGA0 * reference.SAVE_DT))
    shifted = {**clean, direction: clean[direction].copy()}
    signal = clean[direction][mask, column]
    shifted[direction][mask, column] = np.pad(signal[:-steps], (steps, 0))
    report = _score(geometry, shifted, expected[geometry])
    gates = report["passages"][1]["gates"]
    reports["shifted_cycle"] = _control(report, {
        "history_or_travel_rejected": not (gates["directional_history"] and gates["travel"]),
        "rejected": not report["passed"],
    }, passage=name, direction=direction, probe=probe, window_s=[start, end], lag_s=steps * reference.SAVE_DT)

    report = _score(geometry, _replay(geometry, hydrostatic=True), expected[geometry])
    reports["hydrostatic_pressure"] = _control(report, {
        "pressure_rejected": any(
            not (row["gates"]["pressure_rms"] and row["gates"]["pressure_history"])
            for row in report["passages"]
        ),
        "rejected": not report["passed"],
    })

    incorrect_q = _replay(geometry, constant_q=1.0)
    report = _score(geometry, incorrect_q, expected[geometry])
    reports["constant_native_discharge"] = _control(report, {
        "pressure_and_elevation_unchanged": all(
            np.array_equal(incorrect_q[key], clean[key]) for key in ("eta", "p")
        ),
        "amplitude_and_history_rejected": all(
            not (row["gates"]["amplitude"] or row["gates"]["directional_history"])
            for row in report["passages"]
        ),
        "rejected": not report["passed"],
    }, q=1.0)

    report = _score(geometry, _replay(geometry, reverse_mode=True), expected[geometry])
    reports["out_of_band_reflection"] = _control(report, {
        "passages_pass": all(row["passed"] for row in report["passages"]),
        "reflection_rejected": not report["spurious_reflection"]["passed"],
        "rejected": not report["passed"],
    }, mode=73, time_s=60.0, left_going_over_a=0.05)

    passed = all(control["verified"] for control in reports.values())
    return {"status": "passed" if passed else "failed", "passed": passed, "controls": reports}


if __name__ == "__main__":
    report = run_controls()
    print(json.dumps(report, sort_keys=True, indent=2, allow_nan=False))
    sys.exit(0 if report["passed"] else 1)

#!/usr/bin/env python3
"""Reduce crossing-band packet histories and apply the frozen U4 signal gates."""

import json
import sys
from functools import cache
from pathlib import Path

import numpy as np

if __package__:
    from . import crossing_reference as reference
    from .challenge_scoring import FIELDS, MEANS
    from .detail_scoring import score_observations
    from .patch_scoring import _array, _check_times, _control, _window
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import crossing_reference as reference
    from challenge_scoring import FIELDS, MEANS
    from detail_scoring import score_observations
    from patch_scoring import _array, _check_times, _control, _window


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

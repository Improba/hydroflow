#!/usr/bin/env python3
"""Airy observability and separation only. All fields are in single-band wave units."""

import json
import sys
from math import gcd

import numpy as np


A, PERIOD, LAUNCH_X = 0.001, 512.0, 10.0
STEP, CHECK = 1 / 8, 1e-10
DISTANCES = {"near": 90, "far": 160}
TIMES = np.arange(960, 1793) * STEP
FIELDS = ("eta", "q", "p")
SHORT = 2 * np.pi * 28 / 128
LONG = 0.25


def frequency(k):
    return np.sqrt(k * np.tanh(k))


def band(short):
    """Return mode indices, physical wavenumbers, frequencies and scaled gains."""
    center, width = (SHORT, 0.22) if short else (LONG, LONG / 4)
    indices = np.arange(72, 153) if short else np.arange(6, 36)
    k = (2 * np.pi / PERIOD) * indices
    omega = frequency(k)
    a = np.exp(-0.5 * ((k - center) / width) ** 2)
    a /= a.sum()
    return indices, k, omega, np.array([a, a * omega / k, a / np.cosh(k)])


def probes(spectrum, distance):
    _, k, omega, b = spectrum
    return b @ np.cos(k[:, None] * distance - np.outer(omega, TIMES))


def support_ok(indices, short):
    k = np.arange(1, 200) * 2 * np.pi / PERIOD
    lo, hi = (18 * 2 * np.pi / 128, 38 * 2 * np.pi / 128) if short else (LONG / 4, 7 * LONG / 4)
    required = np.flatnonzero((k >= lo) & (k <= hi)) + 1
    return np.array_equal(indices, required) and gcd(*indices) == 1


def identities(spectrum, short):
    """Independently integrate horizontal velocity and vertical momentum."""
    j, k, omega, b = spectrum
    nodes, weights = np.polynomial.legendre.leggauss(32)
    yk = np.outer((1 + nodes) / 2, k)
    q = (weights / 2) @ (k / omega * np.cosh(yk) / np.cosh(k))
    p = 1 - (weights / 2) @ (omega**2 * np.sinh(yk) / np.sinh(k))
    amplitudes = np.array([b[0], b[0] * q, b[0] * p])
    center, width = (28 * np.pi / 64, 0.22) if short else (0.25, 0.0625)
    expected_k = j * np.pi / 256
    expected_a = np.exp(-(expected_k - center)**2 / (2 * width**2))
    errors = {
        "wavenumbers": float(np.max(abs(expected_k - k))),
        "weights": float(np.max(abs(expected_a / expected_a.sum() - b[0]))),
        "weight_sum": abs(float(b[0].sum()) - 1),
        "periodic_phase": float(np.max(abs(np.exp(1j * k * PERIOD) - 1))),
        "surface_kinematics": float(np.max(abs(k * np.tanh(k) / omega - omega))),
        "discharge": float(np.max(abs(b[1] / b[0] - q))),
        "pressure": float(np.max(abs(b[2] / b[0] - p))),
        "left_transfer": float(np.max(abs(1 - q * k / omega)) / 2),
    }
    for name, d in DISTANCES.items():
        phase = np.exp(1j * k * d)
        temporal = np.exp(-1j * np.outer(omega, TIMES))
        replay = ((amplitudes * phase) @ temporal).real
        errors[name] = float(np.max(abs(probes(spectrum, d) - replay)))
    ok = support_ok(j, short) and np.all(b > 0) and all(v <= CHECK for v in errors.values())
    return {"modes": [int(j[0]), int(j[-1])], "errors": errors, "verified": bool(ok)}


def peak_and_lag(wave, reference):
    """Signed lag of zero-extended signals with the same cropped support."""
    peaks = np.flatnonzero(abs(wave) == np.max(abs(wave)))
    size = len(wave)
    half = size // 2
    corr = np.correlate(wave, reference, "full")[size - 1 - half:size + half]
    best = np.flatnonzero(corr == np.max(corr))
    lag = int(best[0]) - half if best.size == 1 else None
    observable = peaks.size == 1 and 0 < peaks[0] < size - 1 and abs(wave[peaks[0]]) >= 0.2
    return bool(observable), lag


def passage(name, short, long):
    total = short + long
    if total.shape != (3, TIMES.size) or not np.isfinite(total).all():
        return {"eligible": False, "reason": "invalid history"}
    eta = total[0]
    rms = np.sqrt(np.mean(total**2, axis=1))
    short_rms = np.sqrt(np.mean(short**2, axis=1))
    stats = {"rms": dict(zip(FIELDS, rms)), "short_rms": dict(zip(FIELDS, short_rms))}
    if np.min(rms) < 0.05:
        return {**stats, "eligible": False, "reason": "small reference RMS"}
    observable, lag = peak_and_lag(eta, eta)
    carrier = SHORT if name == "near" else LONG
    group = (np.tanh(carrier) + carrier / np.cosh(carrier)**2) / (2 * frequency(carrier))
    arrival = DISTANCES[name] / group
    gates = {
        "observable_peak": observable,
        "unique_zero_lag": lag == 0,
        "group_arrival_in_window": bool(TIMES[0] < arrival < TIMES[-1]),
    }
    ratio = short_rms / rms
    index = np.argmax(abs(eta))
    stats.update(
        x_m=LAUNCH_X + DISTANCES[name], group_arrival_s=arrival,
        peak_abs_over_A=abs(eta[index]), peak_s=TIMES[index],
        edges_over_A=eta[[0, -1]].tolist(), short_to_full_rms=dict(zip(FIELDS, ratio)),
    )
    if name == "near":
        gates["short_required"] = bool(min(ratio[0], ratio[2]) > 0.35)
    else:
        gates["small_short_history"] = bool(np.max(ratio) <= 0.035)
        _, lag = peak_and_lag(long[0], eta)
        gates["unchanged_lag"] = lag == 0
        stats["long_only_lag_steps"] = lag
        if observable:
            change = abs(np.max(abs(long[0])) / abs(eta[index]) - 1)
            stats["relative_peak_change"] = change
            gates["stable_peak"] = bool(change <= 0.10)
    return {**stats, "checks": gates, "eligible": all(gates.values())}


def envelope(b, dk, dw, distances, times):
    """Bound the demodulated complex sum on a rectangle, including its boundary."""
    space = np.exp(1j * np.outer(dk, distances))
    time = np.exp(-1j * np.outer(times, dw))
    samples = abs((time * b) @ space)
    it, ix = np.unravel_index(samples.argmax(), samples.shape)
    maximum = samples[it, ix]
    margin = (b @ dk**2 * np.max(np.diff(distances))**2 + b @ dw**2 * np.max(np.diff(times))**2) / 8
    bound = maximum + margin + CHECK
    return {
        "sample_maximum": maximum, "sample_distance_m": distances[ix], "sample_time_s": times[it],
        "interpolation_margin": margin, "upper_bound": bound, "verified": bool(bound <= 0.05),
    }


def controls(near, far, indices):
    """Perturb analytical inputs to exercise decisions independently of any column."""
    zero = np.zeros_like(near[0])
    tiny = near[0].copy()
    tiny[2] = 1e-6
    invalid = tiny.copy()
    invalid[1, -1] = np.nan
    impulse = np.zeros(TIMES.size)
    impulse[len(impulse) // 2] = 1
    edge = np.roll(impulse, len(impulse) // 2)
    # Opposite offsets give 0.05005 cos(d), with its maximum halfway between samples.
    hidden = envelope(np.array([0.025025] * 2), np.array([-1, 1]), np.zeros(2),
                      np.array([-STEP / 2, STEP / 2]), TIMES[:2])
    # Keep the complete histories observable while altering the band attribution.
    missing = passage("near", zero, near[0] + near[1])
    excessive = passage("far", far[1], far[0])
    return {
        "replicas_rejected": not support_ok(indices[::4], True),
        "zero_rejected": not passage("near", zero, zero)["eligible"],
        "tiny_pressure_rejected": passage("near", tiny, zero).get("reason") == "small reference RMS",
        "nonfinite_rejected": not passage("near", invalid, zero)["eligible"],
        "tied_peak_rejected": not peak_and_lag(impulse + edge, impulse + edge)[0],
        "edge_peak_rejected": not peak_and_lag(edge, edge)[0],
        "shift_detected": peak_and_lag(np.roll(impulse, 2), impulse)[1] == 2,
        "short_missing_near": missing.get("checks", {}).get("short_required") is False,
        "short_excess_far": excessive.get("checks", {}).get("small_short_history") is False,
        "intersample_breach_detected": bool(hidden["sample_maximum"] < 0.05 and not hidden["verified"]),
    }


def report():
    short, long = band(True), band(False)
    checks = {"short": identities(short, True), "long": identities(long, False)}
    inputs = {name: (probes(short, d), probes(long, d)) for name, d in DISTANCES.items()}
    passages = {name: passage(name, *waves) for name, waves in inputs.items()}
    j, k, omega, b = short
    adverse = controls(inputs["near"], inputs["far"], j)
    distances = np.arange(DISTANCES["far"] / STEP, PERIOD / (2 * STEP) + 1) * STEP
    region = {
        field: envelope(gain, k - SHORT, omega - frequency(SHORT), distances, TIMES)
        for field, gain in zip(FIELDS, b)
    }
    for field, gain in zip(FIELDS, b):
        row = region[field]
        phase = k * row["sample_distance_m"] - omega * row["sample_time_s"]
        replay = np.hypot(gain @ np.sin(phase), gain @ np.cos(phase))
        row["sample_replay_error"] = abs(replay - row["sample_maximum"])
        row["verified"] &= bool(row["sample_replay_error"] <= CHECK)
    verified = all(row["verified"] for row in checks.values()) and all(adverse.values())
    eligible = verified and all(row["eligible"] for row in passages.values()) and all(
        row["verified"] for row in region.values()
    )
    return {
        "scope": "Airy reference only", "amplitude_per_band_m": A, "check_limit": CHECK,
        "observations": {"samples": TIMES.size, "window_s": [TIMES[0], TIMES[-1]], "step_s": STEP},
        "identities": checks, "synthetic_controls": adverse, "probes": passages,
        "far_distance_m": [distances[0], distances[-1]], "far_step_m": STEP,
        "continuous_short_envelope": region, "status": "eligible" if eligible else "abstain",
    }


if __name__ == "__main__":
    result = report()
    print(json.dumps(result, indent=2, sort_keys=True, allow_nan=False))
    sys.exit(0 if result["status"] == "eligible" else 1)

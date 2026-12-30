#!/usr/bin/env python3
"""Independent Airy oracle and eligibility checks for the Q12-C uniform packet."""

import json
import sys
from pathlib import Path

import numpy as np

if __package__:
    from .patch_reference import probe, split
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    from patch_reference import probe, split


H = G = RHO = 1.0
DX, DT, SAVE_DT = 1 / 16, 1 / 32, 1 / 8
A, PERIOD, LAUNCH_X = 0.001, 128.0, 10.0
K0 = 2 * np.pi * 28 / PERIOD
OMEGA0 = np.sqrt(G * K0 * np.tanh(K0 * H))
SOURCE = "https://arxiv.org/pdf/1311.1073"
IDENTITY_LIMIT = 1e-10
REFERENCE_PEAK_LIMIT = 0.2 * A
PROBES = {"U": 20.0, "D": 48.0}
PASSAGES = {
    "O": (
        ("incident", "right", "U", 0.0, 50.0),
        ("outbound_transmitted", "right", "D", 40.0, 115.0),
    ),
    "W": (
        ("incident", "right", "U", 0.0, 50.0),
        ("outbound_transmitted", "right", "D", 40.0, 115.0),
        ("wall_reflected", "left", "D", 105.0, 180.0),
        ("return_transmitted", "left", "U", 165.0, 240.0),
    ),
}
REFLECTIONS = {"O": ("left", "U", 0.0, 128.0), "W": ("right", "D", 125.0, 203.0)}


def spectrum():
    """Positive wavenumbers, still-water frequencies and launch amplitudes."""
    k = 2 * np.pi * np.arange(18, 39, dtype=float) / PERIOD
    weights = np.exp(-0.5 * ((k - K0) / 0.22) ** 2)
    return k, np.sqrt(G * k * np.tanh(k * H)), A * weights / weights.sum()


def domain(geometry):
    if geometry not in PASSAGES:
        raise ValueError(f"Unknown geometry {geometry!r}")
    return (128.0, 128.0) if geometry == "O" else (64.0, 240.0)


def grid(geometry):
    return (np.arange(round(domain(geometry)[0] / DX)) + 0.5) * DX


def times(geometry):
    return np.arange(round(domain(geometry)[1] / SAVE_DT) + 1) * SAVE_DT


def _gains(k, omega):
    return {"eta": np.ones_like(k), "q": omega / k, "p": RHO * G / np.cosh(k * H)}


def fields(x, t, geometry="O", cell_width=DX):
    """Return analytic native averages of eta, q and gauge bed p (time, space)."""
    domain(geometry)
    k, omega, weights = spectrum()
    amplitude = weights * np.sinc(k * cell_width / (2 * np.pi))
    temporal = np.exp(-1j * np.outer(np.atleast_1d(t), omega))
    xpos = np.atleast_1d(x)
    incident = np.exp(1j * np.outer(k, xpos - LAUNCH_X))
    image = np.exp(1j * np.outer(k, -xpos - LAUNCH_X)) if geometry == "W" else 0
    return {
        key: ((temporal * (amplitude * gain)) @ (incident - image if key == "q" else incident + image)).real
        for key, gain in _gains(k, omega).items()
    }


def _probe_components(geometry):
    """Evaluate the exact adjacent-cell operator directly on each harmonic."""
    t = times(geometry)
    x = np.array(tuple(PROBES.values()))
    k, omega, weights = spectrum()
    temporal = np.exp(-1j * np.outer(t, omega))
    amplitude = weights * np.sinc(k * DX / (2 * np.pi)) * np.cos(k * DX / 2)
    incident = np.exp(1j * np.outer(k, x - LAUNCH_X))
    image = np.exp(1j * np.outer(k, -x - LAUNCH_X)) if geometry == "W" else np.zeros_like(incident)
    return {
        key: ((temporal * (amplitude * gain)) @ incident, (temporal * (amplitude * gain)) @ image)
        for key, gain in _gains(k, omega).items()
    }


def probe_reference(geometry):
    """Closed-form full-cadence probe arrays in U, D order."""
    components = _probe_components(geometry)
    right, left = components["eta"]
    return {
        "time": times(geometry),
        "eta": (right + left).real,
        "q": (components["q"][0] - components["q"][1]).real,
        "p": (components["p"][0] + components["p"][1]).real,
        "right": right.real,
        "left": left.real,
    }


def _maxabs(values):
    return float(np.max(np.abs(values)))


def _identities():
    k, omega, weights = spectrum()
    nodes, gauss = np.polynomial.legendre.leggauss(32)
    z = H * (nodes - 1) / 2
    argument = np.outer(z + H, k)
    velocity = G * k / omega * np.cosh(argument) / np.cosh(k * H)
    pressure_gradient = omega**2 * np.sinh(argument) / np.sinh(k * H)
    expected_pressure = 1 / np.cosh(k * H)
    quadrature_scale = gauss * H / 2
    return {
        "normalized_weights": abs(float(weights.sum() / A) - 1),
        "dispersion_absolute": _maxabs(omega**2 - G * k * np.tanh(k * H)),
        "surface_kinematic_absolute": _maxabs(G * k * np.tanh(k * H) / omega - omega),
        "bed_vertical_velocity_absolute": _maxabs(omega * np.sinh(k * 0.0) / np.sinh(k * H)),
        "discharge_integral_absolute": _maxabs(quadrature_scale @ velocity - omega / k),
        "bed_pressure_momentum_absolute": _maxabs(omega**2 / (G * k * np.sinh(k * H)) - expected_pressure),
        "bed_pressure_vertical_integral_absolute": _maxabs(
            1 - quadrature_scale @ pressure_gradient / G - expected_pressure
        ),
    }


def _wall_checks():
    t = times("W")
    walls = np.array([0.0, 64.0])
    k, omega, weights = spectrum()
    temporal = np.exp(-1j * np.outer(t, omega))
    pressure_slope = 1j * k * weights * _gains(k, omega)["p"]
    phase_difference = np.exp(1j * np.outer(k, walls - LAUNCH_X)) - np.exp(
        1j * np.outer(k, -walls - LAUNCH_X)
    )
    gradient = ((temporal * pressure_slope) @ phase_difference).real
    return {
        "wall_discharge_over_Ac": _maxabs(fields(walls, t, "W", 0)["q"]) / (A * np.sqrt(G * H)),
        "wall_pressure_gradient_over_rhogAk0": _maxabs(gradient) / (RHO * G * A * K0),
    }


def _cell_average_checks():
    nodes, gauss = np.polynomial.legendre.leggauss(16)
    centers = np.array([3.0, *PROBES.values()])
    t = np.array([0.0, 21.25, 187.125])
    samples = (centers[:, None] + nodes * DX / 2).ravel()
    point_values = fields(samples, t, "W", 0)
    native_averages = fields(centers, t, "W")
    scales = {"eta": A, "q": A * np.sqrt(G * H), "p": RHO * G * A}
    return {
        f"{key}_cell_average_error": _maxabs(
            values.reshape(t.size, centers.size, nodes.size) @ (gauss / 2) - native_averages[key]
        ) / scales[key]
        for key, values in point_values.items()
    }


def _observation_checks(geometry, reference):
    t, x = times(geometry), grid(geometry)
    quantities = ("eta", "q", "p", "right", "left")
    checks = {f"{name}_probe_error": 0.0 for name in quantities}
    checks.update(mean_elevation_over_A=0.0, extended_mean_discharge_over_Ac=0.0, split_error_over_A=0.0)
    scale = {"q": A * np.sqrt(G * H), "p": RHO * G * A}
    direction, probe_name, begin, end = REFLECTIONS[geometry]
    spurious_mask = (t >= begin) & (t <= end)
    spurious_column = tuple(PROBES).index(probe_name)
    spurious_difference = np.empty(t.size)
    for start in range(0, t.size, 64):
        rows = slice(start, start + 64)
        raw = fields(x, t[rows], geometry)
        parts = split(raw["eta"], raw["q"], geometry)
        for name in quantities:
            values = raw[name] if name in raw else parts[name]
            observed = np.column_stack([probe(values, xp) for xp in PROBES.values()])
            key = f"{name}_probe_error"
            difference = observed - reference[name][rows]
            checks[key] = max(checks[key], _maxabs(difference) / scale.get(name, A))
            if name == direction:
                spurious_difference[rows] = difference[:, spurious_column]

        direct_right = fields(x, t[rows], "O")["eta"]
        direct_left = fields(-x, t[rows], "O")["eta"] if geometry == "W" else 0.0
        checks["split_error_over_A"] = max(
            checks["split_error_over_A"], _maxabs(parts["right"] - direct_right) / A,
            _maxabs(parts["left"] - direct_left) / A,
        )
        checks["mean_elevation_over_A"] = max(checks["mean_elevation_over_A"], _maxabs(parts["mean_eta"]) / A)
        checks["extended_mean_discharge_over_Ac"] = max(
            checks["extended_mean_discharge_over_Ac"], _maxabs(parts["extended_mean_q"]) / scale["q"]
        )
    expected = reference[direction][spurious_mask, spurious_column]
    error = spurious_difference[spurious_mask]
    ts = t[spurious_mask]
    checks["spurious_reflection_error_over_a"] = _maxabs(error) / A
    reflection = {
        "direction": direction, "probe": probe_name, "window_s": [begin, end],
        "analytic_directional_peak_over_a": _maxabs(expected) / A,
        "analytic_directional_peak_time_s": float(ts[np.argmax(np.abs(expected))]),
        "analytic_subtracted_error_over_a": _maxabs(error) / A,
        "analytic_subtracted_error_time_s": float(ts[np.argmax(np.abs(error))]),
    }
    return checks, reflection


def _support(t, envelope):
    active = envelope >= REFERENCE_PEAK_LIMIT
    begins = np.flatnonzero(np.diff(active.astype(int), prepend=0) == 1)
    ends = np.flatnonzero(np.diff(active.astype(int), append=0) == -1)
    return [[float(t[start]), float(t[end])] for start, end in zip(begins, ends)]


def _correlation_support(wave):
    half_length = wave.size // 2
    center = wave.size - 1
    correlations = np.correlate(wave, wave, mode="full")[center - half_length:center + half_length + 1]
    best = np.max(correlations)
    maxima = np.flatnonzero(correlations == best)
    steps = np.arange(-half_length, half_length + 1)
    off_carrier = np.abs(steps * SAVE_DT * OMEGA0 / (2 * np.pi)) >= 0.5
    off_carrier_peak = float(np.max(correlations[off_carrier]) / best) if best > 0 else None
    return {
        "unique_interior_zero": bool(best > 0 and maxima.size == 1 and maxima[0] == half_length),
        "search_limit_s": half_length * SAVE_DT,
        "runner_up_ratio": float(np.partition(correlations, -2)[-2] / best) if best > 0 else None,
        "half_cycle_or_more_peak_ratio": off_carrier_peak,
    }


def _passage_check(spec, traces, components):
    name, direction, probe_name, begin, end = spec
    t = traces["time"]
    mask = (t >= begin) & (t <= end)
    column = tuple(PROBES).index(probe_name)
    indices = {"right": 0, "left": 1}
    target = np.abs(components[indices[direction]][:, column])
    alternate = np.abs(components[1 - indices[direction]][:, column])
    ts = t[mask]
    wave = traces[direction][mask, column]
    peak = _maxabs(wave)
    maxima = np.flatnonzero(np.abs(wave) == peak)
    index = maxima[0]
    pressure = traces["p"][mask, column]
    correlation = _correlation_support(wave)
    gates = {
        "reference_peak": peak >= REFERENCE_PEAK_LIMIT,
        "unique_interior_peak": bool(maxima.size == 1 and 0 < index < wave.size - 1),
        "unique_interior_correlation": correlation["unique_interior_zero"],
        "finite_nonzero_history_norms": bool(
            all(np.isfinite(norm) and norm > 0 for norm in (np.linalg.norm(wave), np.linalg.norm(pressure)))
        ),
    }
    return {
        "name": name, "direction": direction, "probe": probe_name, "window_s": [begin, end],
        "partial_window": True, "reference_peak_abs": peak, "reference_peak_time_s": float(ts[index]),
        "reference_peak_over_a": peak / A, "correlation_support": correlation,
        "signed_elevation_at_edges_over_a": (wave[[0, -1]] / A).tolist(),
        "directional_envelope_at_edges_over_a": (target[mask][[0, -1]] / A).tolist(),
        "opposite_envelope_at_edges_over_a": (alternate[mask][[0, -1]] / A).tolist(),
        "opposite_envelope_at_directional_peak_over_a": float(alternate[mask][index] / A),
        "opposite_envelope_peak_over_a": _maxabs(alternate[mask]) / A,
        "max_min_envelopes_over_a": _maxabs(np.minimum(target[mask], alternate[mask])) / A,
        "directional_envelope_support_s": _support(t, target),
        "opposite_envelope_support_s": _support(t, alternate),
        "support_display_level_over_a": REFERENCE_PEAK_LIMIT / A,
        "reference_pressure_l2": float(np.linalg.norm(pressure)),
        "gates": gates, "eligible": all(gates.values()),
    }


def self_check():
    """Verify identities, full-grid directions and prospective window eligibility."""
    identities = {**_identities(), **_wall_checks(), **_cell_average_checks()}
    observations, passages, reflections = {}, {}, {}
    for geometry, specs in PASSAGES.items():
        traces = probe_reference(geometry)
        observations[geometry], reflections[geometry] = _observation_checks(geometry, traces)
        components = _probe_components(geometry)["eta"]
        passages[geometry] = [_passage_check(spec, traces, components) for spec in specs]

    identity_errors = [
        *identities.values(),
        *(value for checks in observations.values() for value in checks.values()),
    ]
    verified = bool(all(np.isfinite(v) and v <= IDENTITY_LIMIT for v in identity_errors))
    eligible = verified and all(row["eligible"] for rows in passages.values() for row in rows)
    return {
        "scope": "analytical reference and eligibility",
        "source": SOURCE, "identity_limit": IDENTITY_LIMIT, "identities": identities,
        "observation_checks": observations, "passages": passages, "spurious_reflection": reflections,
        "carrier_period_s": float(2 * np.pi / OMEGA0), "reference_verified": verified,
        "eligible": eligible, "accepted": eligible, "status": "eligible" if eligible else "abstain",
    }


if __name__ == "__main__":
    report = self_check()
    print(json.dumps(report, sort_keys=True, indent=2, allow_nan=False))
    sys.exit(0 if report["eligible"] else 1)

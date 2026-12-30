#!/usr/bin/env python3
"""Independent Airy oracle and eligibility checks for the higher wavenumber packet."""

import json
import sys
from pathlib import Path

import numpy as np

if __package__:
    from . import challenge_reference as low_band
    from .patch_reference import _maxabs, probe, split
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import challenge_reference as low_band
    from patch_reference import _maxabs, probe, split


H, G, RHO = low_band.H, low_band.G, low_band.RHO
DX, DT, SAVE_DT = low_band.DX, low_band.DT, low_band.SAVE_DT
A, PERIOD, LAUNCH_X = low_band.A, low_band.PERIOD, low_band.LAUNCH_X
SOURCE = low_band.SOURCE
IDENTITY_LIMIT = low_band.IDENTITY_LIMIT
REFERENCE_PEAK_LIMIT = low_band.REFERENCE_PEAK_LIMIT
PROBES = low_band.PROBES.copy()
MODES = tuple(range(43, 56))
CARRIER_INDEX = 49
SIGMA = 0.22


def _frequency(k):
    return np.sqrt(G * k * np.tanh(k * H))


def _group_speed(k):
    return G * (np.tanh(k * H) + k * H / np.cosh(k * H)**2) / (2 * _frequency(k))


K0 = 2 * np.pi * CARRIER_INDEX / PERIOD
OMEGA0 = _frequency(K0)
T_STRETCH = float(_group_speed(low_band.K0) / _group_speed(K0))


def _scaled_time(seconds):
    return round(seconds * T_STRETCH / SAVE_DT) * SAVE_DT


PASSAGES = {
    geometry: tuple(
        (name, direction, probe_name, _scaled_time(begin), _scaled_time(end))
        for name, direction, probe_name, begin, end in specs
    )
    for geometry, specs in low_band.PASSAGES.items()
}
REFLECTIONS = {
    geometry: (direction, probe_name, _scaled_time(begin), _scaled_time(end))
    for geometry, (direction, probe_name, begin, end) in low_band.REFLECTIONS.items()
}


def spectrum():
    """Positive wavenumbers, still-water frequencies and launch amplitudes."""
    k = 2 * np.pi * np.array(MODES, dtype=float) / PERIOD
    weights = np.exp(-0.5 * ((k - K0) / SIGMA) ** 2)
    return k, _frequency(k), A * weights / weights.sum()


def domain(geometry):
    length, horizon = low_band.domain(geometry)
    return length, _scaled_time(horizon)


def grid(geometry):
    return (np.arange(round(domain(geometry)[0] / DX)) + 0.5) * DX


def times(geometry):
    return np.arange(round(domain(geometry)[1] / SAVE_DT) + 1) * SAVE_DT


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
        for key, gain in low_band._gains(k, omega).items()
    }


def probe_components(geometry):
    """Complex amplitudes at U and D over every save, as (right, left) for each field.

    The returned discharge image has positive gain. Subtract it when recombining q.
    """
    t = times(geometry)
    x = np.array(tuple(PROBES.values()))
    k, omega, weights = spectrum()
    temporal = np.exp(-1j * np.outer(t, omega))
    amplitude = weights * np.sinc(k * DX / (2 * np.pi)) * np.cos(k * DX / 2)
    incident = np.exp(1j * np.outer(k, x - LAUNCH_X))
    image = np.exp(1j * np.outer(k, -x - LAUNCH_X)) if geometry == "W" else np.zeros_like(incident)
    return {
        key: ((temporal * (amplitude * gain)) @ incident, (temporal * (amplitude * gain)) @ image)
        for key, gain in low_band._gains(k, omega).items()
    }


def probe_reference(geometry):
    """Closed-form full-cadence probe arrays in U, D order."""
    components = probe_components(geometry)
    right, left = components["eta"]
    return {
        "time": times(geometry),
        "eta": (right + left).real,
        "q": (components["q"][0] - components["q"][1]).real,
        "p": (components["p"][0] + components["p"][1]).real,
        "right": right.real,
        "left": left.real,
    }


def _coverage():
    k, omega, weights = spectrum()
    positive = np.arange(1, round(PERIOD / DX) // 2)
    kh = (2 * np.pi * H / PERIOD) * positive
    expected_modes = tuple(positive[(kh > 2.1) & (kh <= 2.7)].tolist())
    return {
        "index": list(MODES), "kH": (k * H).tolist(), "omega_rad_s": omega.tolist(),
        "launch_amplitude_m": weights.tolist(), "carrier_index": CARRIER_INDEX, "sigma_rad_m": SIGMA,
        "complete_band": bool(
            MODES == expected_modes and 2 * CARRIER_INDEX == MODES[0] + MODES[-1]
            and np.all(np.isfinite(weights) & (weights > 0))
        ),
    }


def _timing(geometry):
    length, horizon = domain(geometry)
    _, original_horizon = low_band.domain(geometry)
    t = times(geometry)
    x = grid(geometry)
    original_specs = (*low_band.PASSAGES[geometry], low_band.REFLECTIONS[geometry])
    scaled_specs = (*PASSAGES[geometry], REFLECTIONS[geometry])
    windows = [(old[-2:], scaled[-2:]) for old, scaled in zip(original_specs, scaled_specs, strict=True)]
    rounding = []
    pairs = [(original_horizon, horizon), *(pair for old, scaled in windows for pair in zip(old, scaled))]
    for original, rounded in sorted(set(pairs)):
        nominal = original * T_STRETCH
        save_index = round(rounded / SAVE_DT)
        error = abs(rounded - nominal)
        rounding.append({
            "q12c_s": original, "unrounded_s": nominal, "rounded_s": rounded,
            "save_index": save_index,
            "nearest_save": bool(
                rounded == save_index * SAVE_DT and (
                    error < SAVE_DT / 2 or (error == SAVE_DT / 2 and save_index % 2 == 0)
                )
            ),
        })
    complete_grid = bool(
        x[0] == DX / 2 and x[-1] == length - DX / 2 and np.all(np.diff(x) == DX)
        and x.size == round(length / DX)
    )
    complete_cadence = bool(
        t[0] == 0 and t[-1] == horizon and np.all(np.diff(t) == SAVE_DT)
        and all(0 <= start < end <= horizon and start in t and end in t for _, (start, end) in windows)
        and SAVE_DT == 4 * DT and t.size == round(horizon / DT) // 4 + 1
    )
    return {
        "length_m": length, "dx_m": DX, "dt_s": DT, "saved_dt_s": SAVE_DT,
        "horizon_s": horizon, "steps": round(horizon / DT),
        "native_shape": [int(t.size), int(x.size)],
        "rounding": rounding,
        "complete_grid": complete_grid,
        "complete_cadence": complete_cadence,
        "verified": complete_grid and complete_cadence and all(edge["nearest_save"] for edge in rounding),
    }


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
    pressure_slope = 1j * k * weights * low_band._gains(k, omega)["p"]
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
    checks.update(
        mean_elevation_over_A=0.0, extended_mean_discharge_over_Ac=0.0, split_error_over_A=0.0,
        split_recomposition_error_over_A=0.0,
    )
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
        checks["split_recomposition_error_over_A"] = max(
            checks["split_recomposition_error_over_A"],
            _maxabs(parts["right"] + parts["left"] - raw["eta"]) / A,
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
        "samples": int(ts.size),
        "analytic_directional_peak_over_a": _maxabs(expected) / A,
        "analytic_directional_peak_time_s": float(ts[np.argmax(np.abs(expected))]),
        "analytic_subtracted_error_over_a": _maxabs(error) / A,
        "analytic_subtracted_error_time_s": float(ts[np.argmax(np.abs(error))]),
    }
    return checks, reflection


def _correlation_support(wave, *, cadence, carrier_frequency):
    half_length = wave.size // 2
    center = wave.size - 1
    correlations = np.correlate(wave, wave, mode="full")[center - half_length:center + half_length + 1]
    best = np.max(correlations)
    maxima = np.flatnonzero(correlations == best)
    steps = np.arange(-half_length, half_length + 1)
    off_carrier = np.abs(steps * cadence * carrier_frequency / (2 * np.pi)) >= 0.5
    has_off_carrier_support = best > 0 and off_carrier.any()
    off_carrier_peak = float(np.max(correlations[off_carrier]) / best) if has_off_carrier_support else None
    return {
        "unique_interior_zero": bool(best > 0 and maxima.size == 1 and maxima[0] == half_length),
        "search_limit_s": half_length * cadence,
        "maximizing_lags_s": (steps[maxima] * cadence).tolist(),
        "runner_up_ratio": float(np.partition(correlations, -2)[-2] / best) if best > 0 else None,
        "half_cycle_or_more_peak_ratio": off_carrier_peak,
    }


def _passage_check(spec, traces, components):
    name, direction, probe_name, begin, end = spec
    t = traces["time"]
    mask = (t >= begin) & (t <= end)
    column = tuple(PROBES).index(probe_name)
    indices = {"right": 0, "left": 1}
    target = np.abs(components["eta"][indices[direction]][:, column])
    alternate = np.abs(components["eta"][1 - indices[direction]][:, column])
    ts = t[mask]
    wave = traces[direction][mask, column]
    peak = _maxabs(wave)
    maxima = np.flatnonzero(np.abs(wave) == peak)
    index = maxima[0]
    pressure = traces["p"][mask, column]
    directional_pressure = components["p"][indices[direction]].real[mask, column]
    signals = {"directional_eta": wave, "directional_p": directional_pressure, "raw_p": pressure}
    reference_norms = {key: float(np.linalg.norm(values)) for key, values in signals.items()}
    correlation = _correlation_support(wave, cadence=SAVE_DT, carrier_frequency=OMEGA0)
    gates = {
        "reference_peak": peak >= REFERENCE_PEAK_LIMIT,
        "unique_interior_peak": bool(maxima.size == 1 and 0 < index < wave.size - 1),
        "unique_interior_correlation": correlation["unique_interior_zero"],
        "finite_nonzero_history_norms": all(
            np.isfinite(norm) and norm > 0 for norm in reference_norms.values()
        ),
    }
    simultaneous_envelopes = np.minimum(target[mask], alternate[mask])
    return {
        "name": name, "direction": direction, "probe": probe_name, "window_s": [begin, end],
        "samples": int(ts.size),
        "partial_window": True, "reference_peak_abs": peak, "reference_peak_time_s": float(ts[index]),
        "reference_peak_over_a": peak / A, "correlation_support": correlation,
        "signed_elevation_at_edges_over_a": (wave[[0, -1]] / A).tolist(),
        "directional_envelope_at_edges_over_a": (target[mask][[0, -1]] / A).tolist(),
        "opposite_envelope_at_edges_over_a": (alternate[mask][[0, -1]] / A).tolist(),
        "opposite_envelope_at_directional_peak_over_a": float(alternate[mask][index] / A),
        "opposite_envelope_peak_over_a": _maxabs(alternate[mask]) / A,
        "max_min_envelopes_over_a": _maxabs(simultaneous_envelopes) / A,
        "directional_contour_at_window_edges": (target[mask][[0, -1]] >= REFERENCE_PEAK_LIMIT).tolist(),
        "directional_envelope_support_s": low_band._support(t, target),
        "opposite_envelope_support_s": low_band._support(t, alternate),
        "simultaneous_envelope_support_in_window_s": low_band._support(ts, simultaneous_envelopes),
        "support_display_level_over_a": REFERENCE_PEAK_LIMIT / A,
        "reference_norms_l2": reference_norms,
        "gates": gates, "eligible": all(gates.values()),
    }


def self_check():
    """Verify identities, full-grid directions and prospective window eligibility."""
    identities = {**_identities(), **_wall_checks(), **_cell_average_checks()}
    coverage = _coverage()
    observations, passages, reflections, timing = {}, {}, {}, {}
    for geometry, specs in PASSAGES.items():
        timing[geometry] = _timing(geometry)
        if not timing[geometry]["verified"]:
            continue
        traces = probe_reference(geometry)
        observations[geometry], reflections[geometry] = _observation_checks(geometry, traces)
        components = probe_components(geometry)
        passages[geometry] = [_passage_check(spec, traces, components) for spec in specs]

    identity_errors = [
        *identities.values(),
        *(value for checks in observations.values() for value in checks.values()),
    ]
    verified = (
        coverage["complete_band"] and all(row["verified"] for row in timing.values())
        and all(np.isfinite(v) and v <= IDENTITY_LIMIT for v in identity_errors)
    )
    eligible = verified and all(row["eligible"] for rows in passages.values() for row in rows)
    return {
        "scope": "analytical reference and eligibility",
        "source": SOURCE, "identity_limit": IDENTITY_LIMIT, "identities": identities, "spectrum": coverage,
        "timing": timing,
        "group_speed_m_s": {"j28": float(_group_speed(low_band.K0)), "j49": float(_group_speed(K0))},
        "time_stretch": T_STRETCH,
        "observation_checks": observations, "passages": passages, "spurious_reflection": reflections,
        "carrier_period_s": float(2 * np.pi / OMEGA0), "reference_verified": verified,
        "eligible": eligible, "accepted": eligible, "status": "eligible" if eligible else "abstain",
    }


if __name__ == "__main__":
    report = self_check()
    print(json.dumps(report, sort_keys=True, indent=2, allow_nan=False))
    sys.exit(0 if report["eligible"] else 1)

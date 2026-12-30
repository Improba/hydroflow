#!/usr/bin/env python3
"""Independent quadrature, probe and archive checks for the uniform packet replay."""

from pathlib import Path

import numpy as np

import patch_reference


DX = 1 / 16
DT = 1 / 32
SAVE_DT = 1 / 8
AMPLITUDE = 0.001
WAVENUMBERS = np.arange(16, 45) * (2 * np.pi / 128)
PROBES = {"U": 20, "D": 52}
DOMAINS = {"O": (2048, 3712), "W": (1024, 7168)}
FIELDS = ("eta", "q", "p", "right", "left")
FAMILIES = (("p1-2", "p1-4", "p1-8"), ("odd-1", "odd-3", "odd-5"))
KINDS = (*FAMILIES[0], *FAMILIES[1], "exact")
COLUMN_LIMIT = 1e-10
REFERENCE_LIMIT = AMPLITUDE * 1e-10
RAW_LIMIT = 1e-11

_GAUSS_NODES, _GAUSS_WEIGHTS = np.polynomial.legendre.leggauss(32)
_HEIGHT = (_GAUSS_NODES + 1) / 2
_WEIGHT = _GAUSS_WEIGHTS / 2


def _column_quadrature(kind, kappa):
    """Minimize the integrated kinetic form using samples of admissible shapes."""
    weight = _WEIGHT
    if kind == "exact":
        shape = np.sinh(kappa * _HEIGHT) / np.sinh(kappa)
        derivative = kappa * np.cosh(kappa * _HEIGHT) / np.sinh(kappa)
        slope = kappa / np.sinh(kappa)
    else:
        degree = int(kind[-1])
        if kind.startswith("p1-"):
            # Two active hats per interval. Take the surface hat as the fixed term.
            lower = np.repeat(np.eye(degree + 1)[:-1], len(_HEIGHT), axis=0)
            upper = np.repeat(np.eye(degree + 1)[1:], len(_HEIGHT), axis=0)
            fraction = np.tile(_HEIGHT, degree)[:, None]
            free = np.r_[degree, 1:degree]
            values = ((1 - fraction) * lower + fraction * upper)[:, free]
            derivatives = (degree * (upper - lower))[:, free]
            bed_derivatives = derivatives[0]
            weight = np.tile(_WEIGHT / degree, degree)
        else:
            # The fixed term is s. Each variation s**d - s vanishes at both ends.
            height = _HEIGHT[:, None]
            powers = np.arange(3, degree + 1, 2)
            values = np.column_stack((height, height**powers - height))
            derivatives = np.column_stack((np.ones_like(height), powers * height**(powers - 1) - 1))
            bed_derivatives = np.r_[1, -np.ones(len(powers))]

        root_weight = np.sqrt(weight[:, None])
        design = np.vstack((root_weight * derivatives, root_weight * kappa * values))
        coefficients = np.r_[1, np.linalg.lstsq(design[:, 1:], -design[:, 0], rcond=None)[0]]
        shape, derivative = values @ coefficients, derivatives @ coefficients
        slope = bed_derivatives @ coefficients

    reaction = weight @ (derivative**2 + (kappa * shape)**2)
    gain = 1 - kappa**2 * (weight @ shape) / reaction
    return np.array([reaction, gain, slope])


def _real_array(values, shape):
    array = np.asarray(values)
    if array.dtype.kind not in "fiu" or array.shape != shape or not np.isfinite(array).all():
        raise ValueError(f"Expected finite real values with shape {shape}")
    return np.asarray(array, dtype=float)


def _peak(values):
    return float(np.max(np.abs(values)))


def _columns(column):
    packet_kappa = 2 * np.sin(WAVENUMBERS * DX / 2) / DX
    kappa = np.r_[packet_kappa, 6]
    errors = np.zeros(3)
    results = {}
    sign_mismatches = 0
    short_wave = {}
    packet_minimum = {}
    for kind in KINDS:
        expected = np.stack([_column_quadrature(kind, value) for value in kappa])
        actual = np.stack([_real_array(column(kind, float(value)), (3,)) for value in kappa])
        results[kind] = actual
        errors = np.maximum(errors, np.max(np.abs(actual - expected), axis=0))
        sign_mismatches += int(np.count_nonzero(np.sign(actual[:, 1:]) != np.sign(expected[:, 1:])))
        short_wave[kind] = actual[-1].tolist()
        packet_minimum[kind] = actual[:-1, 1:].min(axis=0).tolist()
    gaps = {}
    for family in FAMILIES:
        levels = family + ("exact",)
        for coarse, fine in zip(levels, levels[1:]):
            gaps[f"{coarse}/{fine}"] = float(np.min(results[coarse][:, 0] - results[fine][:, 0]))

    labels = ("R", "bed_pressure_gain", "bed_slope")
    passed = (np.all(errors <= COLUMN_LIMIT) and sign_mismatches == 0
              and min(gaps.values()) >= -COLUMN_LIMIT and np.all(results["exact"][:, 0] > 0))
    return {
        "passed": bool(passed), "absolute_limit": COLUMN_LIMIT, "packet_modes": len(packet_kappa),
        "max_abs_error": dict(zip(labels, errors.tolist())), "sign_mismatches": sign_mismatches,
        "minimum_nested_R_gaps": gaps, "at_kappa_6_in_R_gain_slope_order": short_wave,
        "packet_minima_in_gain_slope_order": packet_minimum,
    }


def _times(geometry):
    return np.arange(DOMAINS[geometry][1] // 4 + 1) * SAVE_DT


def _replay_fields(replay, geometry, kind, **settings):
    result = replay(geometry, kind, shear=0, **settings)
    shape = (_times(geometry).size,)
    return {
        probe: {field: _real_array(result[probe][field], shape) for field in FIELDS}
        for probe in PROBES
    }


def _frozen_probes(geometry):
    """Use the frozen Airy sum and its two images at the adjacent cell centers."""
    result = {}
    times = _times(geometry)
    for probe, position in PROBES.items():
        centers = position + DX * np.array([-0.5, 0.5])
        raw = patch_reference.fields(centers, times, geometry)
        raw["right"] = patch_reference.fields(centers, times, "O")["eta"]
        raw["left"] = (patch_reference.fields(-centers, times, "O")["eta"] if geometry == "W"
                       else np.zeros_like(raw["eta"]))
        result[probe] = {field: values.mean(axis=1) for field, values in raw.items()}
    return result


def _observed_modes(geometry, kind, *, horizontal=True, midpoint=True, exact_pressure=False,
                    exact_wave=False, omit_face_factor=False, delay_pressure=False):
    """Propagate the independent two-variable oscillator for observable cell values."""
    k = WAVENUMBERS
    c_air = np.sqrt(np.tanh(k) / k)
    kappa = 2 * np.sin(k * DX / 2) / DX if horizontal else k
    face_average = np.cos(k * DX / 2) if horizontal else np.ones_like(k)
    kinetic, gain, _ = np.stack([_column_quadrature(kind, value) for value in kappa]).T
    if exact_pressure:
        gain = 1 / np.cosh(k)
    # The cell-average discharge is the native staggered discharge times the face average.
    # In cell variables eta_t = -i alpha q and q_t = -i beta eta.
    if exact_wave:
        # Change only the wave. The pressure reconstruction still uses the selected column gain.
        alpha, beta = k, k * c_air**2
        omega = phase_rate = k * c_air
    else:
        alpha = kappa / face_average
        beta = kappa * face_average / kinetic
        omega = np.sqrt(alpha * beta)
        phase_rate = 2 / DT * np.arctan(omega * DT / 2) if midpoint else omega
    initial_q = c_air * face_average if omit_face_factor else c_air
    time = _times(geometry)

    def elevation(sample_times):
        phase = np.outer(sample_times, phase_rate)
        return np.cos(phase) - 1j * np.sin(phase) * alpha * initial_q / omega

    eta_modes = elevation(time)
    phase = np.outer(time, phase_rate)
    q_modes = initial_q * np.cos(phase) - 1j * np.sin(phase) * beta / omega
    # On a midpoint step a wrong pressure sample uses eta averaged over the step.
    p_modes = (eta_modes + elevation(time + DT)) / 2 if delay_pressure else eta_modes
    weights = np.exp(-0.5 * ((k - 2 * np.pi * 30 / 128) / 0.22)**2)
    weights *= AMPLITUDE / weights.sum()
    result = {}
    for probe, position in PROBES.items():
        # Integrate each exponential over the two cells adjacent to the probe.
        cell_points = position + DX * _GAUSS_NODES
        outgoing = weights * (_WEIGHT @ np.exp(1j * np.outer(cell_points - 12, k)))
        reflected = (weights * (_WEIGHT @ np.exp(1j * np.outer(-cell_points - 12, k)))
                     if geometry == "W" else 0)
        even, odd = outgoing + reflected, outgoing - reflected
        eta = (eta_modes @ even).real
        q = (q_modes @ odd).real
        q_over_c = ((q_modes / c_air) @ odd).real
        result[probe] = {
            "eta": eta, "q": q, "p": (p_modes @ (gain * even)).real,
            "right": (eta + q_over_c) / 2, "left": (eta - q_over_c) / 2,
        }
    return result


def _field_errors(actual, expected, fields=FIELDS):
    return {
        name: max(_peak(actual[probe][name] - expected[probe][name]) for probe in PROBES)
        for name in fields
    }


def _replays(replay):
    variants = {
        "native": {},
        "exact_horizontal": {"horizontal": False},
        "exact_time": {"midpoint": False},
        "exact_pressure": {"exact_pressure": True},
        "exact_wave": {"exact_wave": True},
        "exact_horizontal_and_time": {"horizontal": False, "midpoint": False},
    }
    native = {}
    limits = {}
    ics = {"eta": 0.0, "q": 0.0}
    checks = dict.fromkeys(variants, 0.0)
    for geometry in DOMAINS:
        frozen = _frozen_probes(geometry)
        for kind in KINDS:
            for name, options in variants.items():
                actual = _replay_fields(replay, geometry, kind, **options)
                expected = _observed_modes(geometry, kind, **options)
                if name == "exact_wave":
                    expected = {p: {**frozen[p], "p": expected[p]["p"]} for p in PROBES}
                checks[name] = max(checks[name], *(_field_errors(actual, expected).values()))
                if name == "native":
                    native[geometry, kind] = actual
                    for field in ics:
                        difference = max(abs(actual[p][field][0] - frozen[p][field][0]) for p in PROBES)
                        ics[field] = max(ics[field], float(difference))
                if name == "exact_horizontal_and_time" and kind == "exact":
                    limits[geometry] = _field_errors(actual, frozen)
    passed = max(*checks.values(), *ics.values(),
                 *(max(e.values()) for e in limits.values())) <= REFERENCE_LIMIT
    return {
        "passed": bool(passed), "absolute_limit": REFERENCE_LIMIT,
        "max_abs_error_by_variant": checks, "max_abs_initial_error": ics,
        "exact_limit_max_abs_error_by_field": limits,
    }, native


def _adverse_controls():
    """Measure departures from the valid independent replay at the frozen cadence."""
    omission, delay = [], []
    for geometry in DOMAINS:
        for kind in ("p1-2", "p1-4"):
            expected = _observed_modes(geometry, kind)
            wrong_q = _observed_modes(geometry, kind, omit_face_factor=True)
            wrong_p = _observed_modes(geometry, kind, delay_pressure=True)
            omission.append(_field_errors(wrong_q, expected, ("q",))["q"])
            delay.append(_field_errors(wrong_p, expected, ("p",))["p"])
    return {
        "passed": min(*omission, *delay) > RAW_LIMIT, "absolute_limit": RAW_LIMIT,
        "omitted_initial_face_factor_smallest_peak_q_error": min(omission),
        "midpoint_pressure_smallest_peak_p_error": min(delay),
    }


def _shear_controls(replay):
    settings = ({}, {"shear": None}, {"shear": 0.5}, {"shear": -0.5})
    accepted = []
    for geometry in DOMAINS:
        for kind in KINDS:
            for option in settings:
                try:
                    replay(geometry, kind, **option)
                except (ValueError, TypeError, NotImplementedError):
                    continue
                accepted.append({"geometry": geometry, "kind": kind, "input": option})
    return {"passed": not accepted, "attempts": len(DOMAINS) * len(KINDS) * len(settings),
            "accepted_invalid_inputs": accepted}


def _mapped_trace(path, shape):
    dtype = np.dtype("<f8")
    if path.stat().st_size != int(np.prod(shape)) * dtype.itemsize:
        raise ValueError(f"Incorrect byte count for {path.name}, expected shape {shape}")
    return np.memmap(path, dtype=dtype, mode="r", shape=shape)


def _raw_probes(path, geometry):
    n, m = DOMAINS[geometry]
    rows = (m // 4 + 1,)
    eta = _mapped_trace(path / "eta.bin", (m + 1, n))[::4]
    discharge = _mapped_trace(path / "psi.bin", (m + 1, n + 1, 4))[::4, :, 3]
    pressure = _mapped_trace(path / "pressure.bin", (*rows, 2))
    result = {}
    for j, (probe, position) in enumerate(PROBES.items()):
        face = round(position / DX)
        # The probe averages two cell discharges, themselves averages of two faces.
        q = discharge[:, face - 1:face + 2] @ np.array([0.25, 0.5, 0.25])
        result[probe] = {
            "eta": _real_array(eta[:, face - 1:face + 1].mean(axis=1), rows),
            "q": _real_array(q, rows), "p": _real_array(pressure[:, j], rows),
        }
    return result


def _archives(traces, native):
    runs = {}
    for geometry in DOMAINS:
        for layout, kind in (("two", "p1-2"), ("four", "p1-4")):
            label = f"{geometry}/{layout}"
            try:
                archived = _raw_probes(traces / geometry / layout, geometry)
                errors = _field_errors(native[geometry, kind], archived, ("eta", "q", "p"))
                runs[label] = {"passed": max(errors.values()) <= RAW_LIMIT, "max_abs_error": errors,
                               "saved_samples_per_probe": len(archived["U"]["eta"])}
            except (OSError, ValueError, KeyError) as error:
                runs[label] = {"passed": False, "error": str(error)}
    return {"passed": all(run["passed"] for run in runs.values()), "absolute_limit": RAW_LIMIT,
            "runs": runs}


def verify(column, replay, traces=None):
    """Check the supplied API and optionally verify all four archived uniform probe histories."""
    report = {}
    native = {}
    for name, check, arguments in (
        ("columns", _columns, (column,)),
        ("replay", _replays, (replay,)),
        ("adverse_controls", _adverse_controls, ()),
        ("shear_refusal", _shear_controls, (replay,)),
    ):
        try:
            result = check(*arguments)
            if name == "replay":
                result, native = result
            report[name] = result
        except (ValueError, TypeError, KeyError, OverflowError, NotImplementedError) as error:
            report[name] = {"passed": False, "error": str(error)}
    report["raw_traces"] = (_archives(Path(traces), native) if traces is not None
                            else {"passed": None, "status": "skipped",
                                  "reason": "No trace directory supplied"})
    report["passed"] = all(check["passed"] is not False for check in report.values())
    return report

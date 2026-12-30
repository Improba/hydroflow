#!/usr/bin/env python3
"""Independent Airy packet reference, frozen by docs/science/patch-protocol.md.

No numerical candidate imports. All public field arrays have shape (time, space).
Pressure is gauge bed-pressure perturbation, and q is depth-integrated discharge.
"""

import json
import sys

import numpy as np

H = G = RHO = 1.0
A = 0.001
DX = 1 / 16
DT = 1 / 32
SAVE_DT = 1 / 8
PERIOD = 128.0
K0 = 2 * np.pi * 30 / PERIOD
OMEGA0 = np.sqrt(G * K0 * np.tanh(K0 * H))
PROBES = (20.0, 52.0)
SOURCE = "https://arxiv.org/pdf/1311.1073"
PASSAGES = (
    ("incident", "right", 0, 0, 42),
    ("transmitted", "right", 1, 46, 112),
    ("wall_return", "left", 1, 96, 166),
    ("returned", "left", 0, 155, 224),
)


def spectrum():
    """Return independent copies of positive k, omega, normalized amplitudes."""
    k = 2 * np.pi * np.arange(16, 45, dtype=float) / PERIOD
    a = np.exp(-0.5 * ((k - K0) / 0.22) ** 2)
    return k, np.sqrt(G * k * np.tanh(k * H)), a * (A / a.sum())


def domain(geometry):
    if geometry not in ("O", "W"):
        raise ValueError("geometry must be O or W")
    return (128.0, 116.0) if geometry == "O" else (64.0, 224.0)


def grid(geometry):
    return (np.arange(round(domain(geometry)[0] / DX)) + 0.5) * DX


def times(geometry):
    return np.arange(round(domain(geometry)[1] / SAVE_DT) + 1) * SAVE_DT


def _sum(x, t, coefficients, derivative=False):
    k, omega, _ = spectrum()
    spatial = np.outer(np.atleast_1d(x) - 12, k)
    temporal = np.outer(np.atleast_1d(t), omega)
    if derivative:
        return ((np.sin(temporal) * (coefficients * k)) @ np.cos(spatial).T
                - (np.cos(temporal) * (coefficients * k)) @ np.sin(spatial).T)
    return ((np.cos(temporal) * coefficients) @ np.cos(spatial).T
            + (np.sin(temporal) * coefficients) @ np.sin(spatial).T)


def fields(x, t, geometry="O", cell_width=DX):
    """Analytical cell averages; cell_width=0 requests point values."""
    domain(geometry)
    x = np.atleast_1d(np.asarray(x, dtype=float))
    k, omega, a = spectrum()
    a = a * np.sinc(k * cell_width / (2 * np.pi))
    coefficients = {"eta": a, "q": a * omega / k, "p": a * RHO * G / np.cosh(k * H)}
    result = {}
    for key, coeff in coefficients.items():
        value = _sum(x, t, coeff)
        if geometry == "W":
            value += (-1 if key == "q" else 1) * _sum(-x, t, coeff)
        result[key] = value
    return result


def split(eta, q, geometry="O"):
    """All-mode periodic FFT split, even/odd wall extension, native-domain return.

    mean_eta and mean_q are native-domain means; extended means are also returned.
    Only the zero mode is suppressed in the directional outputs.
    """
    domain(geometry)
    eta = np.asarray(eta, dtype=float)
    q = np.asarray(q, dtype=float)
    if eta.shape != q.shape or eta.ndim not in (1, 2) or eta.shape[-1] != len(grid(geometry)):
        raise ValueError("expected equal arrays on the frozen complete native grid")
    if not np.all(np.isfinite(eta)) or not np.all(np.isfinite(q)):
        raise ValueError("nonfinite fields")
    n = eta.shape[-1]
    ee = np.concatenate((eta, eta[..., ::-1]), axis=-1) if geometry == "W" else eta
    qq = np.concatenate((q, -q[..., ::-1]), axis=-1) if geometry == "W" else q
    k = np.abs(2 * np.pi * np.fft.fftfreq(ee.shape[-1], d=DX))
    c = np.ones_like(k) * np.sqrt(G * H)
    c[1:] = np.sqrt(G * np.tanh(k[1:] * H) / k[1:])
    eh, qh = np.fft.fft(ee, axis=-1), np.fft.fft(qq, axis=-1)
    eh[..., 0] = 0
    qh[..., 0] = 0
    return {
        "right": np.fft.ifft((eh + qh / c) / 2, axis=-1).real[..., :n],
        "left": np.fft.ifft((eh - qh / c) / 2, axis=-1).real[..., :n],
        "mean_eta": eta.mean(axis=-1), "mean_q": q.mean(axis=-1),
        "extended_mean_eta": ee.mean(axis=-1), "extended_mean_q": qq.mean(axis=-1),
    }


def probe(values, x_probe):
    """Mean of the two cell averages immediately adjacent to a probe face."""
    face = round(x_probe / DX)
    if abs(face * DX - x_probe) > 1e-12 or not 0 < face < np.shape(values)[-1]:
        raise ValueError("probe must be an interior frozen grid face")
    return np.asarray(values)[..., face - 1:face + 1].mean(axis=-1)


def probe_reference(geometry):
    """Full-grid FFT then identical probe averaging at every saved time, in chunks."""
    t, x = times(geometry), grid(geometry)
    out = {key: np.empty((len(t), 2)) for key in ("eta", "q", "p", "right", "left")}
    for start in range(0, len(t), 64):
        sl = slice(start, start + 64)
        raw = fields(x, t[sl], geometry)
        directional = split(raw["eta"], raw["q"], geometry)
        for key in out:
            val = raw[key] if key in raw else directional[key]
            out[key][sl] = np.stack([probe(val, xp) for xp in PROBES], axis=-1)
    out["time"] = t
    return out


def _maxabs(value):
    return float(np.max(np.abs(value)))


def self_check():
    """Reference identities and frozen observability, never candidate acceptance."""
    k, omega, a = spectrum()
    b = 1 / np.cosh(k * H)
    # Independent quadrature of u and of vertical momentum, unit elevation.
    nodes, weights = np.polynomial.legendre.leggauss(32)
    z = H * (nodes - 1) / 2
    weights = weights * H / 2
    vertical = np.outer(z + H, k)
    u = G * k / omega * np.cosh(vertical) / np.cosh(k * H)
    pressure_gradient = omega**2 * np.sinh(vertical) / np.sinh(k * H)
    checks = {
        "weight_sum_over_A": abs(float(a.sum() / A) - 1),
        "dispersion_absolute": _maxabs(omega**2 - G * k * np.tanh(k * H)),
        "bed_pressure_momentum_absolute": _maxabs(omega**2 / (G * k * np.sinh(k * H)) - b),
        "bed_pressure_vertical_integral_absolute": _maxabs(1 - weights @ pressure_gradient / G - b),
        "discharge_integral_absolute": _maxabs(weights @ u - omega / k),
        "surface_kinematic_absolute": _maxabs(G * k / omega * np.tanh(k * H) - omega),
        "bed_vertical_velocity_absolute": _maxabs(np.sinh(np.zeros_like(k))),
    }
    # Outside the packet band: both directions and nonzero means must survive correctly.
    xx = grid("O")
    kt = 2 * np.pi * 73 / PERIOD
    speed = np.sqrt(G * np.tanh(kt * H) / kt)
    rr = A * np.cos(kt * xx + 0.3)
    ll = 0.4 * A * np.sin(kt * xx - 0.7)
    trial = split(rr + ll + 0.2 * A, speed * (rr - ll) + 0.3 * A)
    checks["out_of_band_direction_over_A"] = max(
        _maxabs(trial["right"] - rr), _maxabs(trial["left"] - ll)) / A
    checks["retained_mean_eta_over_A"] = abs(float(trial["mean_eta"] / A) - 0.2)
    checks["retained_mean_q_over_Ac"] = abs(float(trial["mean_q"] / A) - 0.3)
    # Analytic cell integration compared with independent Gauss averaging.
    cx, ct = np.array([3.0, 20.0, 52.0]), np.array([0.0, 21.25, 187.125])
    quadrature = np.zeros((len(ct), len(cx)))
    for node, weight in zip(nodes, weights / H):
        quadrature += weight * fields(cx + node * DX / 2, ct, "W", 0)["eta"]
    checks["cell_average_over_A"] = _maxabs(quadrature - fields(cx, ct, "W")["eta"]) / A
    wall_t = times("W")
    checks["wall_discharge_over_Ac"] = _maxabs(fields([0, 64], wall_t, "W", 0)["q"]) / A
    pc = a * RHO * G / np.cosh(k * H)
    grad = _sum([0, 64], wall_t, pc, True) - _sum([0, -64], wall_t, pc, True)
    checks["wall_pressure_gradient_over_rhogAk0"] = _maxabs(grad) / (RHO * G * A * K0)
    passages, reflection = [], {}
    means = {}
    for geometry in ("O", "W"):
        t, x = times(geometry), grid(geometry)
        max_mean = max_q_mean = max_extended_q_mean = max_split = max_recompose = 0.0
        for start in range(0, len(t), 64):
            ts = t[start:start + 64]
            raw = fields(x, ts, geometry)
            parts = split(raw["eta"], raw["q"], geometry)
            right = fields(x, ts)["eta"]
            left = fields(-x, ts)["eta"] if geometry == "W" else np.zeros_like(right)
            max_mean = max(max_mean, _maxabs(parts["mean_eta"]))
            max_q_mean = max(max_q_mean, _maxabs(parts["mean_q"]))
            max_extended_q_mean = max(max_extended_q_mean, _maxabs(parts["extended_mean_q"]))
            max_split = max(max_split, _maxabs(parts["right"] - right), _maxabs(parts["left"] - left))
            max_recompose = max(max_recompose, _maxabs(parts["right"] + parts["left"] - raw["eta"]))
        checks[geometry + "_mean_elevation_over_A"] = max_mean / A
        checks[geometry + "_extended_mean_discharge_over_Ac"] = max_extended_q_mean / A
        checks[geometry + "_split_over_A"] = max_split / A
        checks[geometry + "_recompose_over_A"] = max_recompose / A
        means[geometry] = {"max_abs_native_mean_eta": max_mean, "max_abs_native_mean_q": max_q_mean}
        traces = probe_reference(geometry)
        for name, direction, index, begin, end in PASSAGES[:2 if geometry == "O" else 4]:
            mask = (t >= begin) & (t <= end)
            values = traces[direction][mask, index]
            peak_index = int(np.argmax(np.abs(values)))
            peak = float(abs(values[peak_index]))
            passages.append({"geometry": geometry, "passage": name, "direction": direction,
                             "probe": "UD"[index], "peak_abs": peak,
                             "peak_time": float(t[mask][peak_index]), "observable": peak >= 0.2 * A})
        index, direction, begin, end = (0, "left", 0, 116) if geometry == "O" else (1, "right", 125, 203)
        mask = (t >= begin) & (t <= end)
        xp = PROBES[index]
        if geometry == "O":
            expected = np.zeros(len(t))
        else:
            expected = fields([xp - DX / 2, xp + DX / 2], t)["eta"].mean(axis=-1)
        error = traces[direction][mask, index] - expected[mask]
        checks[geometry + "_artificial_reflection_over_A"] = _maxabs(error) / A
        reflection[geometry] = {"raw_directional_peak": _maxabs(traces[direction][mask, index]),
                                "analytical_tail_peak": _maxabs(expected[mask]),
                                "error_peak": _maxabs(error)}
    accepted = all(np.isfinite(v) and v <= 1e-10 for v in checks.values())
    accepted = accepted and all(row["observable"] for row in passages)
    return {"accepted": bool(accepted), "scope": "analytical reference only", "source": SOURCE,
            "algebraic_limit": 1e-10, "checks": checks, "means": means,
            "passages": passages, "reflection": reflection}


if __name__ == "__main__":
    report = self_check()
    print(json.dumps(report, sort_keys=True, indent=2, allow_nan=False))
    sys.exit(0 if report["accepted"] else 1)

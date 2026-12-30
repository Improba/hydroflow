"""Independent real-space Fourier weights and history scoring for the fixed mixed column."""

from functools import cache
from math import sqrt

import numpy as np


CELLS = 8192
PERIOD = 512
H = PERIOD / CELLS
A = .001
PROBES = {"near": 100., "far": 170.}
FIELDS = ("eta", "q", "p", "right", "left")
TIMES = np.arange(960, 1793) / 8


@cache
def weights(x):
    """Sum cosine kernels of the real interpolant from cell averages to a point."""
    offset = x / H - .5
    i = np.arange(CELLS)
    nyquist = np.cos(np.pi * offset) * (1 - 2 * (i % 2))
    wavenumber = np.pi / H
    nyquist *= np.pi / 2  # Inverse of the cell average of a Nyquist cosine.
    raw = 1 + nyquist
    directional = 1 + nyquist * sqrt(wavenumber / np.tanh(wavenumber))

    for lo in range(1, CELLS // 2, 128):
        modes = np.arange(lo, min(lo + 128, CELLS // 2))
        kh = np.pi * modes / CELLS
        k = 2 * kh / H
        # The phase modulo a full turn keeps both long and short wavelengths accurate.
        phase = np.remainder(modes[:, None] * (offset - i), CELLS) * (2 * np.pi / CELLS)
        cosines = np.cos(phase)
        pair_weight = 2 * kh / np.sin(kh)
        raw += pair_weight @ cosines
        directional += (pair_weight * np.sqrt(k / np.tanh(k))) @ cosines
    return np.stack((raw, directional), axis=1) / (CELLS * A)


def points(cells, x):
    if (cells.ndim != 3 or cells.shape[1:] != (3, CELLS)
            or cells.dtype != np.float64 or not np.isfinite(cells).all()):
        raise ValueError("invalid native cell block for direct observation")
    kernel = weights(x)
    with np.errstate(over="raise", invalid="raise"):
        eta, q, p = (cells @ kernel[:, 0]).T
        projected = cells[:, 1, :] @ kernel[:, 1]
        return dict(eta=eta, q=q, p=p, right=(eta + projected) / 2, left=(eta - projected) / 2)


def airy():
    """Evaluate the continuous target independently of the Q12-S implementation."""
    modes = np.r_[6:36, 72:153]
    k = np.pi * modes / 256
    amplitude = np.empty_like(k)
    for subset, center, width in ((slice(30), .25, .0625), (slice(30, None), 7*np.pi/16, .22)):
        band = k[subset]
        density = np.exp(-((band - center) / width)**2 / 2)
        amplitude[subset] = density / sum(density)
    omega = np.sqrt(k * np.tanh(k))
    target = {}
    for name, x in PROBES.items():
        wave = amplitude * np.cos((x - 10) * k - TIMES[:, None] * omega)
        eta = np.sum(wave, axis=1)
        q = np.sum(wave * (omega / k), axis=1)
        p = np.sum(wave / np.cosh(k), axis=1)
        target[name] = dict(eta=eta, q=q, p=p, right=eta, left=np.zeros_like(eta))
    return target


def lag(wave, target):
    """Evaluate only overlapping samples for every allowed signed shift."""
    if not wave.any() or not target.any():
        return "zero_series", None
    size = wave.size
    correlations = []
    for shift in range(-416, 417):
        first = max(shift, 0)
        last = min(size, size + shift)
        correlations.append(float(np.sum(wave[first:last] * target[first-shift:last-shift])))
    if not all(map(np.isfinite, correlations)):
        raise ValueError("invalid independent correlation")
    maximum = max(correlations)
    if correlations.count(maximum) != 1:
        return "tied_maximum", None
    shift = correlations.index(maximum) - 416
    return ("endpoint" if abs(shift) == 416 else "ok"), shift


def passage(name, measured, target):
    """Recalculate all seven gates without importing the frozen scorer."""
    if name not in PROBES:
        raise ValueError("invalid independent probe")
    for row in (measured, target):
        if set(row) != set(FIELDS) or any(
            x.shape != TIMES.shape or x.dtype != np.float64 or not np.isfinite(x).all()
            for x in row.values()
        ):
            raise ValueError("invalid independent history")
    with np.errstate(over="raise", divide="raise", invalid="raise"):
        wave, expected = measured["right"], target["right"]
        peak = np.max(np.abs(expected))
        positions = np.flatnonzero(np.abs(expected) == peak)
        norm = np.linalg.norm
        if (min(norm(target[k]) for k in ("eta", "p", "q", "right")) / sqrt(TIMES.size) < .05
                or peak < .2 or len(positions) != 1 or positions[0] in (0, TIMES.size - 1)
                or lag(expected, expected) != ("ok", 0)):
            raise ValueError("ineligible independent target")
        status, shift = lag(wave, expected)
        seconds = None if shift is None else shift / 8
        k = 7 * np.pi / 16 if name == "near" else .25
        cycles = None if seconds is None else seconds * sqrt(k * np.tanh(k)) / (2 * np.pi)

        pressure, bed = measured["p"], target["p"]
        amplitude = float(np.max(np.abs(wave)) / peak)
        history = float(norm(wave - expected) / norm(expected))
        depth = float(abs(np.max(measured["eta"]) - np.max(target["eta"])))
        rms = float(abs(norm(pressure) - norm(bed)) / sqrt(TIMES.size))
        pressure_history = float(norm(pressure - bed) / norm(bed))
        left = float(np.max(np.abs(measured["left"])))
    gates = {
        "amplitude": .90 <= amplitude <= 1.10,
        "elevation_history": history <= .35,
        "lag": status == "ok" and abs(cycles) <= .125,
        "depth": depth <= .10,
        "pressure_rms": rms <= .05,
        "pressure_history": pressure_history <= .35,
        "left": left <= .03,
    }
    return {
        "amplitude_ratio": amplitude, "elevation_relative_l2": history, "lag_status": status,
        "lag_steps": shift, "lag_s": seconds, "lag_cycles": cycles, "depth_max_difference_over_A": depth,
        "pressure_rms_difference_over_scale": rms, "pressure_relative_l2": pressure_history,
        "left_peak_over_A": left, "gates": gates, "passed": all(gates.values()),
    }

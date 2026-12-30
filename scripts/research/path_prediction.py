"""Phase-only change to the main wall return. See docs/science/path-model.md."""

import numpy as np


DX = 1 / 16  # horizontal spacing in metres
DT = 1 / 32
WINDOWS = {"D": (48, 164.875, 282.625), "U": (20, 259, 376.75)}


def _quintic_sigma_squared(x):
    """Squared frequency before midpoint time discretisation at X = kappa**2."""
    denominator = 1 + x * (4 / 33 + x / 495)
    numerator = 1 + x * (5 / 11 + x * (2 / 99 + x / 10395))
    return x * denominator / numerator


def _matched_quintic(x_cubic, sigma_squared):
    """Invert the increasing quintic dispersion function on the lower physical branch."""
    lo = np.zeros_like(x_cubic)
    hi = x_cubic.copy()
    if not np.all((0 < sigma_squared) & (sigma_squared < _quintic_sigma_squared(hi))):
        raise ArithmeticError("Quintic root outside the expected bracket")
    # The midpoint map is one-to-one, so matching sigma squared also matches omega.
    for _ in range(60):
        mid = (lo + hi) / 2
        below = _quintic_sigma_squared(mid) < sigma_squared
        lo = np.where(below, mid, lo)
        hi = np.where(below, hi, mid)
    return 2 * np.arcsin(DX * np.sqrt((lo + hi) / 2) / 2) / DX


def _symbols(k):
    angle = k * DX / 2
    kappa = 2 * np.sin(angle) / DX
    x = kappa**2
    denominator = 1 + 2 * x / 21
    numerator = 1 + x * (3 / 7 + x / 105)
    face_speed = np.sqrt(denominator / numerator)
    pressure = (1 - x / 14 + x**2 / 280) / numerator
    sigma = kappa * face_speed
    omega = 2 * np.arctan(sigma * DT / 2) / DT
    k5 = _matched_quintic(x, sigma**2)
    return omega, k5 - k, face_speed, pressure


def predict(probe, *, shear=None):
    """Return real cubic baselines and complex main image modes on the W return window.

    For name in ('left', 'p') add the real part of name_modes @ expm1(1j * delta_k * L)
    to the baseline at enriched length L in metres. Columns follow increasing cubic k.
    """
    if not isinstance(probe, str) or probe not in WINDOWS:
        raise ValueError("Expected return probe D or U")
    if (not isinstance(shear, (int, float, np.integer, np.floating))
            or isinstance(shear, (bool, np.timedelta64)) or shear != 0):
        raise ValueError("The still-water packet requires explicit real zero shear")

    position, start, end = WINDOWS[probe]
    time = np.arange(int(start * 8), int(end * 8) + 1) / 8
    k = 2 * np.pi * np.arange(43, 56) / 128
    weights = np.exp(-0.5 * ((k - 2 * np.pi * 49 / 128) / 0.22) ** 2)
    amplitude = 0.001 * weights / weights.sum()

    omega, delta_k, face_speed, pressure = _symbols(k)
    angle = k * DX / 2
    mean = np.cos(angle)
    observed = amplitude * (np.sin(angle) / angle) * mean
    airy_speed = np.sqrt(np.tanh(k) / k)
    cell_speed = mean * face_speed

    left = np.zeros_like(time)
    p = np.zeros_like(time)
    for branch in (1, -1):
        launch = (1 + branch * airy_speed / cell_speed) / 2
        for side in (1, -1):
            # A wall image reverses discharge and preserves elevation and pressure.
            phase = k * (side * position - 10) - branch * time[:, None] * omega
            eta = observed * launch * np.exp(1j * phase)
            directional = eta * ((1 - side * branch * cell_speed / airy_speed) / 2)
            bed = eta * pressure
            left += directional.real.sum(axis=1)
            p += bed.real.sum(axis=1)
            if branch == 1 and side == -1:
                left_modes = directional
                p_modes = bed

    return {
        "time": time,
        "k": k,
        "delta_k": delta_k,
        "omega": omega,
        "left": left,
        "p": p,
        "left_modes": left_modes,
        "p_modes": p_modes,
    }

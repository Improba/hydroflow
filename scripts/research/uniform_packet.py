"""Uniform discrete Fourier solution of the U4 launch, in protocol SI units."""

import math
from numbers import Real

import numpy as np


DX = 1 / 16
DT = 1 / 32


def _p1(n, x):
    """Condense pairs of equal intervals, tracking the first nodal value."""
    # Each condensed element has diagonal r and off-diagonal -b.
    r = n + x / (3 * n)
    b = n - x / (6 * n)
    slope = float(n)
    while n > 1:
        ratio = b / (2 * r)
        slope *= ratio
        b *= ratio
        r -= b
        n //= 2
    return r, b / r, slope


def _odd(degree, x):
    """Rational forms from the constrained odd monomial moments in uniform-packet.md."""
    if degree == 1:
        r = 1 + x / 3
        return r, (1 - x / 6) / r, 1.0
    if degree == 3:
        denominator = 1 + 2 * x / 21
        energy = 1 + 3 * x / 7 + x**2 / 105
        slope = 1 - x / 14
        pressure = slope + x**2 / 280
    else:  # degree 5
        denominator = 1 + 4 * x / 33 + x**2 / 495
        energy = 1 + 5 * x / 11 + 2 * x**2 / 99 + x**3 / 10395
        slope = 1 - x / 22 + x**2 / 792
        pressure = slope - x**3 / 33264
    return energy / denominator, pressure / energy, slope / denominator


def column(kind, kappa):
    """Return energy coefficient R, instantaneous bed gain and shape slope at bed."""
    if not math.isfinite(kappa) or kappa <= 0:
        raise ValueError("the column requires a finite positive wavenumber")
    kappa = float(kappa)
    if kind == "exact":
        decay = math.exp(-kappa)
        r = kappa / math.tanh(kappa)
        gain = 2 * decay / (1 + decay**2)
        return r, gain, r * gain
    if kind in ("p1-2", "p1-4", "p1-8"):
        return _p1(int(kind[-1]), kappa**2)
    if kind in ("odd-1", "odd-3", "odd-5"):
        return _odd(int(kind[-1]), kappa**2)
    raise ValueError(f"unknown uniform column {kind!r}")


def replay(geometry, kind, *, horizontal=True, midpoint=True, exact_pressure=False,
           exact_wave=False, shear=None):
    """Evaluate every U and D save. Require the caller to prescribe zero shear.

    The defaults retain staggered differences and implicit midpoint. Turning
    either off replaces that part of the dynamics by its continuous analogue.
    exact_pressure changes the bed transfer alone, retaining the computed wave.
    exact_wave uses the analytical wave with the original numerical bed transfer.
    """
    if isinstance(shear, bool) or not isinstance(shear, Real) or shear != 0:
        raise ValueError("the uniform replay requires explicit zero shear")
    if geometry not in ("O", "W"):
        raise ValueError(f"unknown geometry {geometry!r}")

    k = 2 * np.pi * np.arange(16, 45) / 128
    weights = np.exp(-0.5 * ((k - 2 * np.pi * 30 / 128) / 0.22) ** 2)
    theta = k * DX / 2
    # Cell integration and the mean of the two cells at a probe always apply.
    observed = (0.001 * weights / weights.sum()) * np.sinc(theta / np.pi) * np.cos(theta)
    c = np.sqrt(np.tanh(k) / k)
    kappa = 2 * np.sin(theta) / DX if horizontal else k
    face_mean = np.cos(theta) if horizontal else 1.0
    r, gain, _ = np.array([column(kind, v) for v in kappa]).T
    if exact_pressure:
        gain = 1 / np.cosh(k)
    speed = 1 / np.sqrt(r)
    omega = kappa * speed
    if midpoint:
        omega = 2 * np.arctan(omega * DT / 2) / DT

    if exact_wave:
        if exact_pressure or not horizontal or not midpoint:
            raise ValueError("the exact-wave control uses the native discrete gain")
        # Keep G(kappa) above but restore exact propagation and the exact cell flux.
        speed = c
        face_mean = 1.0
        omega = np.sqrt(k * np.tanh(k))

    # A pure continuum launch usually excites both discrete eigenvectors.
    # The initial face discharge must give c after averaging to cell centres.
    end = 116 if geometry == "O" else 224
    t = np.arange(8 * end + 1) / 8
    rotation = np.exp(-1j * np.outer(t, omega))
    ratio = c / (face_mean * speed)
    forward = (1 + ratio) * rotation / 2
    backward = (1 - ratio) * rotation.conj() / 2
    elevation = forward + backward
    discharge = face_mean * speed * (forward - backward)

    traces = {}
    for probe, position in (("U", 20), ("D", 52)):
        base = observed * np.exp(1j * k * (position - 12))
        image = observed * np.exp(1j * k * (-position - 12)) if geometry == "W" else 0
        even = elevation * (base + image)
        odd = discharge * (base - image)
        # Split cell fields mode by mode using the continuum speed at physical k.
        traces[probe] = {
            "eta": even.real.sum(axis=1),
            "q": odd.real.sum(axis=1),
            "p": (gain * even.real).sum(axis=1),
            "right": ((even.real + odd.real / c) / 2).sum(axis=1),
            "left": ((even.real - odd.real / c) / 2).sum(axis=1),
        }
    return traces

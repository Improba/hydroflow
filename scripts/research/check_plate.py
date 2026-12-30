"""Synthetic checks of the linear bed load on an ideal rectangular plate."""

import json
from math import cos, cosh, pi, sin

import numpy as np
from numpy.polynomial.legendre import leggauss

# Nominal dimensions only. These tests do not infer the wetted footprint.
A, B = 0.508, 0.464
DEPTH = 2.0
TOLERANCE = 1e-12


def sinc(x):
    return sin(x) / x if x else 1.0


def response(k, angle):
    """Downward force per unit surface amplitude divided by rho g A B."""
    return sinc(k * cos(angle) * A / 2) * sinc(k * sin(angle) * B / 2) / cosh(k * DEPTH)


def integrate(k, angle):
    """Integrate the real-space phasor over a rotated plate in tank coordinates."""
    nodes, weights = leggauss(16)
    u, v = np.meshgrid(nodes * A / 2, nodes * B / 2)
    x = u * cos(angle) - v * sin(angle)
    # Evaluate the hyperbolic attenuation using decaying exponentials.
    decay = np.exp(-k * DEPTH)
    pressure = np.exp(1j * k * x) * 2 * decay / (1 + decay**2)
    return (weights @ pressure @ weights) / 4


def check():
    ks = (0, 0.25, 1, 2, 3)
    angles = (0, pi / 8, pi / 4, pi / 2, pi * 9 / 8)
    errors = [abs(integrate(k, t) - response(k, t)) for k in ks for t in angles]
    reverse = max(abs(response(k, t) - response(k, t + pi)) for k in ks for t in angles)
    # Equal, opposite amplitudes at the centre, propagating along unlike edges.
    # A point gauge cancels exactly, while the spatial mean need not vanish.
    residual = abs(integrate(2, 0) - integrate(2, pi / 2))
    if not (max(errors) <= TOLERANCE and reverse <= TOLERANCE and residual > TOLERANCE):
        raise ValueError("Rectangle, reversal or cancellation control failed")
    return {
        "scope": "Synthetic linear waves only, no instrument readings",
        "nominal_edges_m": [A, B],
        "depth_m": DEPTH,
        "wave_numbers_per_m": ks,
        "relative_angles_rad": angles,
        "absolute_numerical_tolerance": TOLERANCE,
        "max_normalized_quadrature_error": float(max(errors)),
        "max_normalized_reversal_difference": reverse,
        "zero_center_nonzero_mean_at_k_2": float(residual),
    }


if __name__ == "__main__":
    print(json.dumps(check(), indent=2, allow_nan=False))

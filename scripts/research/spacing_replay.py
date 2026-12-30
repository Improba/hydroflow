"""Independent quadrature and real travelling-wave replay of the Q12-S launch."""

import numpy as np


AMPLITUDE = 0.001
CONSISTENCY = 1e-10


def _launch_band(first, last, centre, sigma):
    k = (2 * np.pi / 512) * np.arange(first, last + 1)
    weights = np.exp(-0.5 * ((k - centre) / sigma) ** 2)
    return k, AMPLITUDE * weights / np.sum(weights)


def _column(space, k):
    # Six Gauss points exactly integrate polynomials through degree eleven.
    nodes, weights = np.polynomial.legendre.leggauss(6)
    y = (nodes + 1) / 2
    weights = weights / 2
    root_weights = np.sqrt(weights)
    b1 = (y**3 - y) / 2
    d1 = (3 * y**2 - 1) / 2
    b2 = (7 * y**5 - 10 * y**3 + 3 * y) / 8
    d2 = (35 * y**4 - 30 * y**2 + 3) / 8
    ratio = 1287 / 8870
    directions = {
        "one": [],
        "reduced": [(b1 + ratio * b2, d1 + ratio * d2)],
        "cubic": [(b1, d1)],
        "quintic": [(b1, d1), (b2, d2)],
    }
    if space not in directions:
        raise ValueError(f"Unknown column space {space!r}")
    speed = np.empty_like(k)
    bed_gain = np.empty_like(k)
    for i, wave_number in enumerate(k):
        # The squared norm is the quadrature of f'² + k² f².
        base = np.concatenate((root_weights, wave_number * y * root_weights))
        shape = y.copy()
        if directions[space]:
            samples = [
                np.concatenate((db * root_weights, wave_number * b * root_weights))
                for b, db in directions[space]
            ]
            design = np.column_stack(samples)
            coeff, _, rank, _ = np.linalg.lstsq(design, -base, rcond=None)
            if rank != len(samples):
                raise ArithmeticError("Rank-deficient column minimization")
            base = base + design @ coeff
            for value, (b, _) in zip(coeff, directions[space]):
                shape += value * b
        energy = base @ base
        speed[i] = 1 / np.sqrt(energy)
        bed_gain[i] = 1 - wave_number**2 * (weights @ shape) / energy
    return speed, bed_gain


def replay(space):
    """Return SI mode histories and single-band probe histories at fixed zero shear."""
    long_band = _launch_band(6, 35, 0.25, 0.0625)
    short_band = _launch_band(72, 152, 2 * np.pi * 28 / 128, 0.22)
    k, amplitude = (np.concatenate(pair) for pair in zip(long_band, short_band))
    airy_speed = np.sqrt(np.tanh(k) / k)
    launch_q = amplitude * airy_speed
    speed, bed_gain = _column(space, k)
    forward = (amplitude + launch_q / speed) / 2
    backward = (amplitude - launch_q / speed) / 2

    # Include the launch in exactly the same evolution as the saved observations.
    times = np.r_[0., np.arange(120 * 8, 224 * 8 + 1) / 8]
    angle = np.outer(times, k * speed)
    cosine, sine = np.cos(angle), np.sin(angle)
    eta = (forward + backward) * cosine + 1j * (backward - forward) * sine
    q = speed * ((forward - backward) * cosine - 1j * (forward + backward) * sine)
    for field, initial, target in (("eta", eta[0], amplitude), ("q", q[0], launch_q)):
        if not np.all(np.abs(initial - target) <= CONSISTENCY * AMPLITUDE):
            raise ArithmeticError(f"Initial Airy {field} mismatch")
    eta, q = eta[1:], q[1:]
    p = bed_gain * eta

    probes = {}
    for name, distance in (("near", 90), ("far", 160)):
        outgoing = forward * np.cos(distance * k - angle[1:])
        incoming = backward * np.cos(distance * k + angle[1:])
        elevations = outgoing + incoming
        discharges = speed * (outgoing - incoming)
        projected = discharges / airy_speed
        signals = {
            "eta": elevations,
            "q": discharges,
            "p": bed_gain * elevations,
            "right": (elevations + projected) / 2,
            "left": (elevations - projected) / 2,
        }
        probes[name] = {field: values.sum(axis=1) / AMPLITUDE for field, values in signals.items()}
    return eta, q, p, probes

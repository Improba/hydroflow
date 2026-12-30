"""Independent discrete solution for the two bands in docs/science/distant-cost.md.

All amplitudes are in SI units, relative to x = 10 m. Each positive harmonic
includes its conjugate partner. Take the real part after applying spatial phase.
"""

from functools import cache

import numpy as np
from numpy.polynomial import Polynomial
from numpy.polynomial.legendre import leggauss


_H = 1 / 16
_DT = 1 / 32
_CELLS = 8192
_STEPS = np.arange(0, 7169, 4)
_LONG = np.arange(6, 36)
_SHORT = np.arange(72, 153)
_K = (2 * np.pi / 512) * np.concatenate((_LONG, _SHORT))
_S = np.sin(_K * _H / 2) / (_K * _H / 2)
_C = np.cos(_K * _H / 2)
_SPEED = np.sqrt(np.tanh(_K) / _K)


def _band(indices, centre, width):
    k = (2 * np.pi / 512) * indices
    weights = np.exp(-0.5 * ((k - centre) / width)**2)
    return 0.001 * weights / weights.sum()


_LAUNCH = _S * np.concatenate((
    _band(_LONG, 0.25, 0.0625),
    _band(_SHORT, 2 * np.pi * 28 / 128, 0.22),
))


def _basis(space):
    y = Polynomial([0, 1])
    cubic = (y**3 - y) / 2
    quintic = (7 * y**5 - 10 * y**3 + 3 * y) / 8
    if space == 'one':
        return (y,)
    if space == 'reduced':
        return y, cubic + (1287 / 8870) * quintic
    if space == 'cubic':
        return y, cubic
    if space == 'quintic':
        return y, cubic, quintic
    raise ValueError('unknown column space')


def _transfers(space, shear):
    """Return face profiles, cell eta/q for a right wave, bed gain and phase per step."""
    if (not isinstance(shear, (int, float, np.integer, np.floating))
            or np.asarray(shear).dtype.kind not in 'iuf' or shear != 0):
        raise ValueError('known numeric zero shear required')
    basis = _basis(space)
    nodes, weights = leggauss(6)
    y, weights = (nodes + 1) / 2, weights / 2
    values = np.stack([b(y) for b in basis])
    slopes = np.stack([b.deriv()(y) for b in basis])
    stiffness = (slopes * weights) @ slopes.T
    gram = (values * weights) @ values.T
    kappa = 2 * np.sin(_K * _H / 2) / _H
    mass = stiffness + kappa[:, None, None]**2 * gram

    # Fix f[0] = 1 and impose stationarity in every remaining direction.
    profiles = np.ones((_K.size, len(basis)))
    if len(basis) > 1:
        free = np.linalg.solve(mass[:, 1:, 1:], -mass[:, 1:, :1])
        profiles[:, 1:] = free[:, :, 0]
    inertia = np.einsum('mi,mij,mj->m', profiles, mass, profiles)
    integral = profiles @ (values @ weights)
    gain = 1 - kappa**2 * integral / inertia
    phase = 2 * np.arctan(_DT * kappa / (2 * np.sqrt(inertia)))
    return profiles, np.sqrt(inertia) / _C, gain, phase


def _endpoints(impedance, gain, phase):
    """Rotate the physical launch through n midpoint steps, retaining both branches."""
    angle = _STEPS[:, None] * phase
    u, v = np.cos(angle), np.sin(angle)
    eta = _LAUNCH * (u - 1j * impedance * _SPEED * v)
    discharge = _LAUNCH * (_SPEED * u - 1j * v / impedance)
    return eta, discharge, gain * eta


def oracle(space, *, shear):
    """Return initial faces (8193, N) and native cell modes (eta, q, p).

    Faces include the repeated periodic seam. Each complex128 field has
    shape (1793, 111), ordered by save then indices 6..35 and 72..152.
    """
    profiles, impedance, gain, phase = _transfers(space, shear)
    distance = np.arange(_CELLS) * _H - 10
    face_q = _LAUNCH * _SPEED / _C
    faces = np.cos(distance[:, None] * _K) @ (face_q[:, None] * profiles)
    return np.vstack((faces, faces[0])), _endpoints(impedance, gain, phase)


@cache
def _cell_basis():
    distance = (np.arange(_CELLS) + 0.5) * _H - 10
    angle = _K[:, None] * distance
    return np.vstack((np.cos(angle), -np.sin(angle)))


def cells(modes, start, stop):
    """Sum modes directly for saves [start, stop), returning (stop-start, 3, 8192).

    Use successive slices to bound memory. The spatial factors are shared
    across slices and all four spaces.
    """
    if not 0 <= start <= stop <= _STEPS.size:
        raise ValueError('invalid native save range')
    block = np.stack([field[start:stop] for field in modes], axis=1)
    coefficients = np.concatenate((block.real, block.imag), axis=2)
    values = coefficients.reshape(-1, 2 * _K.size) @ _cell_basis()
    return values.reshape(stop - start, 3, _CELLS)


def point_modes(modes):
    """Return (eta, q, p) for the frozen scorer, each complex128 (833, 111)."""
    # Adjacent faces have already been averaged in the native cell discharge.
    return tuple(field[-833:] / _S for field in modes)


def missing_branch(space, *, shear):
    """Fault for cells() or point_modes(). Keep only the right-moving projection."""
    _, impedance, gain, phase = _transfers(space, shear)
    right = 0.5 * _LAUNCH * (1 + impedance * _SPEED)
    eta = right * np.exp(-1j * _STEPS[:, None] * phase)
    return eta, eta / impedance, gain * eta


def wrong_pressure(space, *, shear):
    """Fault for cells() or point_modes(). Save the last step's midpoint pressure."""
    _, impedance, gain, phase = _transfers(space, shear)
    eta, discharge, pressure = _endpoints(impedance, gain, phase)
    # Undo one step, not a whole save interval. Launch has no preceding step.
    previous = np.cos(phase) * eta[1:] + 1j * impedance * np.sin(phase) * discharge[1:]
    pressure[1:] = gain * (previous + eta[1:]) / 2
    return eta, discharge, pressure

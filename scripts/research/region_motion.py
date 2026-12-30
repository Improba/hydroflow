"""Single-state midpoint flow for the finite-region experiment.

See docs/science/region-protocol.md and docs/science/wave-junction.md.
All vertical matrices use the cumulative discharge basis b0, b1, b2.
"""

from numbers import Integral, Real

import numpy as np
from scipy import sparse
from scipy.sparse.linalg import splu


H = 1 / 16  # horizontal spacing, unit water depth
DT = 1 / 32
SAVE = 4
GRIDS = {"O": (2048, 6432), "W": (1024, 12056)}
REGIONS = {"east": (26, 46), "west": (22, 42)}

# Horizontal and vertical kinetic energy, respectively.
K = np.array([1, 1 / 5, 1 / 9])
G = np.array([
    [1 / 3, -1 / 15, 0],
    [-1 / 15, 2 / 105, -1 / 315],
    [0, -1 / 315, 2 / 693],
])

# Each row integrates one basis function from 0 to y in powers y^2, y^4, y^6.
PRIMITIVE = np.array([
    [1 / 2, 0, 0],
    [-1 / 4, 1 / 8, 0],
    [3 / 16, -5 / 16, 7 / 48],
])


def _operators(n, periodic, layout):
    """Return native indices into an exported face row, D and the kinetic Gram matrix."""
    face = np.arange(n + 1)
    if layout in REGIONS:
        left, right = REGIONS[layout]
        quintic = (left < H * face) & (H * face < right)
    else:
        quintic = np.full(n + 1, layout == "quintic")
    active = np.ones((n + 1, 3), dtype=bool)
    active[:, 2] = quintic
    active[n] = False
    if not periodic:
        active[0] = False
    native = np.flatnonzero(active)

    # Fold the last periodic face onto the first. Restrict columns to native
    # unknowns before forming D.T so virtual work uses the same inclusion.
    cell = np.arange(n)
    right_face = (cell + 1) % n if periodic else cell + 1
    difference = sparse.csr_matrix(
        (np.repeat([-1 / H, 1 / H], n), (np.tile(cell, 2), np.r_[cell, right_face])),
        shape=(n, n + 1),
    )
    d = sparse.kron(difference, sparse.eye(3), format="csr")[:, native]
    metric = sparse.kron(sparse.eye(n), G, format="csr")
    mass = sparse.diags(K[native % 3], format="csc") + d.T @ metric @ d
    return native, d, mass.tocsc()


def _launch(n, periodic, native, mass):
    """Fix the Airy elevation and top discharge, then minimise kinetic energy."""
    k = (2 * np.pi / 128) * np.arange(43, 56)
    carrier = 2 * np.pi * 49 / 128
    weights = np.exp(-0.5 * ((k - carrier) / 0.22) ** 2)
    angle = k * H / 2
    amplitude = (0.001 / weights.sum()) * weights * np.sin(angle) / angle
    speed = np.sqrt(k * np.tanh(k)) / k

    def modes(x, parity):
        direct = np.cos(np.outer(x - 10, k))
        if not periodic:
            direct += parity * np.cos(np.outer(-x - 10, k))
        return direct

    eta = modes((np.arange(n) + 0.5) * H, 1) @ amplitude
    fixed = native % 3 == 0
    faces = native[fixed] // 3
    psi = np.empty(native.size)
    psi[fixed] = modes(faces * H, -1) @ (amplitude * speed / np.cos(angle))
    free_rows = mass[~fixed, :]
    psi[~fixed] = splu(free_rows[:, ~fixed]).solve(-(free_rows[:, fixed] @ psi[fixed]))
    return eta, psi


def _pressure(eta, d, acceleration):
    """Recover the eliminated pressure from P' = D a and P(1) = eta."""
    result = np.empty((eta.size, 4))
    result[:, 1:] = (d @ acceleration).reshape(-1, 3) @ PRIMITIVE
    result[:, 0] = eta - result[:, 1:].sum(axis=1)
    return result


def _trace(geometry, layout, block_steps):
    n, total = GRIDS[geometry]
    periodic = geometry == "O"
    native, d, mass = _operators(n, periodic, layout)
    eta, psi = _launch(n, periodic, native, mass)
    b = d[::3]  # only b0 contributes at the free surface
    force = b.T.tocsr()
    half = DT / 2
    midpoint = splu((mass + half**2 * (force @ b)).tocsc())
    endpoint = splu(mass)

    def bed_pressure():
        return _pressure(eta, d, endpoint.solve(force @ eta))[:, 0].copy()

    saved = bed_pressure()
    for first in range(0, total, block_steps):
        steps = min(block_steps, total - first)
        elevations = np.empty((steps + 1, n))
        profiles = np.zeros((steps + 1, n + 1, 3))
        pressure = np.empty((steps, n, 4))
        bed = np.empty((steps // SAVE + 1, n))
        elevations[0] = eta
        profiles[0].flat[native] = psi
        bed[0] = saved
        for i in range(steps):
            # M a = B.T eta_mid with eta_mid = eta - half B (psi + half a).
            acceleration = midpoint.solve(force @ (eta - half * (b @ psi)))
            rate = -(b @ (psi + half * acceleration))
            pressure[i] = _pressure(eta + half * rate, d, acceleration)
            eta += DT * rate
            psi += DT * acceleration
            elevations[i + 1] = eta
            profiles[i + 1].flat[native] = psi
            if (i + 1) % SAVE == 0:
                saved = bed_pressure()
                bed[(i + 1) // SAVE] = saved
        if periodic:
            profiles[:, -1] = profiles[:, 0]
        fields = dict(eta=elevations, psi=profiles, pressure=pressure, bed=bed)
        if not all(np.isfinite(field).all() for field in fields.values()):
            raise FloatingPointError(f"nonfinite field in block starting at step {first}")
        yield dict(first_step=first, **fields)


def blocks(geometry, layout, *, shear=None, block_steps=64):
    """Stream native fields for O or W with cubic, quintic, east or west faces."""
    if not isinstance(shear, Real) or isinstance(shear, (bool, np.bool_, np.timedelta64)) or shear != 0:
        raise ValueError("the experiment requires explicit real zero shear")
    if not isinstance(geometry, str) or geometry not in GRIDS:
        raise ValueError("expected geometry O or W")
    if not isinstance(layout, str) or layout not in ("cubic", "quintic", *REGIONS):
        raise ValueError("unknown face layout")
    if (
        not isinstance(block_steps, Integral)
        or isinstance(block_steps, np.timedelta64)
        or not SAVE <= block_steps <= 64
        or block_steps % SAVE
    ):
        raise ValueError("block_steps must be a multiple of four from 4 to 64")
    return _trace(geometry, layout, int(block_steps))

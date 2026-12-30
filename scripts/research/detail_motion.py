"""Native cell histories for the higher wavenumber uniform packet and its controls."""

from numbers import Integral, Real

import numpy as np

if __package__:
    from .challenge_motion import PERIOD, _native
    from .uniform_packet import DT, DX, column
else:
    from challenge_motion import PERIOD, _native
    from uniform_packet import DT, DX, column


def _column_kind(degree, horizontal, midpoint):
    if not all(isinstance(flag, (bool, np.bool_)) for flag in (horizontal, midpoint)):
        raise ValueError("horizontal and midpoint must be booleans")
    if isinstance(degree, str) and degree == "exact":
        if horizontal != midpoint:
            raise ValueError("the exact column requires either both discrete operators or neither")
        return "exact"
    if not isinstance(degree, Integral) or isinstance(degree, np.timedelta64) or degree not in (3, 5):
        raise ValueError("the higher wavenumber packet requires integer degree 3 or 5, or 'exact'")
    return f"odd-{int(degree)}"


def motion(geometry, degree, *, shear=None, horizontal=True, midpoint=True):
    """Return time, elevation, cell discharge and instantaneous bed pressure in SI.

    The candidates use degree 3 or 5 with staggered differences and midpoint.
    False selects the continuous operator for the corresponding control.
    Degree 'exact' replaces the vertical column alone or completes the all-exact control.
    """
    if not isinstance(shear, Real) or isinstance(shear, (bool, np.timedelta64)) or shear != 0:
        raise ValueError("the higher wavenumber packet requires explicit zero shear")
    if not isinstance(geometry, str) or geometry not in ("O", "W"):
        raise ValueError("the higher wavenumber packet requires geometry O or W")
    kind = _column_kind(degree, horizontal, midpoint)

    modes = np.arange(43, 56)
    k = 2 * np.pi * modes / PERIOD
    weights = np.exp(-0.5 * ((k - 2 * np.pi * 49 / PERIOD) / 0.22) ** 2)
    theta = k * DX / 2
    # Integrate over each cell and place the FFT origin at the first cell centre.
    launch = 0.001 * weights / weights.sum() * np.sinc(theta / np.pi) * np.exp(1j * (theta - 10 * k))

    kappa = 2 * np.sin(theta) / DX if horizontal else k
    symbols = np.array([column(kind, value) for value in kappa])
    if not np.isfinite(symbols).all() or (symbols <= 0).any():
        raise ValueError("the launch band requires positive column energy, pressure gain and bed slope")
    energy, gain, _ = symbols.T
    speed = 1 / np.sqrt(energy)
    frequency = kappa * speed
    if midpoint:
        frequency = 2 * np.arctan(frequency * DT / 2) / DT
    end = 201 if geometry == "O" else 376.75
    time = np.arange(int(8 * end) + 1) / 8
    rotation = np.exp(-1j * np.outer(time, frequency))

    # Match the initial cell discharge on both branches. The face-to-cell
    # factor is separate from the adjacent-cell probe average applied later.
    cell_speed = speed * np.cos(theta) if horizontal else speed
    ratio = np.sqrt(np.tanh(k) / k) / cell_speed
    forward = launch * (1 + ratio) * rotation / 2
    backward = launch * (1 - ratio) * rotation.conj() / 2
    elevation = forward + backward
    discharge = cell_speed * (forward - backward)
    eta = _native(geometry, modes, elevation, 1)
    q = _native(geometry, modes, discharge, -1)
    p = _native(geometry, modes, gain * elevation, 1)
    return time, eta, q, p

"""Native cell histories for the frozen uniform wave packet experiments."""

from numbers import Real
from typing import NamedTuple

import numpy as np

if __package__:
    from .reduced_column import column as reduced_column
    from .uniform_packet import DT, DX, column as uniform_column
else:
    from reduced_column import column as reduced_column
    from uniform_packet import DT, DX, column as uniform_column


class _Packet(NamedTuple):
    period: int
    first_mode: int
    last_mode: int
    carrier: int
    launch_position: int
    periodic_end: float
    wall_end: float


_PACKETS = {
    "original": _Packet(128, 16, 44, 30, 12, 116, 224),
    "lower": _Packet(128, 18, 38, 28, 10, 128, 240),
    "higher": _Packet(128, 43, 55, 49, 10, 201, 376.75),
    "crossing": _Packet(130, 37, 49, 43, 10, 179.5, 341.875),
}
_POLYNOMIAL_KINDS = {"cubic": "odd-3", "quintic": "odd-5"}
_SAVE_INTERVAL = 1 / 8


def _native(geometry, cells, modes, amplitudes, parity):
    """Sum the cell-centred harmonics and apply their wall image if needed."""
    spectrum = np.zeros((len(amplitudes), cells // 2 + 1), dtype=np.complex128)
    spectrum[:, modes] = amplitudes / 2
    periodic = np.fft.irfft(spectrum, n=cells, axis=1, norm="forward")
    if geometry == "O":
        return periodic
    # Cell i pairs with cell N-1-i at -x modulo the period.
    native, reflected = np.hsplit(periodic, 2)
    return native + parity * reflected[:, ::-1]


def motion(packet, geometry, kind, *, shear=None):
    """Return time, elevation, cell discharge and endpoint bed pressure in SI.

    Each row covers the complete native grid at one frozen saved instant.
    Geometry O is periodic and W is bounded by two rigid walls.
    """
    if isinstance(shear, (bool, np.bool_, np.timedelta64)) or not isinstance(shear, Real) or shear != 0:
        raise ValueError("uniform motion requires explicit real zero shear")
    if not isinstance(packet, str) or packet not in _PACKETS:
        raise ValueError(f"unknown uniform packet {packet!r}")
    if not isinstance(geometry, str) or geometry not in ("O", "W"):
        raise ValueError(f"unknown geometry {geometry!r}")
    if not isinstance(kind, str) or (kind != "reduced" and kind not in _POLYNOMIAL_KINDS):
        raise ValueError(f"unknown column kind {kind!r}")

    spec = _PACKETS[packet]
    modes = np.arange(spec.first_mode, spec.last_mode + 1)
    k = 2 * np.pi * modes / spec.period
    carrier = 2 * np.pi * spec.carrier / spec.period
    weights = np.exp(-0.5 * ((k - carrier) / 0.22) ** 2)
    theta = k * DX / 2
    # Integrate each launch harmonic and start the transform at the first cell centre.
    launch = (0.001 * weights / weights.sum() * np.sinc(theta / np.pi)
              * np.exp(1j * (theta - spec.launch_position * k)))

    kappa = 2 * np.sin(theta) / DX
    if kind == "reduced":
        symbols = np.array([reduced_column(value, shear=shear) for value in kappa])
    else:
        symbols = np.array([uniform_column(_POLYNOMIAL_KINDS[kind], value) for value in kappa])
    if not np.isfinite(symbols).all() or (symbols <= 0).any():
        raise ValueError("the launch band requires positive column energy, pressure gain and bed slope")
    energy, gain, _ = symbols.T
    speed = 1 / np.sqrt(energy)
    # The midpoint update rotates each branch by this frequency times DT per step.
    frequency = 2 * np.arctan(kappa * speed * DT / 2) / DT
    end = spec.periodic_end if geometry == "O" else spec.wall_end
    time = np.arange(int(end / _SAVE_INTERVAL) + 1) * _SAVE_INTERVAL
    rotation = np.exp(-1j * np.outer(time, frequency))

    # Face averaging gives q/E = +/- speed*cos(theta) for the two eigenvectors.
    # Their superposition matches the prescribed Airy cell discharge at launch.
    cell_speed = speed * np.cos(theta)
    ratio = np.sqrt(np.tanh(k) / k) / cell_speed
    forward = launch * (1 + ratio) * rotation / 2
    backward = launch * (1 - ratio) * rotation.conj() / 2
    elevation = forward + backward
    discharge = cell_speed * (forward - backward)
    cells = int(spec.period / DX)
    eta = _native(geometry, cells, modes, elevation, 1)
    q = _native(geometry, cells, modes, discharge, -1)
    # The column gain uses endpoint acceleration from the spatial balance.
    p = _native(geometry, cells, modes, gain * elevation, 1)
    return time, eta, q, p

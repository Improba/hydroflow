"""Full native cell histories for the frozen uniform packet challenge."""

from numbers import Integral, Real

import numpy as np

if __package__:
    from .uniform_packet import DT, DX, column
else:
    from uniform_packet import DT, DX, column


PERIOD = 128
CELLS = int(PERIOD / DX)


def _native(geometry, modes, amplitudes, parity):
    """Sum the real parts of cell-centred harmonics, then apply the wall image."""
    spectrum = np.zeros((len(amplitudes), CELLS // 2 + 1), dtype=np.complex128)
    # The unnormalised inverse transform supplies each conjugate partner.
    spectrum[:, modes] = amplitudes / 2
    periodic = np.fft.irfft(spectrum, n=CELLS, axis=1, norm="forward")
    if geometry == "O":
        return periodic
    # Cell i at x=(i+1/2) dx is paired with cell N-1-i at -x modulo the period.
    native, reflected = np.hsplit(periodic, 2)
    return native + parity * reflected[:, ::-1]


def motion(geometry, degree, *, shear=None):
    """Return time, elevation, cell discharge and instantaneous bed pressure in SI.

    Only the prescribed 21 harmonics are admitted. The probe averaging and
    directional split are separate observations on the returned fields.
    """
    if not isinstance(shear, Real) or isinstance(shear, (bool, np.timedelta64)) or shear != 0:
        raise ValueError("the packet challenge requires explicit zero shear")
    if not isinstance(geometry, str) or geometry not in ("O", "W"):
        raise ValueError("the packet challenge requires geometry O or W")
    if not isinstance(degree, Integral) or isinstance(degree, np.timedelta64) or degree not in (3, 5):
        raise ValueError("the packet challenge requires integer degree 3 or 5")

    modes = np.arange(18, 39)
    k = 2 * np.pi * modes / PERIOD
    weights = np.exp(-0.5 * ((k - 2 * np.pi * 28 / PERIOD) / 0.22) ** 2)
    theta = k * DX / 2
    # Integrate each launch harmonic and shift the FFT origin to the first cell centre.
    launch = 0.001 * weights / weights.sum() * np.sinc(theta / np.pi) * np.exp(1j * (theta - 10 * k))
    kappa = 2 * np.sin(theta) / DX
    symbols = np.array([column(f"odd-{int(degree)}", value) for value in kappa])
    if not np.isfinite(symbols).all() or (symbols <= 0).any():
        raise ValueError("the launch band requires positive column energy, pressure gain and bed slope")
    energy, gain, _ = symbols.T

    speed = 1 / np.sqrt(energy)
    frequency = 2 * np.arctan(kappa * speed * DT / 2) / DT
    end = 128 if geometry == "O" else 240
    time = np.arange(8 * end + 1) / 8
    rotation = np.exp(-1j * np.outer(time, frequency))

    # Face averaging gives q/E = +/- speed*cos(theta) for the two eigenvectors.
    # Excite both to reproduce the prescribed initial cell discharge.
    cell_speed = speed * np.cos(theta)
    ratio = np.sqrt(np.tanh(k) / k) / cell_speed
    forward = launch * (1 + ratio) * rotation / 2
    backward = launch * (1 - ratio) * rotation.conj() / 2
    elevation = forward + backward
    discharge = cell_speed * (forward - backward)
    eta = _native(geometry, modes, elevation, 1)
    q = _native(geometry, modes, discharge, -1)
    p = _native(geometry, modes, gain * elevation, 1)
    return time, eta, q, p

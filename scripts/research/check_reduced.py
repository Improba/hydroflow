"""Independent modal recurrence and probe observations for the Q12-R screen."""

import numpy as np
from numpy.polynomial import Polynomial
from numpy.polynomial.legendre import leggauss

DX = 1 / 16
DT = 1 / 32


def column(k, kind):
    """Integrate kinetic and pressure moments in monomial coordinates."""
    y = Polynomial([0, 1])
    b0 = y
    b1 = (y**3 - y) / 2
    b2 = (7 * y**5 - 10 * y**3 + 3 * y) / 8
    if kind == "cubic":
        basis = [b0, y**3]
    elif kind == "quintic":
        basis = [b0, y**3, y**5]
    elif kind == "reduced":
        basis = [b0, b1 + (1287 / 8870) * b2]
    else:
        raise ValueError("unknown column")
    z, w = leggauss(8)
    z, w = (z + 1) / 2, w / 2
    vals = np.array([b(z) for b in basis])
    deriv = np.array([b.deriv()(z) for b in basis])
    surface = np.array([b(1) for b in basis])
    integral = vals @ w
    x = (2 * np.sin(k * DX / 2) / DX) ** 2
    r, gain = np.empty(len(k)), np.empty(len(k))
    for i, xx in enumerate(x):
        matrix = (deriv * w) @ deriv.T + xx * ((vals * w) @ vals.T)
        coeff = np.linalg.solve(matrix, surface)
        coeff /= surface @ coeff
        r[i] = coeff @ matrix @ coeff
        gain[i] = 1 - xx * (integral @ coeff) / r[i]
    return r, gain


def independent(packet, geometry, kind):
    """Return all saved probe histories in U, D order, including both directions."""
    if geometry not in ("O", "W"):
        raise ValueError("unknown geometry")
    specs = {
        "original": (128, 16, 44, 30, 12, 52, 116, 224),
        "lower": (128, 18, 38, 28, 10, 48, 128, 240),
        "higher": (128, 43, 55, 49, 10, 48, 201, 376.75),
        "crossing": (130, 37, 49, 43, 10, 48, 179.5, 341.875),
    }
    if packet not in specs:
        raise ValueError("unknown packet")
    period, lo, hi, carrier, origin, down, end_o, end_w = specs[packet]
    k = 2 * np.pi * np.arange(lo, hi + 1) / period
    weights = np.exp(-0.5 * ((k - 2 * np.pi * carrier / period) / 0.22) ** 2)
    weights *= 0.001 / weights.sum()
    c = np.sqrt(np.tanh(k) / k)
    kap = 2 * np.sin(k * DX / 2) / DX
    face = np.cos(k * DX / 2)
    inertia, gain = column(k, kind)
    # Cell discharge and elevation obey this two-variable midpoint system.
    # q = cos(k dx/2) Q, so continuity uses Q = q / cos and the force gains cos.
    a = kap / face
    b = kap * face / inertia
    det = 1 + DT**2 * a * b / 4
    diag = (1 - DT**2 * a * b / 4) / det
    eq = -1j * DT * a / det
    qe = -1j * DT * b / det
    eta = np.ones(len(k), dtype=complex)
    q = c.astype(complex)
    n = round((end_o if geometry == "O" else end_w) * 8) + 1
    time = np.arange(n) / 8
    result = {name: np.empty((n, 2)) for name in ("eta", "q", "p", "right", "left")}
    probes = np.array([20, down])[:, None]
    filt = weights * np.sinc(k * DX / (2 * np.pi)) * face
    direct = filt * np.exp(1j * k * (probes - origin))
    image = filt * np.exp(1j * k * (-probes - origin)) if geometry == "W" else 0
    for step in range(n):
        e = np.real((direct + image) @ eta)
        flux = np.real((direct - image) @ q)
        pressure = np.real((direct + image) @ (gain * eta))
        split_flux = np.real((direct - image) @ (q / c))
        result["eta"][step] = e
        result["q"][step] = flux
        result["p"][step] = pressure
        result["right"][step] = (e + split_flux) / 2
        result["left"][step] = (e - split_flux) / 2
        for _ in range(4):
            eta, q = diag * eta + eq * q, qe * eta + diag * q
    return {"time": time, **result}


if __name__ == "__main__":
    for packet in ("original", "lower", "higher", "crossing"):
        for geometry in ("O", "W"):
            for kind in ("cubic", "quintic", "reduced"):
                output = independent(packet, geometry, kind)
                assert all(np.isfinite(v).all() for v in output.values())
                assert all(output[key].shape == (len(output["time"]), 2)
                           for key in ("eta", "q", "p", "right", "left"))
    print("Independent histories: finite and complete")

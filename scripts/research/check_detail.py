"""Independent modal recurrence and direct polynomial moments for Q12-H."""

import numpy as np


def independent(geometry, degree):
    """Return adjacent-cell probe histories in U, D order at every save."""
    if geometry not in ("O", "W") or degree not in (3, 5):
        raise ValueError("expected geometry O or W and degree 3 or 5")
    dx, dt = 1.0 / 16, 1.0 / 32
    steps = 6432 if geometry == "O" else 12056
    k = 2 * np.pi * np.arange(43, 56) / 128
    theta = k * dx / 2
    kap = 2 * np.sin(theta) / dx
    h = np.cos(theta)
    c = np.sqrt(np.tanh(k) / k)
    weights = np.exp(-0.5 * ((k - 2 * np.pi * 49 / 128) / 0.22) ** 2)
    weights *= 0.001 / weights.sum()

    # Integrate each pair of monomials exactly and impose f(1) = 1.
    powers = np.arange(1, degree + 1, 2)
    i, j = powers[:, None], powers[None, :]
    gains, energies = [], []
    for x in kap**2:
        moments = i * j / (i + j - 1) + x / (i + j + 1)
        column = np.linalg.solve(moments, np.ones(len(powers)))
        energy = 1 / column.sum()
        coefficients = column * energy
        integral = np.sum(coefficients / (powers + 1))
        energies.append(energy)
        gains.append(1 - x * integral / energy)
    energy, gain = np.array(energies), np.array(gains)
    if np.any(energy <= 0) or np.any(gain <= 0):
        raise ValueError("invalid column")

    # Fourier phase includes cell integration, face-to-cell observation,
    # and the full launch phase. Q is a face discharge amplitude.
    amplitude = weights * np.sinc(theta / np.pi) * h * np.exp(-1j * k * 10)
    pos = np.exp(1j * np.outer(k, [20, 48])) * amplitude[:, None]
    neg = np.exp(-1j * np.outer(k, [20, 48])) * amplitude[:, None]
    e = np.ones_like(k, dtype=complex)
    q = (c / h).astype(complex)
    out = {key: np.empty((steps // 4 + 1, 2)) for key in ("eta", "q", "p", "right", "left")}

    # Cayley transform of the two-variable system, applied at every step.
    a = 1j * kap * dt / 2
    den = 1 + (kap * dt / 2) ** 2 / energy
    diag = (1 - (kap * dt / 2) ** 2 / energy) / den
    eq = -2 * a / den
    qe = -2 * a / (energy * den)
    for step in range(steps + 1):
        if step % 4 == 0:
            index = step // 4
            ec = e[:, None] * pos
            qc = (h * q)[:, None] * pos
            if geometry == "W":
                ec += e[:, None] * neg
                qc -= (h * q)[:, None] * neg
            out["eta"][index] = ec.real.sum(axis=0)
            out["q"][index] = qc.real.sum(axis=0)
            out["p"][index] = (gain[:, None] * ec).real.sum(axis=0)
            # On the image branch the sign of the physical wavenumber reverses.
            right = (e + h * q / c)[:, None] * pos / 2
            left = (e - h * q / c)[:, None] * pos / 2
            if geometry == "W":
                right += (e - h * q / c)[:, None] * neg / 2
                left += (e + h * q / c)[:, None] * neg / 2
            out["right"][index] = right.real.sum(axis=0)
            out["left"][index] = left.real.sum(axis=0)
        e, q = diag * e + eq * q, qe * e + diag * q
    return out


if __name__ == "__main__":
    for geometry in ("O", "W"):
        for degree in (3, 5):
            result = independent(geometry, degree)
            assert all(np.isfinite(v).all() for v in result.values())
            assert np.max(np.abs(result["right"] + result["left"] - result["eta"])) < 1e-14
            assert result["eta"].shape == ((1609 if geometry == "O" else 3015), 2)
            print(geometry, degree, "finite, shape and split verified")

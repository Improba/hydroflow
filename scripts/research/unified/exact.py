"""Closed forms for the hard cases, derived without the Rust code. Depth H = 10 m unless given."""

import numpy as np

G = 9.81
H = 10.0


def ritter(x, t):
    """Dry-bed dam break, dam at x = 0, water on the left (Ritter 1892)."""
    c = np.sqrt(G * H)
    h = np.clip((2 * c - x / t) / 3, 0, c) ** 2 / G
    return h


def planar(x, t, a, s, deep):
    """Thacker (1981): the surface stays a plane. Centre X = s cos(w t), h = D (1 - (x-X)^2/a^2)."""
    w = np.sqrt(2 * G * deep) / a
    return np.maximum(deep * (1 - ((x - s * np.cos(w * t)) / a) ** 2), 0), s * w


def bessel(n, z):
    """J0 or J1 from the integral representation."""
    th = (np.arange(400) + 0.5) * np.pi / 400
    return np.cos(n * th[:, None] - z[None, :] * np.sin(th)[:, None]).mean(0)


def beach_runup(amp, cot):
    """Highest run-up of the wave A sech^2(k x) on a plane beach (Synolakis 1987).

    Linear theory gives the shoreline motion as sum of 2 a_i exp(-iwt) / (J0 - i J1), and the
    Carrier-Greenspan transform keeps the same maximum for the nonlinear equations.
    """
    a = amp * H
    k = np.sqrt(a / (H * H * (H + a)))
    c = np.sqrt(G * H)
    t = np.linspace(-150, 350, 2**14, endpoint=False)
    incident = a / np.cosh(k * c * t) ** 2
    f = np.fft.rfft(incident)
    w = 2 * np.pi * np.fft.rfftfreq(t.size, t[1] - t[0])
    keep = np.abs(f) > 1e-9 * np.abs(f).max()
    z = 2 * w[keep] * H * cot / c
    out = np.zeros_like(f)
    # rfft uses exp(+iwt), so the sign of i J1 flips.
    out[keep] = 2 * f[keep] / (bessel(0, z) + 1j * bessel(1, z))
    return np.fft.irfft(out, t.size).max()


def breaking_runup(amp):
    """Laboratory fit for broken solitary waves on a 1:19.85 beach (Synolakis 1987)."""
    return 1.109 * amp**0.582 * H


def bore(fr):
    """Mass and momentum jump: depth behind, speed, energy lost per second, width and density."""
    h2 = H / 2 * (np.sqrt(1 + 8 * fr**2) - 1)
    s = fr * np.sqrt(G * H)
    loss = G * H * s * (h2 - H) ** 3 / (4 * H * h2)
    return h2, s, loss


def channel(slope, h, n, k, enriched):
    """Speed after k time scales from rest. u' (1 + e S^2) = g S - g n^2 u^2 / h^(4/3).

    With bed pressure, w = u b_x and q = h b_x u', so inertia grows by S^2 (S is db/dx).
    """
    un = h ** (2 / 3) * np.sqrt(slope) / n
    return un * np.tanh(k / (1 + (slope**2 if enriched else 0)))


if __name__ == "__main__":
    print("run-up, exact integral / asymptotic law, m:")
    for amp in (0.005, 0.0185):
        law = 2.831 * np.sqrt(19.85) * amp**1.25 * H
        print(f"  A/H={amp}: {beach_runup(amp, 19.85):.4f}  (KdV width law {law:.4f})")
    for fr in (1.2, 1.5, 2.0):
        print("  bore", fr, bore(fr))

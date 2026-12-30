"""Checks of the layered model (layers.rs). Limits written before the first run.

  0. Same code path as before: layers:0 against sw, layers:1 against full, RMS
     difference over RMS signal <= 1e-9 for level 0 and <= 1e-4 for level 1 (the
     old solver stops at a relative residual of 1e-6, the new one is direct).
  1. Still water over the bar: speed <= 1e-12 m/s. Volume drift <= 1e-10.
  2. Standing waves: frequency within 0.1 % of the discrete-vertical formula.
  3. Dingemans case A, rule of check_flume.py. Two layers: at every gauge from 4
     to 6 at most half the one-layer error, and at most 0.35 at gauges 2 to 6.
     Grid: errors with DX 0.1 and 0.05 differ by at most 0.05.
  4. Level 1 before the bar, 2 from the bar on: at most 0.05 above level 2
     everywhere at every gauge, reflection at the change of level <= 1 % of the
     incident amplitude, elapsed time <= 90 %.

Usage: check_layers.py formula                      checks the dispersion formulas
       check_layers.py disp KH LEVEL RUN.csv
       check_layers.py same A.csv B.csv
       check_layers.py phase MEASURED.csv NAME=RUN.csv ...
       check_layers.py shift MEASURED.csv NAME=RUN.csv ...
       check_layers.py soliton RUN.csv
       check_layers.py reflect T UNIFORM.csv MIXED.csv
"""
import sys

import numpy as np

import check_flume

G = 9.81


def eigen(layers, x):
    """omega^2 h / g from the discrete equations themselves, h = g = 1, k = x.

    Unknown p_0..p_(L-1). Layer accelerations: u_t = -k (1 + (p_l + p_(l+1))/2),
    w_t = (p_l - p_(l+1))/d. Constraint k: d/2 div(u_k + u_(k-1)) + w_k - w_(k-1) = 0.
    """
    if layers == 0:
        return x * x
    d, n = 1 / layers, layers
    u = np.zeros((n, n + 1))  # coefficients on p, then the constant
    w = np.zeros((n, n + 1))
    for j in range(n):
        u[j, n] = 1
        for i in (j, j + 1):
            if i < n:
                u[j, i] += 0.5
                w[j, i] += (1 if i == j else -1) / d
    a = np.zeros((n, n + 1))
    for j in range(n):
        a[j] = d / 2 * x * x * u[j] + w[j]
        if j:
            a[j] += d / 2 * x * x * u[j - 1] - w[j - 1]
    p = np.linalg.solve(a[:, :n], -a[:, n])
    return x * x * (u[:, :n] @ p + u[:, n]).mean()


def closed(layers, x):
    s = x / 2 / layers if layers else 0
    a, b = (1 + s) ** (2 * layers), (1 - s) ** (2 * layers)
    return x * (a - b) / (a + b) if layers else x * x


def formula():
    print("kh, then sqrt(omega^2 h/g)/kh for levels 0 to 4 and Airy (closed form minus discrete system)")
    for x in (0.5, 1, 1.7, 2, 3.6, 4):
        e = [np.sqrt(eigen(n, x)) / x for n in range(5)]
        c = [np.sqrt(closed(n, x)) / x for n in range(5)]
        gap = max(abs(a - b) for a, b in zip(e, c))
        print(x, " ".join(f"{v:.5f}" for v in e), f"{np.sqrt(np.tanh(x) / x):.5f}", f"gap {gap:.1e}")
    x = 1.3
    print("two layers, x^2(1+x^2/16)/(1+3x^2/8+x^4/256) minus system:",
          x**2 * (1 + x**2 / 16) / (1 + 3 * x**2 / 8 + x**4 / 256) - eigen(2, x))


def disp(kh, level, path):
    a = np.loadtxt(path, delimiter=",")
    t, y = a[:, 0], a[:, 1]
    unit = np.sqrt(G / 10)
    w = np.sqrt(closed(level, kh)) * unit

    def miss(v):
        c = np.column_stack([np.cos(v * t), np.sin(v * t)])
        return np.sum((c @ np.linalg.lstsq(c, y, rcond=None)[0] - y) ** 2)

    lo, hi = 0.9 * w, 1.1 * w
    for _ in range(60):
        m1, m2 = lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo)
        lo, hi = (lo, m2) if miss(m1) < miss(m2) else (m1, hi)
    airy = np.sqrt(kh * np.tanh(kh)) * unit
    print(f"kh {kh} level {level}: omega/formula - 1 = {lo / w - 1:+.2e},",
          f"omega/Airy - 1 = {lo / airy - 1:+.4f}")


def soliton(path):
    """Crest speed between the probes against the third-order solution of Euler (Fenton 1972)."""
    a = np.loadtxt(path, delimiter=",")
    t, top = [], []
    for i in range(1, a.shape[1]):
        j = a[:, i].argmax()
        c = np.polyfit(a[j - 3:j + 4, 0] - a[j, 0], a[j - 3:j + 4, i], 2)
        t.append(a[j, 0] - c[1] / 2 / c[0])
        top.append((c[2] - c[1] ** 2 / 4 / c[0]) / 10)
    speed = 400 / np.diff(t) / np.sqrt(G * 10)
    e = (np.array(top)[1:] + np.array(top)[:-1]) / 2
    exact = 1 + e / 2 - 3 * e**2 / 20 + 3 * e**3 / 56
    print(f"{path}: H/h", e.round(4), " speed/sqrt(gh)", speed.round(4),
          " minus Euler", (speed - exact).round(4))


def same(a, b):
    a, b = (np.loadtxt(p, delimiter=",") for p in (a, b))
    d = np.sqrt(np.mean((a[:, 1:] - b[:, 1:]) ** 2, axis=0) / np.mean(b[:, 1:] ** 2, axis=0))
    print("relative RMS difference per probe", " ".join(f"{v:.1e}" for v in d))


def spectrum(t, y, period, n=3):
    """Complex amplitudes of harmonics 1 to n."""
    w = 2 * np.pi / period
    cols = [np.ones_like(t)] + [f(k * w * t) for k in range(1, n + 2) for f in (np.cos, np.sin)]
    c = np.linalg.lstsq(np.column_stack(cols), y, rcond=None)[0]
    return c[1:2 * n + 1:2] - 1j * c[2:2 * n + 2:2]


def shifted(t, y):
    """Spectra at all gauges with time measured from the first harmonic at gauge 1."""
    z = np.array([spectrum(t, y[:, i], check_flume.T) for i in range(6)])
    turn = np.angle(z[0, 0])
    return z * np.exp(-1j * turn * np.arange(1, 4))


def phase(measured, runs):
    ref = shifted(*check_flume.window(measured, 70.0))
    for arg in runs:
        name, path = arg.split("=")
        z = shifted(*check_flume.window(path, 100.0))
        deg = np.degrees(np.angle(z / ref))
        for n in range(3):
            print(f"{name:10s} harmonic {n + 1} phase error (deg), gauges 1-6:",
                  " ".join(f"{v:7.1f}" for v in deg[:, n]))


def shift(measured, runs):
    """Diagnostic, not a score: error left at each gauge after its own best time shift."""
    t, m = check_flume.window(measured, 70.0)
    ref, period = shifted(t, m), check_flume.T
    for arg in runs:
        name, path = arg.split("=")
        z = shifted(*check_flume.window(path, 100.0))
        lag = np.linspace(-0.5, 0.5, 2001)
        turn = np.exp(1j * 2 * np.pi / period * np.outer(lag, np.arange(1, 4)))
        size = np.sqrt((abs(ref) ** 2).sum(1))
        e = [np.sqrt((abs(turn * z[i] - ref[i]) ** 2).sum(1)) / size[i] for i in range(6)]
        print(f"{name:10s} shift (s)", " ".join(f"{lag[v.argmin()]:+.3f}" for v in e),
              " error left", " ".join(f"{v.min():.3f}" for v in e))


def reflect(period, a, b):
    """Extra signal of the mixed run in front of the change of level, at gauges 1 to 3."""
    a, b = (np.loadtxt(p, delimiter=",") for p in (a, b))
    keep = a[:, 0] > 100 - 10 * period
    za, zb = (np.array([spectrum(v[keep, 0], v[keep, i], period)[0] for i in range(1, 7)]) for v in (a, b))
    print("first harmonic (mm), uniform", " ".join(f"{1e3 * abs(v):.3f}" for v in za),
          " mixed", " ".join(f"{1e3 * abs(v):.3f}" for v in zb))
    print("difference / incident (%)", " ".join(f"{100 * abs(v):.3f}" for v in (zb - za) / abs(za[0])))


if __name__ == "__main__":
    what, *rest = sys.argv[1:]
    if what == "formula":
        formula()
    elif what == "disp":
        disp(float(rest[0]), int(rest[1]), rest[2])
    elif what == "soliton":
        soliton(*rest)
    elif what == "same":
        same(*rest)
    elif what == "phase":
        phase(rest[0], rest[1:])
    elif what == "shift":
        shift(rest[0], rest[1:])
    elif what == "reflect":
        reflect(float(rest[0]), *rest[1:])

"""Compare the flume runs with the water levels measured by Dingemans (1994), case A.

Rule fixed before the first run. Over the last ten periods, after aligning time
on the first gauge only, the error is RMS(model - measured) / RMS(measured).
  1. Enriched everywhere: at most 0.35 at every gauge up to the crest (2 to 4)
     and at most half the shallow-water error behind the crest (5 and 6).
  2. Adaptive: at most 0.05 above the run enriched everywhere, at every gauge.
Usage: check_flume.py MEASURED.csv NAME=RUN.csv ...
       check_flume.py MEASURED.csv            prints the height used as forcing
"""
import sys

import numpy as np

T = 2.857


def harmonics(t, y, n=4):
    w = 2 * np.pi / T
    cols = [np.ones_like(t)] + [f(k * w * t) for k in range(1, n + 1) for f in (np.cos, np.sin)]
    c = np.linalg.lstsq(np.column_stack(cols), y, rcond=None)[0]
    return np.hypot(c[1::2], c[2::2]), np.arctan2(c[2], c[1])


def window(path, end):
    a = np.loadtxt(path, delimiter=",", comments="#", skiprows=1)
    a = a[(a[:, 0] >= end - 10 * T) & (a[:, 0] <= end)]
    return a[:, 0], a[:, 1:7] - a[:, 1:7].mean(0)


def main():
    t, m = window(sys.argv[1], 70.0)
    amp, phase = harmonics(t, m[:, 0])
    print(f"measured first harmonic height at gauge 1: {2 * amp[0]:.5f} m")
    heights = [(1e3 * harmonics(t, m[:, i])[0][:3]).round(1).tolist() for i in range(6)]
    print("measured harmonics 1-3 (mm):", heights)
    for arg in sys.argv[2:]:
        name, path = arg.split("=")
        s, y = window(path, 100.0)
        a, p = harmonics(s, y[:, 0])
        # Fold the periodic model signal onto the measured clock.
        lag = (p - phase) * T / (2 * np.pi)
        base = s[0] + ((t + lag - s[0]) % T) + 4 * T
        gap = [np.interp(base, s, y[:, i]) - m[:, i] for i in range(6)]
        e = [np.sqrt(np.mean(gap[i] ** 2) / np.mean(m[:, i] ** 2)) for i in range(6)]
        print(f"{name:10s} height at gauge 1 {2 * a[0]:.5f}  error", " ".join(f"{v:.3f}" for v in e))
        heights = [(1e3 * harmonics(s, y[:, i])[0][:3]).round(1).tolist() for i in range(6)]
        print(" " * 10, "harmonics (mm):", heights)


if __name__ == "__main__":
    main()

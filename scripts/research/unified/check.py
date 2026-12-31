"""Hard cases of the enriched shallow-water prototype: python3 check.py [--fresh] [filter]

Builds the program, runs every case (two at a time) and prints one table. Limits below were
written before the first run of each case and are not adjusted. Rows marked "info" have no limit.
Exact values come from exact.py. "old" rows use the shoreline handling of the smooth-wave trial.
"""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

import exact as ex

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / ".work" / "robust"
EXE = ROOT / ".work" / "unified"
G, H = ex.G, ex.H
ROWS = []
KEY = "t volume energy crest x_crest front shore_bed speed_wet speed_all share broken".split()


def tag(case, level, env):
    parts = [case, level] + [f"{k}{v}" for k, v in sorted(env.items())]
    return "_".join(parts).replace(":", "-").replace(".", "p")


def launch(job):
    case, level, env = job
    base = WORK / tag(*job)
    log = base.with_suffix(".log")
    if log.exists() and "--fresh" not in sys.argv:
        return
    e = dict(os.environ, **{k: str(v) for k, v in env.items()})
    try:
        r = subprocess.run([EXE, case, level, base], env=e, capture_output=True, text=True, timeout=280)
        text = r.stdout + ("\nCRASH " + r.stderr[-300:] if r.returncode else "")
    except subprocess.TimeoutExpired:
        text = "TIMEOUT"
    log.write_text(text)
    print("  " + text.strip()[:230], flush=True)


class Run:
    def __init__(self, case, level, **env):
        self.job = (case, level, env)
        base = WORK / tag(*self.job)
        self.log = base.with_suffix(".log").read_text()
        self.ok = "volume_drift" in self.log
        self.name = f"{case} {level} " + " ".join(f"{k}={v}" for k, v in sorted(env.items()))
        if not self.ok:
            return
        self.s = dict(zip(KEY, np.loadtxt(f"{base}.csv", delimiter=",", skiprows=1).T))
        m = np.loadtxt(f"{base}.map").T
        self.x, self.y, self.h, self.b, self.u = m[:5]
        self.dx = float(self.log.split("dx=")[1].split()[0])

    def num(self, key):
        return float(self.log.split(key + "=")[1].split()[0])

    def energy_rise(self, rest):
        """Sum of all increases over the energy available above rest."""
        e = self.s["energy"]
        return np.maximum(np.diff(e), 0).sum() / (e[0] - rest)


def row(run, what, value, low=None, high=None):
    if value is None or not np.isfinite(value):
        state = "FAIL"
    elif low is None and high is None:
        state = "info"
    else:
        state = "pass" if (low is None or value >= low) and (high is None or value <= high) else "FAIL"
    limit = "" if state == "info" else f"{'' if low is None else f'{low:.4g} <='} . " + (
        "" if high is None else f"<= {high:.4g}")
    ROWS.append((run.name, what, limit, value, state))


def alive(run, info=False):
    """Completion, volume, clipping. Returns False when there is nothing more to measure."""
    if not run.ok:
        ROWS.append((run.name, "completes: " + run.log.strip()[-70:], "", float("nan"), "FAIL"))
        return False
    if not info:
        row(run, "volume drift", abs(run.num("volume_drift")), high=1e-10)
        row(run, "clipped volume", run.num("clipped"), high=1e-10)
        row(run, "lowest depth", run.h.min(), low=0.0)
    return True


def rest_energy(run):
    """Still water at level 0 on the same bed."""
    d = np.maximum(-run.b, 0)
    return (G * d * (d / 2 + run.b)).sum() * run.dx**2


JOBS, TESTS = [], []


def test(*jobs):
    def keep(f):
        TESTS.append((f, jobs))
        JOBS.extend(j for j in jobs if j not in JOBS)
        return f

    return keep


# ---------------------------------------------------------------- 1. dry fronts
@test(("ritter", "sw", {"DX": 2}), ("ritter", "sw", {"DX": 1}), ("ritter", "sw", {"DX": 1, "ROBUST": 0}))
def ritter_sw(*runs):
    err = []
    for r in runs:
        if alive(r):
            d = r.x - 1000
            h = ex.ritter(d, 40.0)
            err.append(np.abs(r.h - h).sum() * r.dx / (1000 * H))
            row(r, "depth error L1 / volume", err[-1], high=0.005)
            tip = d[h > 0.01].max()
            row(r, "front (1 cm) / exact", d[r.h > 0.01].max() / tip, 0.97, 1.03)
            row(r, "max speed / 2c", r.num("max_speed") / (2 * np.sqrt(G * H)), high=1.05)
    row(runs[1], "order of convergence", np.log2(err[0] / err[1]), low=0.7)


@test(*[("ritter", "full", {"DX": d, "BREAK": b}) for b in (0, 1) for d in (1, 0.5)],
      ("ritter", "adapt:0.002", {"DX": 1, "BREAK": 1}), ("ritter", "full", {"DX": 1, "ROBUST": 0}))
def ritter_full(*runs):
    tip = [r.x[r.h > 0.01].max() - 1000 if r.ok else np.nan for r in runs]
    row(runs[1], "front (1 cm) / coarse grid", tip[1] / tip[0], 0.97, 1.03)
    row(runs[3], "front (1 cm) / coarse grid", tip[3] / tip[2], 0.97, 1.03)
    for r in runs:
        if alive(r):
            row(r, "energy rise", r.energy_rise(0.0), high=0.01)
            row(r, "max speed / 2c", r.num("max_speed") / (2 * np.sqrt(G * H)), high=1.2)


@test(*[("bowl:500:100", v, {}) for v in ("sw", "full")])
def bowl(sw, full):
    for r, lim in ((sw, 0.01), (full, 0.02)):
        if alive(r):
            mid = r.x.mean()
            h, _ = ex.planar(r.x - mid, r.s["t"][-1], 500, 100, H)
            row(r, "depth error L1 / volume", np.abs(r.h - h).sum() / h.sum(), high=lim)
            shift = (r.x[r.h > 0.1].max() - r.x[h > 0.1].max()) / r.dx
            row(r, "shoreline (10 cm) offset, cells", abs(shift), high=3)
            row(r, "energy rise", r.energy_rise(rest_energy(r)), high=0.01)


@test(*[("bowl:60:15", v, e) for v, e in (("sw", {}), ("full", {}), ("adapt:0.002", {}),
                                         ("full", {"ROBUST": 0}))])
def steep(*runs):
    v = ex.planar(np.zeros(1), 0, 60, 15, H)[1]
    for r in runs:
        if alive(r):
            row(r, "energy rise", r.energy_rise(rest_energy(r)), high=0.01)
            row(r, "max speed / exact SW", r.num("max_speed") / v, high=2)


@test(*[("dish:100:20", v, {}) for v in ("sw", "full", "adapt:0.002")])
def dish(*runs):
    for r, lim in zip(runs, (0.03, 0.05, 0.05)):
        if alive(r):
            mid = r.x.mean()
            h = np.maximum(5 * (1 - ((r.x - mid - 20) ** 2 + (r.y - mid) ** 2) / 1e4), 0)
            row(r, "depth error L1 / volume", np.abs(r.h - h).sum() / h.sum(), high=lim)
            row(r, "energy rise", r.energy_rise(rest_energy(r)), high=0.01)
            row(r, "max speed / exact SW", r.num("max_speed") / (20 * np.sqrt(2 * G * 5) / 100), high=2)


SMALL = "beach:0.0185:19.85"


@test(*[(SMALL, v, e) for v, e in (("sw", {"DX": 0.5}), ("full", {"DX": 0.5}), ("full", {"DX": 1}),
                                  ("adapt:0.002", {"DX": 0.5}), ("adapt:0.0005", {"DX": 0.5}),
                                  ("full", {"DX": 0.5, "ROBUST": 0}))])
def runup(*runs):
    r0 = ex.beach_runup(0.0185, 19.85)
    top = [r.s["shore_bed"].max() if r.ok else np.nan for r in runs]
    for r, v, lim in zip(runs, top, (0.05, 0.10, 0.10, 0.10, 0.10, 0.10)):
        if alive(r):
            row(r, "run-up / exact SW", v / r0, 1 - lim, 1 + lim)
            row(r, "energy rise", r.energy_rise(rest_energy(r)), high=0.01)
            row(r, "max speed / sqrt(2gR)", r.num("max_speed") / np.sqrt(2 * G * r0), high=1.5)
    row(runs[2], "run-up / same at DX=0.5", top[2] / top[1], 0.94, 1.06)
    row(runs[3], "run-up / full", top[3] / top[1], 0.97, 1.03)
    row(runs[4], "run-up / full", top[4] / top[1], 0.97, 1.03)


# ------------------------------------------------------------------ 2. breaking
@test(*[("soliton:0.2", v, {"BREAK": 1}) for v in ("full", "adapt:0.002", "sw")])
def soliton(*runs):
    c = np.sqrt(G * 12)
    for i, r in enumerate(runs):
        if alive(r):
            low = (lambda *a: a) if i < 2 else (lambda *a: (None, None))
            row(r, "crest / exact of enriched model", r.s["crest"][-1] / 2, *low(0.98, 1.02))
            v = (r.s["x_crest"][-1] - r.s["x_crest"][0]) / r.s["t"][-1] / c
            row(r, "speed / exact of enriched model", v, *low(0.995, 1.005))
            if i < 2:
                row(r, "cells flagged as breaking", r.s["broken"].max(), high=0)


def bore_numbers(r, fr):
    h2, s, loss = ex.bore(fr)
    k = r.s["t"] > r.s["t"][-1] / 2
    v = np.polyfit(r.s["t"][k], r.s["front"][k], 1)[0] / s
    d = -np.polyfit(r.s["t"][k], r.s["energy"][k], 1)[0] / r.dx / loss
    return v, d, (r.s["crest"][k].max()) / (h2 - H)


def bore_test(fr, dx):
    jobs = [(f"bore:{fr}", "sw", {"DX": dx})]
    jobs += [(f"bore:{fr}", "full", {"DX": d, "BREAK": b}) for b in (1, 0) for d in (dx, dx / 2)]
    jobs += [(f"bore:{fr}", "adapt:0.002", {"DX": dx / 2, "BREAK": 1})]

    @test(*jobs)
    def f(sw, on1, on2, off1, off2, ad):
        got, (h2, s, _) = {}, ex.bore(fr)
        for r in (sw, on1, on2, off1, off2, ad):
            if not alive(r):
                continue
            v, d, c = got[r] = bore_numbers(r, fr)
            free = r in (off1, off2)  # The equations without switch owe no hydraulic-jump loss.
            tight = r is sw
            row(r, "max speed / speed behind", r.num("max_speed") / (s * (1 - H / h2)),
                *((None, None) if free or fr < 1.3 else (None, 1.5)))
            lim = (None, None) if free else (0.99, 1.01) if tight else (0.97, 1.03)
            row(r, "front speed / jump", v, *lim)
            if fr > 1.3:
                lim = (None, None) if free else (0.95, 1.05) if tight else (0.9, 1.1)
                row(r, "energy loss / jump", d, *lim)
                row(r, "crest / jump height", c)
            else:
                row(r, "energy loss / jump", d, *((0.95, 1.05) if tight else (None, None)))
                if not tight:
                    row(r, "crest / jump height (undular)", c, low=1.2)
                    row(r, "cells flagged as breaking", r.s["broken"].max(), high=0)
        for a, b, w in ((on1, on2, "with"), (off1, off2, "without")):
            if a in got and b in got:
                row(b, f"crest / coarse grid, {w} switch", got[b][2] / got[a][2], 0.95, 1.05)
                row(b, f"loss / coarse grid, {w} switch", got[b][1] / got[a][1],
                    *((0.95, 1.05) if fr > 1.3 else (None, None)))


for FR in (1.2, 1.5, 2.0):
    bore_test(FR, 2)


@test(*[(f"bore:{fr}", "full", {"DX": 1, "BREAK": 1}) for fr in (1.25, 1.4)])
def transition(low, high):
    """Laboratory bores are undular below a Froude number of about 1.3 and break above it."""
    if alive(low) and alive(high):
        row(low, "cells flagged as breaking", low.s["broken"].max(), high=0)
        row(high, "share flagged as breaking", high.s["broken"].max(), low=1e-9)
        for r, fr in ((low, 1.25), (high, 1.4)):
            row(r, "energy loss / jump", bore_numbers(r, fr)[1])


BIG = "beach:0.28:19.85"


@test(*[(BIG, "sw", {"DX": 1})], *[(BIG, "full", {"DX": d, "BREAK": b}) for b in (1, 0) for d in (1, 0.5)],
      (BIG, "adapt:0.002", {"DX": 1, "BREAK": 1}), (BIG, "full", {"DX": 0.5, "BREAK": 1, "MANNING": 0.019}))
def shoal(sw, on1, on2, off1, off2, ad, rough):
    lab = ex.breaking_runup(0.28)
    got = {}
    for r in (sw, on1, on2, off1, off2, ad, rough):
        if alive(r):
            got[r] = r.s["crest"].max(), r.s["shore_bed"].max(), r.s["energy"][-1] - rest_energy(r)
            row(r, "highest crest / H", got[r][0] / H)
            free = r in (sw, off1, off2)
            row(r, "run-up / laboratory fit", got[r][1] / lab, *((None, None) if free else (0.8, 1.2)))
            row(r, "energy left at the end", got[r][2] / (r.s["energy"][0] - rest_energy(r)))
            row(r, "energy rise", r.energy_rise(rest_energy(r)), high=0.01)
    for a, b, w in ((on1, on2, "with"), (off1, off2, "without")):
        if a in got and b in got:
            row(b, f"crest / coarse grid, {w} switch", got[b][0] / got[a][0], 0.95, 1.05)
            row(b, f"run-up / coarse grid, {w} switch", got[b][1] / got[a][1], 0.95, 1.05)
    if ad in got and on1 in got:
        row(ad, "run-up / full", got[ad][1] / got[on1][1], 0.95, 1.05)


# ------------------------------------------------------------------ 3. friction
def channel_test(slope, h, n):
    @test(*[(f"channel:{slope}:{h}:{k}", v, {"MANNING": n}) for k in (1, 8) for v in ("sw", "full")])
    def f(*runs):
        for r, k, enriched in zip(runs, (1, 1, 8, 8), (0, 1, 0, 1)):
            if alive(r):
                j = np.abs(r.x / (2 * r.x.mean()) - 0.5) < 0.03
                u = ex.channel(slope, h, n, k, enriched)
                row(r, f"speed / exact, {k} time scales", r.u[j].mean() / u, 0.998, 1.002)
                row(r, "depth / normal depth", r.h[j].mean() / h, 0.999, 1.001)


channel_test(0.001, 2, 0.03)
channel_test(0.1, 2, 0.1)


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    src = Path(__file__).with_name("main.rs")
    subprocess.run(["rustc", "--edition", "2024", "-O", "-C", "target-cpu=native", src, "-o", EXE],
                   env=env, check=True)
    want = [a for a in sys.argv[1:] if not a.startswith("--")]
    picked = [(f, j) for f, j in TESTS if not want or any(w in x[0] for w in want for x in j)]
    jobs = []
    for _, js in picked:
        jobs += [j for j in js if j not in jobs]
    with ThreadPoolExecutor(int(os.environ.get("JOBS", "2"))) as pool:
        list(pool.map(launch, jobs))
    for f, js in picked:
        f(*[Run(c, v, **e) for c, v, e in js])
    print(f"\n{'run':52s} {'check':42s} {'limit':>20s} {'value':>11s}")
    for name, what, limit, value, state in ROWS:
        print(f"{name:52s} {what:42.70s} {limit:>20s} {value:11.4g} {state}")
    count = {s: sum(r[4] == s for r in ROWS) for s in ("pass", "FAIL", "info")}
    print("\n" + ", ".join(f"{v} {k}" for k, v in count.items()))


main()

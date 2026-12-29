"""Rational bounds on the analytic dry-front tail. Standard library only."""
import hashlib
import json
import math
from fractions import Fraction as F
from pathlib import Path
import tomllib

CASE = Path("validation/cases/l01-convergence-ruptures/case.toml")
G, H, X0, T = F("9.81"), F(".005"), 5, 6
EPS = F("1e-6")
LEFT = F("7.6")
GRIDS = [200, 400, 800, 1600, 3200]


def require(test, detail):
    if not test:
        raise ValueError(detail)


def decimal(x, upper=False):
    """Outward to 26 places for nonnegative quantities."""
    require(x >= 0, "negative result")
    units = math.ceil(x * 10**26) if upper else math.floor(x * 10**26)
    return f"{units // 10**26}.{units % 10**26:026d}"


def root_bounds(x):
    scale = 10**36
    n = math.isqrt(math.floor(x * scale**2))
    a, b = F(n, scale), F(n + 1, scale)
    require(a**2 <= x < b**2, "square root bracket")
    return a, b


C0, C1 = root_bounds(G * H)
A, B = X0 + 2*T*C0, X0 + 2*T*C1


def primitive(c, x):
    """Integrals of h and q from x to the front, clipped at the tip."""
    d = max(F(0), X0 + 2*T*c - x)
    require(d < 3*T*C0, "outside the fan and dry region")
    m = d**3 / (27*G*T**2)
    return m, m * (2*c - d/(2*T))


def cell(x, dx):
    low = primitive(C0, x)
    high = primitive(C1, x)
    low_end = primitive(C0, x+dx)
    high_end = primitive(C1, x+dx)
    return [((low[j]-high_end[j])/dx, (high[j]-low_end[j])/dx) for j in (0, 1)]


def read_case():
    raw = CASE.read_bytes()
    case = tomllib.loads(raw.decode(), parse_float=F)
    s = case["setup"]
    require(s["cells_along"] == GRIDS and s["domain_length_m"] == 10, "mesh")
    require(s["cell_size_m"] == [F(10, n) for n in GRIDS], "cell sizes")
    require(s["gravity_m_s2"] == G and s["dry_depth_threshold_m"] == EPS, "constants")
    require(s["ritter_depth_left_m"] == H and s["ritter_depth_right_m"] == 0, "initial depth")
    require(s["ritter_dam_position_m"] == X0 and s["ritter_final_time_s"] == T, "dam and time")
    require(s["friction"] == "none" and s["bed_formula_m"] == "0", "hydraulics")
    files = {f["path"]: f["sha256"] for f in case["reference"]["files"]}
    return hashlib.sha256(raw).hexdigest(), files


def csv_rows(n, files):
    name = "ritter.csv" if n == 400 else f"ritter_{n}.csv"
    path = Path("validation/references/analytic/data") / name
    raw = path.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == files[path.as_posix()], "reference hash")
    rows = [tuple(map(F, line.split(","))) for line in raw.decode().splitlines() if not line.startswith("#")]
    require(len(rows) == n, "row count")
    return rows


def matches_tail(rows, first, last):
    indices = [i for i, (_, h, _) in enumerate(rows) if 0 < h <= EPS]
    return indices == list(range(first, last+1)) and all(rows[i][2] > 0 for i in indices)


def check(n, files):
    dx = F(10, n)
    require((LEFT/dx).denominator == 1 and A//dx == B//dx, "ambiguous cell")
    first, last = int(LEFT/dx), A//dx
    require(last < n and cell(LEFT-dx, dx)[0][0] > EPS, "upstream neighbor")
    rows = csv_rows(n, files)
    altered = rows.copy()
    altered[last] = (*rows[last][:2], 0)
    require(not matches_tail(altered, first, last), "lost tip discharge accepted")
    require(matches_tail(rows, first, last), "CSV tail mismatch")

    gap_h = gap_q = mixed = F(0)
    for i in range(first, last+1):
        x, h, q = rows[i]
        require(i*dx < x < (i+1)*dx, "misplaced row")
        (hl, hu), (ql, qu) = cell(i*dx, dx)
        require(0 < hl <= hu < EPS and 0 < ql <= qu, "tail bounds")
        gap_h = max(gap_h, abs(hl-h), abs(hu-h))
        gap_q = max(gap_q, abs(ql-q), abs(qu-q))
        # Also cover text CSV values, their binary64 conversions and either threshold representation.
        limit = min(EPS, F(float(EPS)))
        dh = limit - max(hu, h, F(float(h)))
        dq = min(ql, q, F(float(q)))
        require(dh > 0 and dq > 0, "ambiguous cutoff or discharge")
        mixed += dx * min(dh, dq / (2*C1))

    if n == 200:
        require((last + F(1, 2))*dx > B, "center-sample counterexample lost")
    return {
        "N": n,
        "positive_inactive_cells": last-first+1,
        "csv_max_abs_depth_gap_upper_m": decimal(gap_h, True),
        "csv_max_abs_discharge_gap_upper_m2_s": decimal(gap_q, True),
        "joint_error_lower_m2": decimal(mixed),
    }


if __name__ == "__main__":
    digest, files = read_case()
    grids = [check(n, files) for n in GRIDS]
    m0, q0 = primitive(C0, LEFT)
    m1, q1 = primitive(C1, LEFT)
    print(json.dumps({
        "case_sha256": digest,
        "front_m": [decimal(A), decimal(B, True)],
        "left_m": str(float(LEFT)),
        "mass_per_width_m2": [decimal(m0), decimal(m1, True)],
        "integrated_discharge_m3_s": [decimal(q0), decimal(q1, True)],
        "grids": grids,
        "rejected": ["zero discharge in tip cell on each grid", "center sampling at N=200"],
    }, indent=2))

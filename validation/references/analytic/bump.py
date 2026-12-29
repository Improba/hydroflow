"""Écoulements stationnaires sur une bosse, sans frottement.

Source : Delestre et al., SWASHES, arXiv:1110.0288v7, section 3.1, p. 6-10.

Lu à la source :
  - fond (p. 8) : z = 0,2 - 0,05 (x - 10)^2 pour 8 < x < 12, z = 0 ailleurs ;
    L = 25 m, g = 9,81 (section 2.1) ;
  - relation de Bernoulli (8) : q0^2 / (2 g h^2) + h + z = Cst ;
  - fluvial (3.1.3) : q0 = 4,42 m2/s, hL = h(L) = 2 m, équation cubique
    h^3 + (z - q0^2/(2 g hL^2) - hL) h^2 + q0^2/(2g) = 0 ;
  - transcritique sans choc (3.1.4) : q0 = 1,53 m2/s, même cubique avec
    q0^2/(2 g hc^2) + hc + zM en constante, zM = max z = 0,2, hc hauteur
    critique (6) : hc = (q0^2/g)^(1/3) ; fluvial à l'amont, torrentiel après
    le sommet ;
  - transcritique avec choc (3.1.5, système (10)) : q0 = 0,18 m2/s,
    hL = 0,33 m ; branche transcritique pour x < xs, branche fluviale de
    constante hL pour x > xs ; xs donné par la relation de Rankine-Hugoniot
    q0^2 (1/h1 - 1/h2) + g/2 (h1^2 - h2^2) = 0.

Dérivé par moi (forme bien conditionnée de la cubique) : avec
E(h) = q0^2/(2 g h^2) + h et q0^2 = g hc^3, on a l'identité exacte
E(h) - E(hc) = (h - hc)^2 (2h + hc) / (2 h^2). Bernoulli s'écrit donc
h - hc = S h sqrt(2 / (2h + hc)), S = +sqrt(D) (branche fluviale) ou
-sqrt(D) (branche torrentielle), D = Cst - z - 3 hc / 2 >= 0. Pour le cas
transcritique D = zM - z, soit S = (10 - x) sqrt(0,05) sur la bosse : la
solution traverse le point critique x = 10 sans perte de précision (elle y
est analytique). Chaque branche est résolue par bisection sur un intervalle
où la fonction est monotone, jusqu'à la précision machine.
Discontinuités des dérivées de h en x = 8 et x = 12 (z' y saute).
"""
import argparse
import json
import sys
from functools import lru_cache

import numpy as np
from scipy.optimize import brentq

VERSION = "1.0.0"
SOURCE = "delestre2013swashes, section 3.1 (p. 6-10), équations (6), (8), (10)"
COMMON = {"g": 9.81, "L": 25.0, "bump_left": 8.0, "bump_right": 12.0, "zM": 0.2}
CASES = {
    "subcritical": {"q0": 4.42, "hL": 2.0, "section": "3.1.3"},
    "transcritical": {"q0": 1.53, "hL": 0.66, "section": "3.1.4"},
    "shock": {"q0": 0.18, "hL": 0.33, "section": "3.1.5"},
}
DEFAULT_CASE = "subcritical"
PARAMS = {**COMMON, **CASES[DEFAULT_CASE]}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)


def params(case=DEFAULT_CASE):
    """Paramètres complets du cas demandé."""
    return {**COMMON, **CASES[case]}


def bed(x, case=DEFAULT_CASE):
    """Cote du fond (identique pour les trois régimes)."""
    x = np.asarray(x, dtype=float)
    on = (x > 8.0) & (x < 12.0)
    return np.where(on, 0.2 - 0.05 * (x - 10.0) ** 2, 0.0)


def _critical(p):
    return (p["q0"] ** 2 / p["g"]) ** (1.0 / 3.0)


def _solve_branch(p, s):
    """Racine de h - hc - S h sqrt(2/(2h + hc)) = 0, branche fixée par le signe de S."""
    q, g, hc = p["q0"], p["g"], _critical(p)
    s = np.asarray(s, dtype=float)
    d = s * s
    lo = np.where(s > 0, hc, q / np.sqrt(2.0 * g * (1.5 * hc + d)))
    hi = np.where(s > 0, 1.5 * hc + d, hc)

    def G(h):
        return h - hc - s * h * np.sqrt(2.0 / (2.0 * h + hc))

    for _ in range(110):
        mid = 0.5 * (lo + hi)
        up = G(mid) > 0
        hi, lo = np.where(up, mid, hi), np.where(up, lo, mid)
    h = 0.5 * (lo + hi)
    return np.where(s == 0, hc, h)


def _s_transcritical(x):
    x = np.asarray(x, dtype=float)
    on = (x > 8.0) & (x < 12.0)
    return np.where(on, (10.0 - x) * np.sqrt(0.05), np.where(x <= 8.0, 1.0, -1.0) * np.sqrt(0.2))


def _s_subcritical(x, p):
    hc, g, hL, q = _critical(p), p["g"], p["hL"], p["q0"]
    cst = hL + q**2 / (2.0 * g * hL**2)
    return np.sqrt(np.maximum(cst - 1.5 * hc - bed(x), 0.0))


def _subcritical_start(p):
    """Plus petite abscisse aval de 10 où la branche fluviale de constante hL existe."""
    hc, g, hL, q = _critical(p), p["g"], p["hL"], p["q0"]
    zmax = hL + q**2 / (2.0 * g * hL**2) - 1.5 * hc
    if zmax >= 0.2:
        return 10.0
    if zmax <= 0.0:
        raise ValueError("pas de branche fluviale aval")
    return 10.0 + np.sqrt((0.2 - zmax) / 0.05)


def _momentum(h, p):
    return p["q0"] ** 2 / h + 0.5 * p["g"] * h**2


@lru_cache(maxsize=None)
def shock_position(case="shock"):
    """Position du ressaut par la relation de Rankine-Hugoniot du système (10)."""
    p = params(case)

    def f(x):
        h1 = _solve_branch(p, _s_transcritical(x))
        h2 = _solve_branch(p, _s_subcritical(x, p))
        return float(_momentum(h1, p) - _momentum(h2, p))

    lo, hi = _subcritical_start(p), 12.0
    if not f(lo) * f(hi) < 0.0:
        raise ValueError("ressaut hors de la pente aval de la bosse")
    return brentq(f, lo, hi, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=500)


def shock_states(case="shock"):
    """Hauteurs h1 (amont) et h2 (aval) au ressaut."""
    p, xs = params(case), shock_position(case)
    return (float(_solve_branch(p, _s_transcritical(xs))),
            float(_solve_branch(p, _s_subcritical(xs, p))))


def height(x, case=DEFAULT_CASE):
    """Hauteur d'eau stationnaire."""
    p = params(case)
    x = np.asarray(x, dtype=float)
    if case == "subcritical":
        if _subcritical_start(p) > 10.0:
            raise ValueError("pas de solution fluviale continue")
        return _solve_branch(p, _s_subcritical(x, p))
    if case == "transcritical":
        return _solve_branch(p, _s_transcritical(x))
    xs = shock_position(case)
    up = _solve_branch(p, _s_transcritical(np.minimum(x, xs)))
    down = _solve_branch(p, _s_subcritical(np.maximum(x, xs), p))
    return np.where(x < xs, up, down)


def exact(x, t=0.0, case=DEFAULT_CASE):
    """Solution ponctuelle (h, u), indépendante du temps."""
    h = height(x, case)
    return h, params(case)["q0"] / h


def DISCONTINUITIES(t=0.0, case=DEFAULT_CASE):
    """Abscisses des discontinuités de h ou de ses dérivées."""
    out = [8.0, 12.0]
    if case == "shock":
        out = sorted(out + [shock_position(case)])
    return out


def _split(edges, breaks):
    a, b = np.asarray(edges[:-1], float), np.asarray(edges[1:], float)
    owner = np.arange(a.size)
    for x in breaks:
        m = (a < x) & (x < b)
        a, b, owner = (np.concatenate([a, np.full(m.sum(), x)]),
                       np.concatenate([np.where(m, x, b), b[m]]),
                       np.concatenate([owner, owner[m]]))
    return a, b, owner


def _adaptive_gl(func, a, b, owner, n_owner, scale, tol=1e-14, max_pass=60):
    """Gauss-Legendre 10 et 20 points par morceau, bisection des morceaux
    où les deux ordres diffèrent de plus de tol ; cumul par maille."""
    scale = np.asarray(scale, float)[:, None]
    total = np.zeros((scale.shape[0], n_owner))
    for _ in range(max_pass):
        if a.size == 0:
            return total
        half, mid = 0.5 * (b - a), 0.5 * (a + b)
        res = []
        for nodes, weights in (_GL_LO, _GL_HI):
            vals = func(mid[:, None] + half[:, None] * nodes, owner)
            res.append((vals * weights).sum(axis=-1) * half)
        err = np.abs(res[1] - res[0])
        ok = np.all(err <= tol * (np.abs(res[1]) + scale * (b - a)), axis=0)
        for k in range(total.shape[0]):
            np.add.at(total[k], owner[ok], res[1][k, ok])
        a, b, owner, m = a[~ok], b[~ok], owner[~ok], mid[~ok]
        a, b, owner = np.concatenate([a, m]), np.concatenate([m, b]), np.concatenate([owner, owner])
    raise RuntimeError("quadrature non convergée")


def cell_average(edges, t=0.0, case=DEFAULT_CASE):
    """Moyennes par maille de h et q ; q est uniforme et vaut q0 exactement."""
    edges = np.asarray(edges, dtype=float)
    a, b, owner = _split(edges, DISCONTINUITIES(t, case))
    tot = _adaptive_gl(lambda x, _o: height(x, case)[None], a, b, owner,
                       edges.size - 1, [params(case)["hL"]])
    h = tot[0] / np.diff(edges)
    return h, np.full_like(h, params(case)["q0"])


def write_csv(path, cells, t, case):
    p = params(case)
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, q = cell_average(edges, t, case)
    xc = 0.5 * (edges[:-1] + edges[1:])
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}, cas {p['section']}\n")
        f.write(f"# module: analytic.bump version {VERSION}\n# case: {case}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write(f"# derived: hc = {_critical(p):.17g}")
        if case == "shock":
            f.write(f", x_shock = {shock_position(case):.17g}")
        f.write(f"\n# time: {float(t):.17g} (stationnaire)\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Écoulements sur une bosse (SWASHES 3.1)")
    ap.add_argument("--case", choices=sorted(CASES), default=DEFAULT_CASE)
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=0.0)
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, args.time, args.case)
    return 0


if __name__ == "__main__":
    sys.exit(main())

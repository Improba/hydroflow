"""Onde simple lisse des équations homogènes sur fond plat, pour l'ordre du schéma.

Source : pas de section dédiée dans SWASHES. Construction classique par la
méthode des caractéristiques, dérivée par moi à partir du système homogène
(3)-(4) de Delestre et al., SWASHES, arXiv:1110.0288v7, section 2.2, et de
ses valeurs propres u -/+ sqrt(g h) (p. 5).

Dérivation : avec c = sqrt(g h), les invariants de Riemann u - 2c et u + 2c
sont transportés à des vitesses u - c et u + c. Si u - 2c vaut la même
constante partout à t = 0, il le reste (onde simple de la seconde famille) ;
u + 2c étant constant le long des caractéristiques x = x0 + (u + c) t, u et
c y sont constants et ces caractéristiques sont des droites. On choisit
u - 2c = -2 c0 (repos à l'infini, c0 = sqrt(g h0)), d'où :
  h(x, 0) = h0 (1 + a exp(-(x - xc)^2 / w^2)),  u(x, 0) = 2 (c(x, 0) - c0),
  lambda(x0) = u + c = 3 c(x0, 0) - 2 c0,
  h(x, t) = h(x0, 0), u(x, t) = u(x0, 0) où x0 résout x0 + lambda(x0) t = x.
La carte x0 -> x0 + lambda(x0) t est strictement croissante tant que
1 + lambda'(x0) t > 0 : la solution est lisse jusqu'au temps de déferlement
t_b = -1 / min lambda'(x0), avec lambda'(x0) = 3 g h'(x0, 0) / (2 c(x0, 0)).
Le module refuse t >= t_b. L'équation implicite est résolue par bisection
encadrée (x0 dans [x - lambda_max t, x - lambda_min t]) puis deux pas de
Newton.

Paramètres : h0 = 1 m, a = 0,2 (consigne du lot), xc = 7 m, w = 1 m,
L = 20 m (choisis par moi : la gaussienne vaut moins de 1e-21 h0 aux bords
du domaine jusqu'à t_b, les bords sont donc au repos à la précision machine).
"""
import argparse
import json
import sys
from functools import lru_cache

import numpy as np
from scipy.optimize import minimize_scalar

VERSION = "1.0.0"
SOURCE = ("delestre2013swashes, section 2.2, système (3)-(4) et valeurs propres ; "
          "onde simple dérivée par la méthode des caractéristiques")
PARAMS = {"g": 9.81, "h0": 1.0, "a": 0.2, "xc": 7.0, "w": 1.0, "L": 20.0}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)


def _h_init(x0):
    p = PARAMS
    return p["h0"] * (1.0 + p["a"] * np.exp(-((x0 - p["xc"]) / p["w"]) ** 2))


def _c0():
    return np.sqrt(PARAMS["g"] * PARAMS["h0"])


def _speed(x0):
    return 3.0 * np.sqrt(PARAMS["g"] * _h_init(x0)) - 2.0 * _c0()


def _dspeed(x0):
    p = PARAMS
    s = (x0 - p["xc"]) / p["w"]
    dh = -2.0 * p["h0"] * p["a"] * s / p["w"] * np.exp(-s * s)
    return 1.5 * p["g"] * dh / np.sqrt(p["g"] * _h_init(x0))


@lru_cache(maxsize=None)
def _breaking(key):
    p = PARAMS
    grid = np.linspace(p["xc"] - 6 * p["w"], p["xc"] + 6 * p["w"], 4001)
    i = int(np.argmin(_dspeed(grid)))
    res = minimize_scalar(_dspeed, bounds=(grid[max(i - 1, 0)], grid[min(i + 1, grid.size - 1)]),
                          method="bounded", options={"xatol": 1e-14})
    dmin = min(res.fun, _dspeed(grid[i]))
    if dmin >= 0:
        return np.inf
    return -1.0 / dmin


def breaking_time():
    """Temps de déferlement t_b (première intersection des caractéristiques)."""
    return _breaking(json.dumps(PARAMS, sort_keys=True))


def bed(x):
    """Fond plat."""
    return np.zeros_like(np.asarray(x, dtype=float))


def foot(x, t):
    """Pied x0 de la caractéristique passant par (x, t)."""
    if t < 0 or t >= breaking_time():
        raise ValueError("t doit vérifier 0 <= t < t_b (onde déferlée au-delà)")
    x = np.asarray(x, dtype=float)
    p = PARAMS
    cvals = np.sqrt(p["g"] * p["h0"] * np.array([1.0, 1.0 + p["a"]]))
    lmin, lmax = 3.0 * cvals.min() - 2.0 * _c0(), 3.0 * cvals.max() - 2.0 * _c0()
    lo, hi = x - lmax * t, x - lmin * t
    for _ in range(110):
        mid = 0.5 * (lo + hi)
        up = mid + _speed(mid) * t - x > 0
        hi, lo = np.where(up, mid, hi), np.where(up, lo, mid)
    x0 = 0.5 * (lo + hi)
    for _ in range(2):
        x0 = x0 - (x0 + _speed(x0) * t - x) / (1.0 + _dspeed(x0) * t)
    return x0


def exact(x, t):
    """Solution ponctuelle (h, u) pour 0 <= t < t_b."""
    x0 = foot(x, t)
    h = _h_init(x0)
    return h, 2.0 * (np.sqrt(PARAMS["g"] * h) - _c0())


def DISCONTINUITIES(t=0.0):
    """Solution lisse avant t_b : aucune discontinuité."""
    return []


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


def cell_average(edges, t):
    """Moyennes par maille de h et q = h u (quadrature adaptative)."""
    edges = np.asarray(edges, dtype=float)

    def func(x, _owner):
        h, u = exact(x, t)
        return np.stack([h, h * u])

    p = PARAMS
    scale = [p["h0"], p["h0"] * _c0()]
    tot = _adaptive_gl(func, edges[:-1].copy(), edges[1:].copy(),
                       np.arange(edges.size - 1), edges.size - 1, scale)
    dx = np.diff(edges)
    return tot[0] / dx, tot[1] / dx


def write_csv(path, cells, t):
    p = PARAMS
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, q = cell_average(edges, t)
    xc = 0.5 * (edges[:-1] + edges[1:])
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}\n# module: analytic.simple_wave version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write(f"# derived: t_b = {breaking_time():.17g}, t / t_b = {t / breaking_time():.17g}\n")
        f.write(f"# time: {float(t):.17g}\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Onde simple lisse (caractéristiques)")
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=None,
                    help="instant ; par défaut 0,5 t_b")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    t = 0.5 * breaking_time() if args.time is None else args.time
    write_csv(args.out, args.cells, t)
    return 0


if __name__ == "__main__":
    sys.exit(main())

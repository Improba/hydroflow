"""Rupture de barrage sur fond mouillé, sans frottement (solution de Stoker).

Source : Delestre et al., SWASHES, arXiv:1110.0288v7, section 4.1.1, p. 22-23.
Les formules de cette section ne portent pas de numéro dans l'article.

Lu à la source :
  - état initial : h = hl pour x <= x0, h = hr pour x > x0, u = 0 ;
  - détente entre xA(t) = x0 - t sqrt(g hl) et xB(t) = x0 + t (2 sqrt(g hl) - 3 cm) :
    h = 4/(9g) (sqrt(g hl) - (x - x0)/(2t))^2, u = 2/3 ((x - x0)/t + sqrt(g hl)) ;
  - état intermédiaire entre xB et xC : h = cm^2/g, u = 2 (sqrt(g hl) - cm) ;
  - choc en xC(t) = x0 + t 2 cm^2 (sqrt(g hl) - cm) / (cm^2 - g hr) ;
  - cm racine de -8 g hr cm^2 (sqrt(g hl) - cm)^2 + (cm^2 - g hr)^2 (cm^2 + g hr) = 0 ;
  - paramètres : hl = 0,005 m, hr = 0,001 m, x0 = 5 m, L = 10 m, T = 6 s, g = 9,81.

Choisi par moi : l'article ne dit pas quelle racine prendre ; on prend
l'unique racine de ]sqrt(g hr), sqrt(g hl)[ (encadrement par changement de
signe). Aux points x = xC exactement, on renvoie l'état de droite.
La solution est polynomiale par morceaux (h de degré 2, q = h u de degré 3) :
la quadrature de Gauss-Legendre découpée aux discontinuités est exacte.
"""
import argparse
import json
import sys
from functools import lru_cache

import numpy as np
from scipy.optimize import brentq

VERSION = "1.0.0"
SOURCE = ("delestre2013swashes, section 4.1.1 (p. 22-23), formules sans numéro ; "
          "solution de Stoker citée [46, p. 333-341]")
PARAMS = {"g": 9.81, "hl": 0.005, "hr": 0.001, "x0": 5.0, "L": 10.0, "T": 6.0}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)


@lru_cache(maxsize=None)
def _cm_cached(g, hl, hr):
    sl, sr = np.sqrt(g * hl), np.sqrt(g * hr)

    def f(c):
        return -8.0 * g * hr * c**2 * (sl - c) ** 2 + (c**2 - g * hr) ** 2 * (c**2 + g * hr)

    return brentq(f, sr, sl, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=500)


def cm():
    """Célérité de l'état intermédiaire, cm = sqrt(g hm)."""
    p = PARAMS
    return _cm_cached(p["g"], p["hl"], p["hr"])


def fronts(t):
    """Abscisses xA(t), xB(t), xC(t) (pied et tête de la détente, choc)."""
    p = PARAMS
    g, x0 = p["g"], p["x0"]
    sl, c = np.sqrt(g * p["hl"]), cm()
    xa = x0 - t * sl
    xb = x0 + t * (2.0 * sl - 3.0 * c)
    xc = x0 + t * 2.0 * c**2 * (sl - c) / (c**2 - g * p["hr"])
    return xa, xb, xc


def bed(x):
    """Fond plat."""
    return np.zeros_like(np.asarray(x, dtype=float))


def exact(x, t):
    """Solution ponctuelle (h, u) à l'instant t >= 0."""
    p = PARAMS
    g, hl, hr, x0 = p["g"], p["hl"], p["hr"], p["x0"]
    x = np.asarray(x, dtype=float)
    if t <= 0.0:
        return np.where(x <= x0, hl, hr), np.zeros_like(x)
    sl, c = np.sqrt(g * hl), cm()
    xa, xb, xc = fronts(t)
    xi = (x - x0) / t
    conds = [x <= xa, x <= xb, x < xc]
    h = np.select(conds, [hl, 4.0 / (9.0 * g) * (sl - xi / 2.0) ** 2, c**2 / g], hr)
    u = np.select(conds, [0.0, 2.0 / 3.0 * (xi + sl), 2.0 * (sl - c)], 0.0)
    return h, u


def DISCONTINUITIES(t):
    """Discontinuités de la solution ou de ses dérivées à l'instant t."""
    if t <= 0.0:
        return [PARAMS["x0"]]
    return list(fronts(t))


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


def cell_average(edges, t):
    """Moyennes par maille de h et q = h u (quadrature découpée, exacte ici)."""
    edges = np.asarray(edges, dtype=float)
    a, b, owner = _split(edges, DISCONTINUITIES(t))

    def func(x, _owner):
        h, u = exact(x, t)
        return np.stack([h, h * u])

    p = PARAMS
    scale = [p["hl"], p["hl"] * np.sqrt(p["g"] * p["hl"])]
    tot = _adaptive_gl(func, a, b, owner, edges.size - 1, scale)
    dx = np.diff(edges)
    return tot[0] / dx, tot[1] / dx


def write_csv(path, cells, t):
    p = PARAMS
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, q = cell_average(edges, t)
    xc = 0.5 * (edges[:-1] + edges[1:])
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}\n# module: analytic.stoker version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write(f"# derived: cm = {cm():.17g}, fronts(t) = {[f'{v:.17g}' for v in fronts(t)]}\n")
        f.write(f"# time: {float(t):.17g}\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Référence de Stoker (SWASHES 4.1.1)")
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=PARAMS["T"])
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, args.time)
    return 0


if __name__ == "__main__":
    sys.exit(main())

"""Rupture de barrage sur fond sec, sans frottement (solution de Ritter).

Source : Delestre et al., SWASHES, arXiv:1110.0288v7, section 4.1.2, p. 23-24.
Les formules de cette section ne portent pas de numéro dans l'article.

Lu à la source :
  - état initial : h = hl pour x <= x0, h = 0 pour x > x0, u = 0 ;
  - xA(t) = x0 - t sqrt(g hl), xB(t) = x0 + 2 t sqrt(g hl) ;
  - h = hl, u = 0 pour x <= xA ;
    h = 4/(9g) (sqrt(g hl) - (x - x0)/(2t))^2, u = 2/3 ((x - x0)/t + sqrt(g hl))
    pour xA <= x <= xB ; h = 0, u = 0 pour x >= xB ;
  - paramètres : hl = 0,005 m, x0 = 5 m, L = 10 m, T = 6 s, g = 9,81.

Remarque : en xB, h s'annule et u vaut 2 sqrt(g hl) ; on renvoie u = 0 dès
que h = 0 (zone sèche), ce qui ne change pas le débit q = h u.
Solution polynomiale par morceaux : quadrature exacte une fois découpée.
"""
import argparse
import json
import sys

import numpy as np

VERSION = "1.0.0"
SOURCE = ("delestre2013swashes, section 4.1.2 (p. 23-24), formules sans numéro ; "
          "solution de Ritter citée [42]")
PARAMS = {"g": 9.81, "hl": 0.005, "x0": 5.0, "L": 10.0, "T": 6.0}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)


def fronts(t):
    """Abscisses xA(t) (pied de la détente) et xB(t) (front sec)."""
    p = PARAMS
    sl = np.sqrt(p["g"] * p["hl"])
    return p["x0"] - t * sl, p["x0"] + 2.0 * t * sl


def bed(x):
    """Fond plat."""
    return np.zeros_like(np.asarray(x, dtype=float))


def exact(x, t):
    """Solution ponctuelle (h, u) à l'instant t >= 0."""
    p = PARAMS
    g, hl, x0 = p["g"], p["hl"], p["x0"]
    x = np.asarray(x, dtype=float)
    if t <= 0.0:
        return np.where(x <= x0, hl, 0.0), np.zeros_like(x)
    sl = np.sqrt(g * hl)
    xa, xb = fronts(t)
    xi = (x - x0) / t
    conds = [x <= xa, x < xb]
    h = np.select(conds, [hl, 4.0 / (9.0 * g) * (sl - xi / 2.0) ** 2], 0.0)
    u = np.select(conds, [0.0, 2.0 / 3.0 * (xi + sl)], 0.0)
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
        f.write(f"# source: {SOURCE}\n# module: analytic.ritter version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write(f"# derived: fronts(t) = {[f'{v:.17g}' for v in fronts(t)]}\n")
        f.write(f"# time: {float(t):.17g}\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Référence de Ritter (SWASHES 4.1.2)")
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=PARAMS["T"])
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, args.time)
    return 0


if __name__ == "__main__":
    sys.exit(main())

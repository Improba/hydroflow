"""Solution radialement symétrique dans un paraboloïde de révolution (Thacker).

Source : Delestre et al., SWASHES, arXiv:1110.0288v7, section 4.2.2,
« Radially-symmetrical paraboloid », p. 27 ; fond : équation (17) ; figure 4.
Solution d'origine : Thacker (1981), J. Fluid Mech. 107, citée [48].

Lu à la source :
  - fond (17) : z = -h0 (1 - r^2/a^2), r^2 = (x - L/2)^2 + (y - L/2)^2 ;
  - h = h0 (sqrt(1 - A^2)/(1 - A cos wt) - 1
            - r^2/a^2 ((1 - A^2)/(1 - A cos wt)^2 - 1)) - z ;
  - u = 1/(1 - A cos wt) (1/2 w (x - L/2) A sin wt), v idem avec y ;
  - w = sqrt(8 g h0) / a, A = (a^2 - r0^2)/(a^2 + r0^2) ;
  - paramètres : a = 1 m, r0 = 0,8 m, h0 = 0,1 m, L = 4 m, T = 3 (2 pi / w).

Précisé par moi : h = 0, u = v = 0 là où la formule donne h <= 0.
Dérivé par moi : h = h0 (alpha - beta r^2/a^2), alpha = sqrt(1 - A^2)/(1 - A cos wt),
beta = (1 - A^2)/(1 - A cos wt)^2 ; le disque mouillé a pour rayon
R = a sqrt(alpha/beta) et le volume vaut pi h0 a^2 / 2 à tout instant.
Ambiguïté de l'article : r0 y est décrit comme la distance du centre au
rivage initial, mais avec A ainsi défini le rivage initial est en
R(0) = sqrt(a r0) (0,894 m et non 0,8 m). Le module suit la formule de A
telle qu'écrite.
Recoupement : résidu annulé par calcul formel hors du module (NOTES.md).

cell_average : même méthode que thacker_planar (intégrale exacte en y,
Gauss-Legendre adaptative en angle autour du disque mouillé) ; h u est de
degré 2 et h v de degré 3 en y, intégrés exactement par 3 points.
"""
import argparse
import json
import sys

import numpy as np

VERSION = "1.0.0"
SOURCE = "delestre2013swashes, section 4.2.2 « Radially-symmetrical paraboloid » (p. 27), équation (17)"
PARAMS = {"g": 9.81, "a": 1.0, "r0": 0.8, "h0": 0.1, "L": 4.0}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)
_GL3 = np.polynomial.legendre.leggauss(3)


def omega():
    """Pulsation w = sqrt(8 g h0) / a."""
    return np.sqrt(8.0 * PARAMS["g"] * PARAMS["h0"]) / PARAMS["a"]


def period():
    """Période 2 pi / w."""
    return 2.0 * np.pi / omega()


def bed(x, y):
    """Paraboloïde (17)."""
    p = PARAMS
    r2 = (np.asarray(x, float) - p["L"] / 2) ** 2 + (np.asarray(y, float) - p["L"] / 2) ** 2
    return -p["h0"] * (1.0 - r2 / p["a"] ** 2)


def amplitude():
    """A = (a^2 - r0^2) / (a^2 + r0^2)."""
    p = PARAMS
    return (p["a"] ** 2 - p["r0"] ** 2) / (p["a"] ** 2 + p["r0"] ** 2)


def exact(x, y, t):
    """Solution ponctuelle (h, u, v), recopiée de l'article puis tronquée à h >= 0."""
    p = PARAMS
    x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
    w, A, h0, a, L = omega(), amplitude(), p["h0"], p["a"], p["L"]
    r2 = (x - L / 2) ** 2 + (y - L / 2) ** 2
    den = 1.0 - A * np.cos(w * t)
    h = h0 * (np.sqrt(1.0 - A**2) / den - 1.0
              - r2 / a**2 * ((1.0 - A**2) / den**2 - 1.0)) - bed(x, y)
    wet = h > 0
    h = np.where(wet, h, 0.0)
    u = np.where(wet, 1.0 / den * (0.5 * w * (x - L / 2) * A * np.sin(w * t)), 0.0)
    v = np.where(wet, 1.0 / den * (0.5 * w * (y - L / 2) * A * np.sin(w * t)), 0.0)
    return h, u, v


def disk(t):
    """Centre et rayon du disque mouillé, et kappa tel que h = kappa (R^2 - rho^2)."""
    p = PARAMS
    A, den = amplitude(), 1.0 - amplitude() * np.cos(omega() * t)
    alpha, beta = np.sqrt(1.0 - A**2) / den, (1.0 - A**2) / den**2
    R = p["a"] * np.sqrt(alpha / beta)
    return p["L"] / 2, p["L"] / 2, R, p["h0"] * beta / p["a"] ** 2


def DISCONTINUITIES(t):
    """Rivage (discontinuité des dérivées) : [("circle", xc, yc, R)]."""
    cx, cy, R, _ = disk(t)
    return [("circle", cx, cy, R)]


def _fields(x, y, t):
    cx, cy, R, kap = disk(t)
    w, A = omega(), amplitude()
    k = 0.5 * w * A * np.sin(w * t) / (1.0 - A * np.cos(w * t))
    h = kap * (R**2 - (x - cx) ** 2 - (y - cy) ** 2)
    return np.stack([h, h * k * (x - cx), h * k * (y - cy)])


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


def _disk_integrals(x_edges, y_edges, cx, cy, R, fields, scale):
    """Intégrales sur maille inter disque de fields (polynomial de degré <= 5 en y)."""
    xe, ye = np.asarray(x_edges, float), np.asarray(y_edges, float)
    X0, Y0 = np.meshgrid(xe[:-1], ye[:-1])
    X1, Y1 = np.meshgrid(xe[1:], ye[1:])
    x0, x1, y0, y1 = (v.ravel() for v in (X0, X1, Y0, Y1))
    ncell = x0.size

    def theta(x):
        d = np.clip(x - cx, -R, R)
        return np.arctan2(np.sqrt((R - d) * (R + d)), d)

    ta, tb = theta(x1), theta(x0)
    act = (tb > ta) & (y1 > cy - R) & (y0 < cy + R)
    a, b, owner = ta[act], tb[act], np.nonzero(act)[0]
    for yb in (y0, y1):
        dist = np.abs(yb - cy)
        for k in (0, 1):
            beta = np.arcsin(np.clip(dist / R, 0.0, 1.0))
            beta = beta if k == 0 else np.pi - beta
            bo = beta[owner]
            m = (a < bo) & (bo < b) & (dist[owner] < R)
            a, b, owner = (np.concatenate([a, bo[m]]), np.concatenate([np.where(m, bo, b), b[m]]),
                           np.concatenate([owner, owner[m]]))

    def func(th, own):
        own = np.broadcast_to(own[:, None], th.shape)
        s = R * np.sin(th)
        x = cx + R * np.cos(th)
        lo = np.maximum(y0[own], cy - s)
        hi = np.minimum(y1[own], cy + s)
        half = np.maximum(hi - lo, 0.0) / 2
        mid = (hi + lo) / 2
        acc = 0.0
        for node, wgt in zip(*_GL3):
            acc = acc + wgt * fields(x, mid + half * node)
        return acc * half * s

    return _adaptive_gl(func, a, b, owner, ncell, scale), (x1 - x0) * (y1 - y0)


def cell_average(x_edges, y_edges, t):
    """Moyennes par maille de h, h u, h v ; ordre lexicographique (y lent, x rapide)."""
    cx, cy, R, _ = disk(t)
    p = PARAMS
    scale = [p["h0"], p["h0"] * p["a"] * omega(), p["h0"] * p["a"] * omega()]
    tot, area = _disk_integrals(x_edges, y_edges, cx, cy, R,
                                lambda x, y: _fields(x, y, t), scale)
    return tot[0] / area, tot[1] / area, tot[2] / area


def write_csv(path, cells, t):
    p = PARAMS
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, qx, qy = cell_average(edges, edges, t)
    c = 0.5 * (edges[:-1] + edges[1:])
    XC, YC = np.meshgrid(c, c)
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}\n# module: analytic.thacker_radial version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write(f"# derived: omega = {omega():.17g}, period = {period():.17g}, A = {amplitude():.17g}\n")
        f.write(f"# time: {float(t):.17g}\n# cells: {cells} x {cells}\n# x_center,y_center,h,qx,qy\n")
        for row in zip(XC.ravel(), YC.ravel(), h, qx, qy):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Thacker, solution radiale (SWASHES 4.2.2)")
    ap.add_argument("--cells", type=int, default=100, help="mailles par côté")
    ap.add_argument("--time", type=float, default=None, help="par défaut 3 périodes (article)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, 3.0 * period() if args.time is None else args.time)
    return 0


if __name__ == "__main__":
    sys.exit(main())

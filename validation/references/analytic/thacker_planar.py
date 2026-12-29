"""Surface plane oscillant dans un paraboloïde de révolution (Thacker), rivage mobile.

Source : Delestre et al., SWASHES, arXiv:1110.0288v7, section 4.2.2,
« Planar surface in a paraboloid », p. 27 ; fond : équation (17).
Solution d'origine : Thacker (1981), J. Fluid Mech. 107, citée [48].

Lu à la source :
  - fond (17) : z = -h0 (1 - r^2/a^2), r^2 = (x - L/2)^2 + (y - L/2)^2 ;
  - h = eta h0 / a^2 (2 (x - L/2) cos(wt) + 2 (y - L/2) sin(wt) - eta) - z ;
  - u = -eta w sin(wt), v = eta w cos(wt), w = sqrt(2 g h0) / a ;
  - paramètres : a = 1 m, h0 = 0,1 m, eta = 0,5, L = 4 m, T = 3 (2 pi / w)
    dans l'article (le lot demande une période : T_period = 2 pi / w).

Précisé par moi : l'article n'écrit pas la troncature ; la solution n'a de
sens que là où h > 0, et l'on prend h = 0, u = v = 0 ailleurs (zone sèche).
Dérivé par moi (forme utilisée par cell_average, l'autre forme étant celle
d'exact) : en développant, h = (h0/a^2) (a^2 - (X - eta cos wt)^2
- (Y - eta sin wt)^2), X = x - L/2, Y = y - L/2. La zone mouillée est le
disque de rayon a centré en (L/2 + eta cos wt, L/2 + eta sin wt) ; le
volume vaut pi h0 a^2 / 2 à tout instant.
Recoupement : le résidu des équations de Saint-Venant 2D a été annulé par
calcul formel hors de ce module (voir NOTES.md) ; ce module n'en contient
pas, ce contrôle revient au contradicteur.

cell_average : intégration exacte en y (Gauss-Legendre 3 points sur la
partie mouillée de chaque ligne, l'intégrande étant polynomial de degré 2),
puis Gauss-Legendre adaptative en angle theta, x = xd + a cos(theta), qui
régularise le bord du disque ; découpe aux angles où le rivage croise les
bords y de la maille.
"""
import argparse
import json
import sys

import numpy as np

VERSION = "1.0.0"
SOURCE = "delestre2013swashes, section 4.2.2 « Planar surface in a paraboloid » (p. 27), équation (17)"
PARAMS = {"g": 9.81, "a": 1.0, "h0": 0.1, "eta": 0.5, "L": 4.0}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)
_GL3 = np.polynomial.legendre.leggauss(3)


def omega():
    """Pulsation w = sqrt(2 g h0) / a."""
    return np.sqrt(2.0 * PARAMS["g"] * PARAMS["h0"]) / PARAMS["a"]


def period():
    """Période 2 pi / w."""
    return 2.0 * np.pi / omega()


def bed(x, y):
    """Paraboloïde (17)."""
    p = PARAMS
    r2 = (np.asarray(x, float) - p["L"] / 2) ** 2 + (np.asarray(y, float) - p["L"] / 2) ** 2
    return -p["h0"] * (1.0 - r2 / p["a"] ** 2)


def exact(x, y, t):
    """Solution ponctuelle (h, u, v), recopiée de l'article puis tronquée à h >= 0."""
    p = PARAMS
    x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
    w, eta, h0, a, L = omega(), p["eta"], p["h0"], p["a"], p["L"]
    h = eta * h0 / a**2 * (2 * (x - L / 2) * np.cos(w * t) + 2 * (y - L / 2) * np.sin(w * t)
                           - eta) - bed(x, y)
    wet = h > 0
    h = np.where(wet, h, 0.0)
    u = np.where(wet, -eta * w * np.sin(w * t), 0.0)
    v = np.where(wet, eta * w * np.cos(w * t), 0.0)
    return h, u, v


def disk(t):
    """Centre et rayon du disque mouillé, et kappa tel que h = kappa (R^2 - rho^2)."""
    p = PARAMS
    w = omega()
    cx = p["L"] / 2 + p["eta"] * np.cos(w * t)
    cy = p["L"] / 2 + p["eta"] * np.sin(w * t)
    return cx, cy, p["a"], p["h0"] / p["a"] ** 2


def DISCONTINUITIES(t):
    """Rivage (discontinuité des dérivées) : [("circle", xc, yc, R)]."""
    cx, cy, R, _ = disk(t)
    return [("circle", cx, cy, R)]


def _fields(x, y, t):
    cx, cy, R, kap = disk(t)
    p, w = PARAMS, omega()
    h = kap * (R**2 - (x - cx) ** 2 - (y - cy) ** 2)
    return np.stack([h, h * (-p["eta"] * w * np.sin(w * t)), h * (p["eta"] * w * np.cos(w * t))])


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
    scale = [p["h0"], p["h0"] * p["eta"] * omega(), p["h0"] * p["eta"] * omega()]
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
        f.write(f"# source: {SOURCE}\n# module: analytic.thacker_planar version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write(f"# derived: omega = {omega():.17g}, period = {period():.17g}\n")
        f.write(f"# time: {float(t):.17g}\n# cells: {cells} x {cells}\n# x_center,y_center,h,qx,qy\n")
        for row in zip(XC.ravel(), YC.ravel(), h, qx, qy):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Thacker, surface plane (SWASHES 4.2.2)")
    ap.add_argument("--cells", type=int, default=100, help="mailles par côté")
    ap.add_argument("--time", type=float, default=None, help="par défaut une période")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, period() if args.time is None else args.time)
    return 0


if __name__ == "__main__":
    sys.exit(main())

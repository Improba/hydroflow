"""Solutions stationnaires de type Mac Donald avec frottement de Manning.

Source : Delestre et al., SWASHES, arXiv:1110.0288v7, section 3.2, p. 10-14.

Lu à la source :
  - équation stationnaire (11) : dz/dx = (q^2/(g h^3) - 1) dh/dx - Sf, avec
    Manning (section 2.1) : Sf = n^2 q |q| / h^(10/3) ; g = 9,81 ;
  - subcritical_1000 (3.2.1, équation (12)) : L = 1000 m, q = 2 m2/s,
    n = 0,033, h = (4/g)^(1/3) (1 + 1/2 exp(-16 (x/1000 - 1/2)^2)) ;
  - supercritical_1000 (3.2.1, équation (13)) : q = 2,5 m2/s, n = 0,04,
    h = (4/g)^(1/3) (1 - 1/5 exp(-36 (x/1000 - 1/2)^2)) ;
  - jump_100 (3.2.2, « smooth transition and shock », sans numéro) :
    L = 100 m, q = 2, n = 0,0328, ressaut en x = 200/3 ;
    h = (4/g)^(1/3) (4/3 - x/100) - 9x/1000 (x/100 - 2/3) pour x <= 200/3,
    h = (4/g)^(1/3) (a1 X^4 + a1 X^3 - a2 X^2 + a3 X + a4), X = x/100 - 2/3,
    a1 = 0,674202, a2 = 21,7112, a3 = 14,492, a4 = 1,4305 (le coefficient
    a1 figure deux fois dans l'article, recopié tel quel) ;
  - supercritical_100 (3.2.2) : q = 2, n = 0,03,
    h = (4/g)^(1/3) (1 - 1/4 exp(-4 (x/100 - 1/2)^2)) ;
  - transcritical_100 (3.2.2) : q = 2, n = 0,0328,
    h = (4/g)^(1/3) (1 - (x - 50)/200 + (x - 50)^2/30000).

Dérivé par moi :
  - topographie : dz/dx = -dE/dx - Sf avec E = q^2/(2 g h^2) + h, donc sur
    tout morceau régulier [x, b] : z(x) = z(b) + E(b) - E(x) + intégrale de
    x à b de n^2 q^2 / h^(10/3). Seule l'intégrale du frottement demande
    une quadrature (Gauss-Legendre adaptative, erreur relative < 1e-13).
    L'article ne fixe pas la constante : on prend z(L) = 0. Au ressaut, z
    est continue et l'on recolle les deux morceaux en x = 200/3.
  - a4 arrondi : avec a4 = 1,4305 la relation de Rankine-Hugoniot n'est pas
    exactement satisfaite au ressaut (écart relatif de quantité de mouvement
    -4,8e-7). Le module recalcule a4 = 1,43050087... pour que
    q^2/h1 + g h1^2/2 = q^2/h2 + g h2^2/2 en x = 200/3 (h2 fluviale), ce qui
    fait du profil une solution faible exacte. La valeur publiée reste dans
    PARAMS (a4_published) ; use_published_a4=True dans params() la rétablit.
"""
import argparse
import json
import sys
from functools import lru_cache

import numpy as np
from scipy.optimize import brentq

VERSION = "1.0.0"
SOURCE = "delestre2013swashes, section 3.2 (p. 10-14), équations (11), (12), (13)"
G = 9.81
CASES = {
    "subcritical_1000": {"L": 1000.0, "q": 2.0, "n": 0.033, "section": "3.2.1, (12)"},
    "supercritical_1000": {"L": 1000.0, "q": 2.5, "n": 0.04, "section": "3.2.1, (13)"},
    "jump_100": {"L": 100.0, "q": 2.0, "n": 0.0328, "x_jump": 200.0 / 3.0,
                 "a1": 0.674202, "a2": 21.7112, "a3": 14.492, "a4_published": 1.4305,
                 "section": "3.2.2, smooth transition and shock"},
    "supercritical_100": {"L": 100.0, "q": 2.0, "n": 0.03, "section": "3.2.2, supercritical"},
    "transcritical_100": {"L": 100.0, "q": 2.0, "n": 0.0328,
                          "section": "3.2.2, subcritical-to-supercritical"},
}
DEFAULT_CASE = "subcritical_1000"
PARAMS = {"g": G, **CASES[DEFAULT_CASE]}

_GL_LO = np.polynomial.legendre.leggauss(10)
_GL_HI = np.polynomial.legendre.leggauss(20)


def _c():
    return (4.0 / G) ** (1.0 / 3.0)


@lru_cache(maxsize=None)
def _a4_rankine_hugoniot():
    p = CASES["jump_100"]
    q = p["q"]
    h1 = _c() * (4.0 / 3.0 - 2.0 / 3.0)
    m1 = q**2 / h1 + 0.5 * G * h1**2
    hc = (q**2 / G) ** (1.0 / 3.0)
    h2 = brentq(lambda h: q**2 / h + 0.5 * G * h**2 - m1, hc, 10.0,
                xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=500)
    return h2 / _c()


def params(case=DEFAULT_CASE, use_published_a4=False):
    """Paramètres complets du cas ; pour jump_100, a4 est recalculé (voir docstring)."""
    p = {"g": G, **CASES[case]}
    if case == "jump_100":
        p["a4"] = p["a4_published"] if use_published_a4 else _a4_rankine_hugoniot()
    return p


def height(x, case=DEFAULT_CASE, p=None):
    """Hauteur d'eau donnée par l'article (a4 recalculé pour jump_100)."""
    p = p or params(case)
    x = np.asarray(x, dtype=float)
    c = _c()
    if case == "subcritical_1000":
        return c * (1.0 + 0.5 * np.exp(-16.0 * (x / 1000.0 - 0.5) ** 2))
    if case == "supercritical_1000":
        return c * (1.0 - 0.2 * np.exp(-36.0 * (x / 1000.0 - 0.5) ** 2))
    if case == "supercritical_100":
        return c * (1.0 - 0.25 * np.exp(-4.0 * (x / 100.0 - 0.5) ** 2))
    if case == "transcritical_100":
        return c * (1.0 - (x - 50.0) / 200.0 + (x - 50.0) ** 2 / 30000.0)
    X = x / 100.0 - 2.0 / 3.0
    left = c * (4.0 / 3.0 - x / 100.0) - 9.0 * x / 1000.0 * X
    right = c * (p["a1"] * X**4 + p["a1"] * X**3 - p["a2"] * X**2 + p["a3"] * X + p["a4"])
    return np.where(x <= p["x_jump"], left, right)


def exact(x, t=0.0, case=DEFAULT_CASE):
    """Solution ponctuelle (h, u), indépendante du temps."""
    h = height(x, case)
    return h, params(case)["q"] / h


def DISCONTINUITIES(t=0.0, case=DEFAULT_CASE):
    """Abscisses des discontinuités (ressaut de jump_100 seulement)."""
    return [CASES[case]["x_jump"]] if case == "jump_100" else []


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


def _friction_from(x, b, case, p, side):
    """Intégrale de x à b (x <= b) de n^2 q^2 / h^(10/3), même morceau régulier."""
    x = np.asarray(x, dtype=float)
    nodes = np.unique(np.concatenate([x.ravel(), [b]]))
    a_, b_ = nodes[:-1], nodes[1:]

    def sf(s, _o):
        hs = height(np.minimum(s, p["x_jump"]) if side == "left" else s, case, p)
        return (p["n"] ** 2 * p["q"] ** 2 / hs ** (10.0 / 3.0))[None]

    if a_.size == 0:
        return np.zeros_like(x)
    seg = _adaptive_gl(sf, a_, b_, np.arange(a_.size), a_.size, [1e-3])[0]
    cum = np.concatenate([np.cumsum(seg[::-1])[::-1], [0.0]])
    return cum[np.searchsorted(nodes, x)]


def _energy(h, p):
    return p["q"] ** 2 / (2.0 * G * h**2) + h


def bed(x, case=DEFAULT_CASE):
    """Cote du fond tirée de (11), avec la convention z(L) = 0."""
    p = params(case)
    x = np.asarray(x, dtype=float)
    L = p["L"]
    if case != "jump_100":
        return _energy(height(L, case, p), p) - _energy(height(x, case, p), p) \
            + _friction_from(np.minimum(x, L), L, case, p, "right")
    xj = p["x_jump"]
    X = xj / 100.0 - 2.0 / 3.0
    h_right = _c() * (p["a1"] * X**4 + p["a1"] * X**3 - p["a2"] * X**2 + p["a3"] * X + p["a4"])
    h_left = height(xj, case, p)
    zr = (_energy(height(L, case, p), p) - _energy(height(np.maximum(x, xj), case, p), p)
          + _friction_from(np.clip(x, xj, L), L, case, p, "right"))
    zj = (_energy(height(L, case, p), p) - _energy(h_right, p)
          + _friction_from(np.array([xj]), L, case, p, "right")[0])
    zl = (zj + _energy(h_left, p) - _energy(height(np.minimum(x, xj), case, p), p)
          + _friction_from(np.minimum(x, xj), xj, case, p, "left"))
    return np.where(x <= xj, zl, zr)


def cell_average(edges, t=0.0, case=DEFAULT_CASE):
    """Moyennes par maille de h et q ; q est uniforme."""
    edges = np.asarray(edges, dtype=float)
    a, b, owner = _split(edges, DISCONTINUITIES(t, case))
    p = params(case)
    tot = _adaptive_gl(lambda x, _o: height(x, case, p)[None], a, b, owner,
                       edges.size - 1, [1.0])
    h = tot[0] / np.diff(edges)
    return h, np.full_like(h, p["q"])


def write_csv(path, cells, t, case):
    p = params(case)
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, q = cell_average(edges, t, case)
    xc = 0.5 * (edges[:-1] + edges[1:])
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}, cas {p['section']}\n")
        f.write(f"# module: analytic.macdonald version {VERSION}\n# case: {case}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)}\n")
        f.write("# bed: z(L) = 0, z(x) par bed(x, case) (non moyenné ici)\n")
        f.write(f"# time: {float(t):.17g} (stationnaire)\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Solutions de Mac Donald (SWASHES 3.2)")
    ap.add_argument("--case", choices=sorted(CASES), default=DEFAULT_CASE)
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=0.0)
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, args.time, args.case)
    return 0


if __name__ == "__main__":
    sys.exit(main())

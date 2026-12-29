"""Écoulement uniforme sur plan incliné avec frottement de Manning (hauteur normale).

Source : pas de section dédiée dans SWASHES. Dérivé par moi à partir de la
forme du frottement de Manning de Delestre et al., SWASHES, arXiv:1110.0288v7,
section 2.1 (Sf = n^2 Q|Q| / h^(10/3)) et du système stationnaire (11)
de la section 3.2 : à h et q constants, (11) se réduit à dz/dx = -Sf,
soit S = -dz/dx = n^2 q^2 / h^(10/3), d'où la hauteur normale d'un canal
infiniment large h = (n q / sqrt(S))^(3/5).

Paramètres : non fixés par l'article. Valeurs par défaut choisies par moi
(q = 1 m2/s, n = 0,03 s m^(-1/3), S = 1e-3, L = 100 m), à confirmer par la
fiche du cas. Fond z = S (L - x), nul à l'aval.
La solution est constante en espace : les moyennes de maille sont exactes.
"""
import argparse
import json
import sys

import numpy as np

VERSION = "1.0.0"
SOURCE = ("delestre2013swashes, section 2.1 (loi de Manning) et équation (11) "
          "de la section 3.2 ; hauteur normale dérivée")
PARAMS = {"g": 9.81, "q": 1.0, "n": 0.03, "S": 1e-3, "L": 100.0}


def normal_depth(q=None, n=None, S=None):
    """Hauteur normale h = (n q / sqrt(S))^(3/5)."""
    p = PARAMS
    q = p["q"] if q is None else q
    n = p["n"] if n is None else n
    S = p["S"] if S is None else S
    return (n * abs(q) / np.sqrt(S)) ** 0.6


def bed(x):
    """Plan incliné z = S (L - x)."""
    x = np.asarray(x, dtype=float)
    return PARAMS["S"] * (PARAMS["L"] - x)


def exact(x, t=0.0):
    """Solution ponctuelle (h, u), uniforme et stationnaire."""
    x = np.asarray(x, dtype=float)
    h = np.full_like(x, normal_depth())
    return h, PARAMS["q"] / h


def DISCONTINUITIES(t=0.0):
    """Solution lisse : aucune discontinuité."""
    return []


def cell_average(edges, t=0.0):
    """Moyennes par maille de h et q (exactes : solution constante)."""
    edges = np.asarray(edges, dtype=float)
    n = edges.size - 1
    return np.full(n, normal_depth()), np.full(n, float(PARAMS["q"]))


def write_csv(path, cells, t):
    p = PARAMS
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, q = cell_average(edges, t)
    xc = 0.5 * (edges[:-1] + edges[1:])
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}\n# module: analytic.uniform_flow version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)} (choisis, hors article)\n")
        f.write(f"# derived: normal_depth = {normal_depth():.17g}, bed z = S (L - x)\n")
        f.write(f"# time: {float(t):.17g} (stationnaire)\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Écoulement uniforme de Manning")
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=0.0)
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, args.time)
    return 0


if __name__ == "__main__":
    sys.exit(main())

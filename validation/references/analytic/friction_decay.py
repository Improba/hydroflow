"""Mise au repos d'une lame uniforme par le seul frottement de Manning.

Source : pas de section dédiée dans SWASHES. Dérivé par moi à partir du
système (2) et de la loi de Manning de Delestre et al., SWASHES,
arXiv:1110.0288v7, section 2.1 (Sf = n^2 Q|Q| / h^(10/3)).

Dérivation : fond plat, h et q uniformes en espace, sans pluie ni
viscosité. La masse donne dh/dt = -dq/dx = 0, donc h reste constant ; la
quantité de mouvement se réduit à dq/dt = -g h Sf = -g n^2 q |q| / h^(7/3).
Avec k = g n^2 / h^(7/3) et q0 > 0 : dq/dt = -k q^2, d'où
1/q = 1/q0 + k t, soit q(t) = q0 / (1 + k q0 t). Pour un signe quelconque :
q(t) = q0 / (1 + k |q0| t) (q garde son signe et décroît en module).
Contrôle : dq/dt = -k q0 |q0| / (1 + k |q0| t)^2 = -k q |q|.

Paramètres : non fixés par l'article. Valeurs par défaut choisies par moi
(h = 0,05 m, q0 = 0,05 m2/s, n = 0,03, L = 10 m, T = 10 s), à confirmer par
la fiche du cas. Le domaine doit être périodique (ou les bords fermés à
flux de masse nul et état uniforme), sans quoi la solution n'est pas exacte.
Moyennes de maille exactes : la solution est constante en espace.
"""
import argparse
import json
import sys

import numpy as np

VERSION = "1.0.0"
SOURCE = ("delestre2013swashes, système (2) et section 2.1 (loi de Manning) ; "
          "solution de l'équation différentielle dérivée")
PARAMS = {"g": 9.81, "h": 0.05, "q0": 0.05, "n": 0.03, "L": 10.0, "T": 10.0}


def decay_rate():
    """k = g n^2 / h^(7/3)."""
    p = PARAMS
    return p["g"] * p["n"] ** 2 / p["h"] ** (7.0 / 3.0)


def discharge(t):
    """Débit q(t) = q0 / (1 + k |q0| t), t >= 0."""
    if np.any(np.asarray(t) < 0):
        raise ValueError("t doit être positif ou nul")
    q0 = PARAMS["q0"]
    return q0 / (1.0 + decay_rate() * abs(q0) * np.asarray(t, dtype=float))


def bed(x):
    """Fond plat."""
    return np.zeros_like(np.asarray(x, dtype=float))


def exact(x, t):
    """Solution ponctuelle (h, u), uniforme en espace."""
    x = np.asarray(x, dtype=float)
    h = np.full_like(x, PARAMS["h"])
    return h, np.full_like(x, float(discharge(t))) / h


def DISCONTINUITIES(t=0.0):
    """Solution lisse : aucune discontinuité."""
    return []


def cell_average(edges, t):
    """Moyennes par maille de h et q (exactes)."""
    n = np.asarray(edges).size - 1
    return np.full(n, float(PARAMS["h"])), np.full(n, float(discharge(t)))


def write_csv(path, cells, t):
    p = PARAMS
    edges = np.linspace(0.0, p["L"], cells + 1)
    h, q = cell_average(edges, t)
    xc = 0.5 * (edges[:-1] + edges[1:])
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# source: {SOURCE}\n# module: analytic.friction_decay version {VERSION}\n")
        f.write(f"# params: {json.dumps(p, sort_keys=True)} (choisis, hors article)\n")
        f.write(f"# derived: k = {decay_rate():.17g}, q(t) = {float(discharge(t)):.17g}\n")
        f.write(f"# time: {float(t):.17g}\n# cells: {cells}\n# x_center,h,q\n")
        for row in zip(xc, h, q):
            f.write(",".join(f"{v:.16e}" for v in row) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Mise au repos par frottement de Manning")
    ap.add_argument("--cells", type=int, default=400)
    ap.add_argument("--time", type=float, default=PARAMS["T"])
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    write_csv(args.out, args.cells, args.time)
    return 0


if __name__ == "__main__":
    sys.exit(main())

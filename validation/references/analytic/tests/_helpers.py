"""Outils communs aux tests : cohérence de la quadrature et ordre 2 moyenne/point."""
import numpy as np


def refine(edges):
    """Bords d'un maillage deux fois plus fin."""
    edges = np.asarray(edges, dtype=float)
    mid = 0.5 * (edges[:-1] + edges[1:])
    out = np.empty(2 * edges.size - 1)
    out[0::2], out[1::2] = edges, mid
    return out


def max_rel_split_gap(avg_fn, edges, scale):
    """Écart relatif maximal entre la moyenne d'une maille et celle de ses deux moitiés."""
    coarse = avg_fn(edges)
    fine = avg_fn(refine(edges))
    gaps = []
    for c, f, s in zip(coarse, fine, scale):
        gaps.append(np.max(np.abs(c - 0.5 * (f[0::2] + f[1::2]))) / s)
    return max(gaps)


def second_order_ratio(avg_fn, point_fn, x0, dx):
    """Rapport des écarts moyenne/point pour dx puis dx/2 (attendu proche de 4)."""
    errs = []
    for d in (dx, dx / 2):
        avg = avg_fn(np.array([x0 - d / 2, x0 + d / 2]))
        pt = point_fn(np.array([x0]))
        errs.append(np.array([abs(a[0] - p[0]) for a, p in zip(avg, pt)]))
    return errs[0] / errs[1], errs

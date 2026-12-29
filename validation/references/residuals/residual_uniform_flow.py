"""Écoulement permanent uniforme avec frottement de Manning."""

import numpy as np


# Saint-Venant, bilan de quantité de mouvement : -grad(z) =
# n² U |U| / h^(4/3). La continuité est identiquement satisfaite.
def reference(x, y, h, n, sx, sy=0.):
    slope = np.hypot(sx, sy)
    speed = h**(2 / 3) * np.sqrt(slope) / n
    return (np.full_like(x, h), np.full_like(x, h * speed * sx / slope),
            np.full_like(x, h * speed * sy / slope))


def reference_bed(x, y, sx, sy=0., datum=0.):
    return datum - sx * x - sy * y


import sys
from pathlib import Path
from scipy.integrate import quad_vec

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import analytic.uniform_flow as module


def maximum(values):
    values = np.asarray(values)
    return float(np.max(np.abs(values))) if np.all(np.isfinite(values)) else np.inf


def check(label, measured, tolerance, lower=False, detail=""):
    ok = np.isfinite(measured) and (measured > tolerance if lower else measured <= tolerance)
    relation = ">" if lower else "≤"
    print(f"{'OK' if ok else 'ÉCHEC'} | {label} | {measured:.8e} {relation} {tolerance:.8e}{detail}")
    return bool(ok)


def compare(label, actual, expected, tolerance):
    # Écart normalisé par la plus grande valeur de référence de chaque champ.
    # Pour un champ identiquement nul, on mesure l'écart absolu en unités SI.
    errors = [maximum(a - b) / (maximum(b) or 1.) for a, b in zip(actual, expected, strict=True)]
    return check(label, max(errors), tolerance)


def primitives(fields):
    h, *flows = fields
    return (h, *(np.divide(q, h, out=np.zeros_like(h), where=h > 0) for q in flows))


def derivative(func, point, step):
    # Différence centrée d'ordre quatre, applicable aux flux conservatifs.
    near = func(point + step) - func(point - step)
    far = func(point + 2 * step) - func(point - 2 * step)
    return (8 * near - far) / (12 * step)


def residual(exact, bed, g, n, x, t, dx, dt):
    def conserved(t):
        h, u = exact(x, t)
        return np.array([h, h*u, np.zeros_like(h)])

    def flux_x(x):
        h, u = exact(x, t)
        return np.array([h*u, h*u*u + g*h*h/2, np.zeros_like(h)])

    # v=0 et aucune dépendance en y pour cette solution 1D.
    h, u = exact(x, t)
    result = derivative(conserved, t, dt) + derivative(flux_x, x, dx)
    result[1] += g * h * derivative(bed, x, dx)
    if n:
        result[1] += np.divide(g*n*n*u*np.abs(u), np.cbrt(h),
                               out=np.zeros_like(h), where=h > 0)
    return result


def residual_checks(evaluate, tolerance, floor, prefix=""):
    # Deux divisions du pas par deux. Au-dessus du plancher d'arrondi,
    # chaque raffinement doit diviser le défaut par au moins quatre.
    # Le facteur asymptotique d'un stencil d'ordre quatre est seize.
    values = np.array([np.max(np.abs(evaluate(factor)), axis=1) for factor in (1., .5, .25)])
    checks = []
    for label, (coarse, half, fine) in zip(("masse", "moment x", "moment y"), values.T):
        checks.append(check(prefix + "résidu " + label, fine, tolerance,
                            detail=f" (pas initial {coarse:.3e}, demi-pas {half:.3e})"))
        ratio = max(half / max(coarse, 4 * floor), fine / max(half, 4 * floor))
        checks.append(check(prefix + "raffinement " + label, ratio, .25,
                            detail=f" (plancher {floor:.1e})"))
    return checks


def velocity_mutation(exact):
    def altered(*args):
        h, *velocities = exact(*args)
        return h, *(1.1 * component for component in velocities)

    return altered


def sample_x(bounds, breaks, margin, seed):
    rng = np.random.default_rng(seed)
    lo, hi = bounds
    x = rng.uniform(lo + margin, hi - margin, 1800)
    for point in breaks:
        x = x[np.abs(x - point) > margin]
    if x.size < 1000:
        raise ValueError(f"échantillon insuffisant : {x.size} points")
    return x


def averages_1d(reference, edges, t, breaks):
    cells = []
    for a, b in zip(edges[:-1], edges[1:]):
        points = [x for x in breaks if a < x < b]
        integral, _ = quad_vec(lambda x: np.array(reference(x, t)), a, b,
                               points=points, epsabs=1e-15, epsrel=4e-14)
        cells.append(integral / (b - a))
    return np.array(cells).T


def main():
    g, n, q, slope, length = (module.PARAMS[k] for k in ("g", "n", "q", "S", "L"))
    h = (n*n*q*q/slope)**(3/10)
    times, dx, dt = (0., 1., 10.), .3, .04

    def own(x, t):
        return reference(x, 0., h, n, slope)[:2]

    def own_bed(x):
        return reference_bed(x, 0., slope, datum=slope*length)

    length = module.PARAMS["L"]
    checks = []
    for index, t in enumerate(times):
        x = sample_x((0., length), [], 1e-4, 735 + index)
        # Inversion ou expression explicite en double précision.
        checks.extend((
            compare(f"exact t={t:.5g}, {x.size} points", module.exact(x, t),
                    primitives(own(x, t)), 2e-12),
            compare(f"fond t={t:.5g}", (module.bed(x),), (own_bed(x),), 2e-14),
        ))
        edges = length * np.array([0., .19, .37, .42, .65, 1.])
        checks.append(compare(f"moyennes t={t:.5g}, mailles lisses",
                              module.cell_average(edges, t), averages_1d(own, edges, t, []), 1e-12))

    t = times[1]
    x = sample_x((0., length), [], 2.1*dx, 974)
    def evaluate(factor, function=module.exact):
        return residual(function, module.bed, g, n, x, t, dx*factor, dt*factor)

    # L'état constant et le fond affine donnent un stencil exact hors arrondi.
    tolerance, floor = 1e-11, 1e-12
    checks.extend(residual_checks(evaluate, tolerance, floor))
    
    mutated = maximum(evaluate(.25, velocity_mutation(module.exact)))
    checks.append(check("témoin, vitesse majorée de 10 %", mutated,
                        tolerance, lower=True))
    return all(checks)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)

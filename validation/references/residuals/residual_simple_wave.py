"""Onde simple de Saint-Venant avant croisement des caractéristiques."""

import numpy as np
from scipy.optimize import brentq


# Fond plat sans frottement. Pour c=sqrt(g h), les invariants u±2c
# sont transportés à u±c. En fixant u-2c, une caractéristique droite
# conserve h, u et satisfait x = pied + (u_initial + c_initial) t.
def reference(x, t, g, height, invariant, max_speed, direction=1):
    def c(p):
        return np.sqrt(g * height(p))

    def at(point):
        def characteristic(p):
            return p + (invariant + direction * 3 * c(p)) * t - point

        radius = max_speed * abs(t) + 1e-9
        return brentq(characteristic, point - radius, point + radius, xtol=2e-14)

    foot = np.vectorize(at, otypes=[float])(x)
    h = height(foot)
    return h, h * (invariant + direction * 2 * c(foot))


def reference_bed(x):
    return np.zeros_like(x)


import sys
from pathlib import Path
from scipy.integrate import quad_vec
from scipy.optimize import minimize_scalar

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import analytic.simple_wave as module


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
    g, h0, amplitude, xc, width = (module.PARAMS[k] for k in ("g", "h0", "a", "xc", "w"))
    n = 0.
    c0 = np.sqrt(g*h0)
    speed = 3*np.sqrt(g*h0*(1+amplitude))-2*c0

    def height(p):
        return h0 * (1 + amplitude*np.exp(-((p-xc)/width)**2))

    # Minimum de dλ/dp, obtenu indépendamment sur le flanc descendant.
    def slope(s):
        return -3*g*h0*amplitude*s*np.exp(-s*s)/(width*np.sqrt(g*height(xc+width*s)))

    breaking = -1/minimize_scalar(slope, bounds=(0, 6), method="bounded").fun
    times, dx, dt = (0., .5*breaking, .7*breaking), .008, .002

    def own(x, t):
        return reference(x, t, g, height, -2*c0, speed)

    own_bed = reference_bed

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

    # Au demi-temps de déferlement, la carte caractéristique reste
    # inversible, et le raffinement vérifie la troncature du stencil.
    tolerance, floor = 3e-7, 1e-10
    checks.extend(residual_checks(evaluate, tolerance, floor))
    checks.append(check("temps de déferlement", abs(module.breaking_time()-breaking), 3e-11))
    mutated = maximum(evaluate(.25, velocity_mutation(module.exact)))
    checks.append(check("témoin, vitesse majorée de 10 %", mutated,
                        tolerance, lower=True))
    return all(checks)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)

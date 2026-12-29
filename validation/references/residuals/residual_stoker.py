"""Contre-calcul de la rupture de barrage sur fond mouillé."""

import numpy as np
from scipy.optimize import brentq


# SWASHES v7, §4.1.1, p. 23. On résout en hauteur avec le signe
# physique de la relation de choc, avant toute élévation au carré.
def waves(g, left, right):
    cl = np.sqrt(g * left)

    def mismatch(h):
        return 2 * (cl - np.sqrt(g * h)) - (h - right) * np.sqrt(
            g / 2 * (1 / h + 1 / right)
        )

    h = brentq(mismatch, right, left, xtol=1e-18)
    u = 2 * (cl - np.sqrt(g * h))
    speed = h * u / (h - right)
    return h, u, (-cl, u - np.sqrt(g * h), speed)


def reference(x, t, g, left, right, origin):
    if t == 0:
        return np.where(x < origin, left, right), np.zeros_like(x)
    middle, velocity, (head, tail, shock) = waves(g, left, right)
    s = (x - origin) / t
    fan = (2 * np.sqrt(g * left) - s) / 3
    h = np.select([s < head, s < tail, s < shock], [left, fan**2 / g, middle], right)
    u = np.select([s < head, s < tail, s < shock], [0, s + fan, velocity])
    return h, h * u


def reference_bed(x):
    return np.zeros_like(x)


import sys
from pathlib import Path
from scipy.integrate import quad_vec

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import analytic.stoker as module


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


def traces(exact, point, t, step):
    # Extrapolation quadratique à partir de trois points d'un même côté.
    return tuple(
        3 * np.array(exact(point + side * step, t))
        - 3 * np.array(exact(point + 2 * side * step, t))
        + np.array(exact(point + 3 * side * step, t))
        for side in (-1, 1)
    )


def shock_checks(exact, bed, point, t, g, speed, step, tolerance):
    left, right = traces(exact, point, t, step)
    h, u = np.column_stack((left, right))
    q = h * u
    momentum = q*u + g*h*h/2
    z = traces(lambda x, t: (bed(x),), point, t, step)
    z = np.asarray(z).ravel()
    energy = g*h*z + g*h*h/2 + q*u/2
    flux = u * (energy + g*h*h/2)
    jump_mass = maximum(np.diff(q - speed*h)) / maximum(q)
    jump_momentum = maximum(np.diff(momentum - speed*q)) / maximum(momentum)
    dissipation = -float(np.diff(flux - speed*energy)[0])
    return [
        check("continuité du fond au choc", maximum(np.diff(z)), tolerance),
        check("Rankine-Hugoniot masse, relatif", jump_mass, tolerance),
        check("Rankine-Hugoniot moment, relatif", jump_momentum, tolerance),
        check("dissipation d'énergie au choc", dissipation, 1e-10, lower=True),
    ]


def main():
    g = module.PARAMS["g"]
    left, origin, length, end = .005, 5., 10., 6.
    right = .001
    _, _, speeds = waves(g, left, right)

    def own(x, t):
        return reference(x, t, g, left, right, origin)

    geometry = {"hl": left, "x0": origin, "L": length, "T": end, "hr": right}
    checks = [check("paramètres publiés", maximum([module.PARAMS[k] - v
                                                  for k, v in geometry.items()]), 1e-14)]
    # Solutions polynomiales par morceaux, intégrées à la précision du
    # double. La tolérance couvre aussi la résolution scalaire de Stoker.
    for index, t in enumerate((0., end / 3, 2 * end / 3, end)):
        breaks = [origin + speed*t for speed in speeds] if t else [origin]
        x = sample_x((0., length), breaks, 1e-5, 550 + index)
        checks.extend((
            compare(f"exact t={t:g}, {x.size} points", module.exact(x, t),
                    primitives(own(x, t)), 2e-12),
            compare(f"fond t={t:g}", (module.bed(x),), (reference_bed(x),), 2e-14),
        ))
        edges = np.array([0., breaks[-1]-.12, breaks[-1]+.19, length])
        checks.append(compare(f"moyennes t={t:g}, maille traversée", module.cell_average(edges, t),
                              averages_1d(own, edges, t, breaks), 1e-12))

    t = end / 2
    breaks = [origin + speed*t for speed in speeds]
    checks.append(compare("positions des fronts", module.fronts(t), breaks, 1e-12))
    x = sample_x((0., length), breaks, .07, 718)

    def evaluate(factor, exact=module.exact):
        return residual(exact, module.bed, g, 0., x, t, .018*factor, .022*factor)

    # À pas fin, le résidu de flux comprend la troncature temporelle
    # en t^-k et l'arrondi sur des débits de l'ordre de 10^-3.
    tolerance = 2e-12
    checks.extend(residual_checks(evaluate, tolerance, 1e-12))
    checks.extend(shock_checks(module.exact, module.bed, module.fronts(t)[-1],
                               t, g, speeds[-1], 1e-5, 2e-11))
    checks.append(check("témoin, vitesse majorée de 10 %",
                        maximum(evaluate(.25, velocity_mutation(module.exact))),
                        tolerance, lower=True))
    return all(checks)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)

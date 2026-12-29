"""Contre-calcul des écoulements stationnaires sur une bosse."""

import numpy as np
from scipy.optimize import brentq


# SWASHES v7, §3.1, p. 8-10, équations (8) et (10).
# On inverse la charge sur chaque branche monotone plutôt que le polynôme.
def reference_bed(x):
    return np.maximum(0.2 - 0.05 * (x - 10)**2, 0)


def setup(case, g):
    q, out = {"subcritical": (4.42, 2.), "smooth": (1.53, .66),
              "jump": (.18, .33)}[case]
    k = q**2 / (2 * g)
    critical = (2 * k)**(1 / 3)
    downstream = out + k / out**2
    upstream = downstream if case == "subcritical" else .2 + 1.5 * critical

    def depth(z, energy, supercritical):
        target = energy - z
        if abs(target - 1.5 * critical) < 1e-14:
            return critical

        def balance(h):
            return h + k / h**2 - target

        interval = (np.sqrt(k / target), critical) if supercritical else (critical, target)
        return brentq(balance, *interval, xtol=2e-15)

    def flux(h):
        return q**2 / h + g * h**2 / 2

    shock = None
    if case == "jump":
        # L'aval subcritique doit aussi admettre une racine positive.
        minimum_x = 10 + np.sqrt((upstream - downstream) / .05)

        def jump(x):
            z = reference_bed(x)
            return flux(depth(z, upstream, True)) - flux(depth(z, downstream, False))

        shock = brentq(jump, minimum_x, 12)

    def reference(x, t):
        def at(point):
            after_jump = shock is not None and point >= shock
            energy = downstream if after_jump else upstream
            fast = case != "subcritical" and point > 10 and not after_jump
            return depth(reference_bed(point), energy, fast)

        h = np.vectorize(at, otypes=[float])(x)
        return h, np.full_like(h, q)

    return reference, shock


import sys
from pathlib import Path
from scipy.integrate import quad_vec

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import analytic.bump as module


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
    checks = []
    g = module.PARAMS["g"]
    for case, regime in (("subcritical", "subcritical"), ("transcritical", "smooth"), ("shock", "jump")):
        print(f"Régime {case}")
        own, shock = setup(regime, g)
        breaks = [8., 10., 12.] + ([shock] if shock is not None else [])
        length = 25.

        def exact(x, t):
            return module.exact(x, t, case)

        def bed(x):
            return module.bed(x, case)

        x = sample_x((0., length), breaks, 1e-4, 1216)
        # Résolution de Bernoulli par racines encadrées, moins bien
        # conditionnée autour de la profondeur critique.
        checks.extend((
            compare(f"exact, {x.size} points", exact(x, 0.), primitives(own(x, 0.)), 2e-11),
            compare("fond", (bed(x),), (reference_bed(x),), 2e-14),
        ))
        edges = [0., 7.7, 8.3, 9.8, 10.2, 11., 11.6, 11.8, 12.2, length]
        checks.append(compare("moyennes, ruptures de pente et ressaut si présent",
                              module.cell_average(edges, 0., case), averages_1d(own, edges, 0., breaks),
                              1e-12))
        x = sample_x((0., length), breaks, .028, 2426)

        def evaluate(factor, function=exact):
            return residual(function, bed, g, 0., x, 1., .012*factor, .04*factor)

        # Contrôle de troncature sur les branches régulières, avec stencil
        # séparé des pieds de bosse et du ressaut.
        tolerance = 2e-9
        checks.extend(residual_checks(evaluate, tolerance, 1e-11))
        if shock is not None:
            location = module.shock_position(case)
            checks.append(check("abscisse du ressaut", abs(location - shock), 1e-12))
            checks.extend(shock_checks(exact, bed, location, 0., g, 0., 1e-6, 2e-11))
        if regime == "smooth":
            h, u = exact(length, 0.)
            checks.append(check("aval torrentiel, Froude", u / np.sqrt(g*h), 1., lower=True))
        checks.append(check("témoin, vitesse majorée de 10 %",
                            maximum(evaluate(.25, velocity_mutation(exact))),
                            tolerance, lower=True))
    return all(checks)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)

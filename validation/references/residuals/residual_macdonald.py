"""Contre-calcul des profils imposés et de leur topographie de Manning."""

import numpy as np
from scipy.integrate import quad


# SWASHES v7, §3.2.1-3.2.3, p. 10-14, équations (11)-(13).
# Les profils imprimés et les hauteurs conjuguées sont disponibles séparément.
PARAMETERS = {
    "long_sub": (1000., 2., .033, None),
    "long_super": (1000., 2.5, .04, None),
    "short_jump": (100., 2., .0328, 200 / 3),
    "short_super": (100., 2., .03, None),
    "short_trans": (100., 2., .0328, None),
}


def conjugate(h, q, g):
    return h * (np.sqrt(1 + 8 * q**2 / (g * h**3)) - 1) / 2


def profile(x, g, case, conjugated=False, side=None):
    c = (4 / g)**(1 / 3)
    length, q, _, split = PARAMETERS[case]
    s = x / length - .5
    if case == "long_sub":
        return c * (1 + .5 * np.exp(-16 * s**2))
    if case == "long_super":
        return c * (1 - .2 * np.exp(-36 * s**2))
    if case == "short_jump":
        p = x / 100 - 2 / 3
        upstream = c * (4 / 3 - x / 100) - .009 * x * p
        a4 = conjugate(c * (2 / 3), q, g) / c if conjugated else 1.4305
        downstream = c * (.674202 * (p**4 + p**3) - 21.7112 * p**2 + 14.492 * p + a4)
    if case == "short_super":
        return c * (1 - .25 * np.exp(-4 * s**2))
    if case == "short_trans":
        return c * (1 - (x - 50) / 200 + (x - 50)**2 / 30000)
    left = x < split if side is None else side == "left"
    return np.where(left, upstream, downstream)


def setup(g, case, conjugated=False, datum=0.):
    length, q, n, split = PARAMETERS[case]

    def reference(x, t):
        return profile(x, g, case, conjugated), np.full_like(x, q)

    # Primitive de (11) sur chaque tronçon. À un ressaut la cote est
    # continue, tandis que la charge spécifique change.
    def head(x, side):
        h = profile(x, g, case, conjugated, side)
        return h + q**2 / (2 * g * h**2)

    def piece(a, b, side):
        friction = quad(lambda x: n**2 * q**2 / profile(
            x, g, case, conjugated, side
        )**(10 / 3), a, b, epsabs=2e-12, epsrel=2e-12)[0]
        return head(a, side) - head(b, side) - friction

    def at(x):
        if split is not None and x < split:
            return datum + piece(length, split, "right") + piece(split, x, "left")
        return datum + piece(length, x, "right")

    return reference, np.vectorize(at, otypes=[float])


import sys
from pathlib import Path
from scipy.integrate import quad_vec

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import analytic.macdonald as module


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
    cases = {"subcritical_1000": "long_sub", "supercritical_1000": "long_super",
             "jump_100": "short_jump", "supercritical_100": "short_super",
             "transcritical_100": "short_trans"}
    checks = []
    g = module.PARAMS["g"]
    for case, profile_case in cases.items():
        print(f"Canal {case}")
        length, q, n, split = PARAMETERS[profile_case]
        own, own_bed = setup(g, profile_case, conjugated=split is not None)
        breaks = [] if split is None else [split]

        def exact(x, t):
            return module.exact(x, t, case)

        def bed(x):
            return module.bed(x, case)

        x = sample_x((0., length), breaks, .001, 675)
        actual = module.params(case)
        checks.append(compare("longueur, débit et coefficient de Manning",
                              (actual["L"], actual["q"], actual["n"]), (length, q, n), 1e-14))
        # Quadrature adaptative de la primitive de Manning, et même
        # convention de cote à l'aval, contrôlée explicitement.
        checks.extend((
            compare(f"exact, {x.size} points", exact(x, 0.), primitives(own(x, 0.)), 2e-13),
            compare("fond", (bed(x),), (own_bed(x),), 2e-12),
            check("cote aval", abs(bed(length)), 1e-13),
        ))
        edges = length * np.array([0., .1, .49, .6, .71, .8, 1.])
        checks.append(compare("moyennes, maille traversée si ressaut",
                              module.cell_average(edges, 0., case),
                              averages_1d(own, edges, 0., breaks), 1e-12))
        space_step = length * .0016
        x = sample_x((0., length), breaks, 2.1*space_step, 2485)

        def evaluate(factor, function=exact):
            return residual(function, bed, g, n, x, 1., space_step*factor, .05*factor)

        # Au pas fin, la pente du fond est différenciée après quadrature.
        # L'ordre quatre est visible surtout sur la branche aval du ressaut.
        tolerance = 3e-8
        checks.extend(residual_checks(evaluate, tolerance, 1e-10))
        if split is not None:
            checks.extend(shock_checks(exact, bed, split, 0., g, 0., 1e-5, 2e-11))
            left = profile(split, g, profile_case, side="left")
            published = profile(split, g, profile_case, side="right")
            right = conjugate(left, q, g)
            momentum = lambda h: q*q/h + g*h*h/2
            checks.extend((
                check("a4 recalculé", abs(right/(4/g)**(1/3)-module.params(case)["a4"]), 1e-13),
                check("témoin, défaut relatif avec a4 publié",
                      abs(momentum(published) - momentum(left)) / momentum(left), 2e-11, lower=True),
            ))
        checks.append(check("témoin, vitesse majorée de 10 %",
                            maximum(evaluate(.25, velocity_mutation(exact))),
                            tolerance, lower=True))
    return all(checks)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)

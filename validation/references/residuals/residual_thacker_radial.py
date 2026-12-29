"""Contre-calcul de l'oscillation axisymétrique dans un paraboloïde."""

import numpy as np


# SWASHES v7, §4.2.2, p. 27-28, équation (17) et figure 4.
# Après soustraction du fond, h/h0 = k - k² r²/a².
# Le rayon est a/sqrt(k) et k(0)=a/r0, donc R(0)=sqrt(a*r0).
def motion(t, g, h0, a, r0):
    omega = np.sqrt(8 * g * h0) / a
    amplitude = (a*a - r0*r0) / (a*a + r0*r0)
    divisor = 1 - amplitude * np.cos(omega * t)
    k = np.sqrt(1 - amplitude**2) / divisor
    strain = omega * amplitude * np.sin(omega * t) / (2 * divisor)
    return k, strain


def reference(x, y, t, g, h0, a, center, r0):
    k, strain = motion(t, g, h0, a, r0)
    dx, dy = x - center, y - center
    h = h0 * np.maximum(k - k*k * (dx*dx + dy*dy) / a**2, 0)
    return h, h * strain * dx, h * strain * dy


def reference_bed(x, y, h0, a, center):
    return h0 * (((x - center)**2 + (y - center)**2) / a**2 - 1)


import sys
from pathlib import Path
from scipy.integrate import quad_vec

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import analytic.thacker_radial as module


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


def residual(exact, bed, g, x, y, t, dx, dt):
    def conserved(t):
        h, u, v = exact(x, y, t)
        return np.array([h, h*u, h*v])

    def flux_x(x):
        h, u, v = exact(x, y, t)
        return np.array([h*u, h*u*u + g*h*h/2, h*u*v])

    def flux_y(y):
        h, u, v = exact(x, y, t)
        return np.array([h*v, h*u*v, h*v*v + g*h*h/2])

    h = exact(x, y, t)[0]
    result = derivative(conserved, t, dt) + derivative(flux_x, x, dx) + derivative(flux_y, y, dx)
    result[1] += g * h * derivative(lambda p: bed(p, y), x, dx)
    result[2] += g * h * derivative(lambda p: bed(x, p), y, dx)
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


def sample_xy(length, circle, margin):
    rng = np.random.default_rng(6259)
    x, y = rng.uniform(margin, length - margin, (2, 2000))
    cx, cy, radius = circle
    smooth = np.abs(np.hypot(x - cx, y - cy) - radius) > margin
    if np.count_nonzero(smooth) < 1000:
        raise ValueError("échantillon insuffisant autour du cercle")
    return x[smooth], y[smooth]


def averages_2d(reference, edges_x, edges_y, t, circle):
    # Quadrature cartésienne imbriquée sur l'intersection disque-rectangle.
    cx, cy, radius = circle
    cells = []
    for c, d in zip(edges_y[:-1], edges_y[1:]):
        row = []
        for a, b in zip(edges_x[:-1], edges_x[1:]):
            lo, hi = max(a, cx-radius), min(b, cx+radius)
            area = (b-a) * (d-c)
            points = []
            for side in (c, d):
                if abs(side-cy) < radius:
                    offset = np.sqrt(radius**2 - (side-cy)**2)
                    points.extend(p for p in (cx-offset, cx+offset) if lo < p < hi)

            def column(x):
                offset = np.sqrt(max(0., radius**2 - (x-cx)**2))
                low, high = max(c, cy-offset), min(d, cy+offset)
                if low >= high:
                    return np.zeros(3)
                # Deux nœuds de Gauss suffisent pour le polynôme de degré
                # au plus trois sur la colonne mouillée.
                mid, half = (low+high)/2, (high-low)/2
                offset = half / np.sqrt(3.)
                return half * (np.array(reference(x, mid-offset, t))
                               + np.array(reference(x, mid+offset, t)))

            value = np.zeros(3)
            if lo < hi:
                value, _ = quad_vec(column, lo, hi, points=points, epsabs=5e-16, epsrel=1e-13)
            row.append(value / area)
        cells.append(row)
    return np.asarray(cells).reshape(-1, 3).T


def circle_checks(exact, module_circle, reference_circle, t):
    angles = np.linspace(0, 2*np.pi, 16, endpoint=False)
    nx, ny = np.cos(angles), np.sin(angles)

    def coordinates(time, inset=0.):
        cx, cy, r = module_circle(time)
        return np.array([cx + (r-inset)*nx, cy + (r-inset)*ny])

    step = 1e-5
    near = np.array(exact(*coordinates(t, step), t))
    far = np.array(exact(*coordinates(t, 2*step), t))
    middle = np.array(exact(*coordinates(t, 3*step), t))
    h, u, v = 3*near - 3*far + middle
    vx, vy = derivative(coordinates, t, 1e-3)
    # h est quadratique le long du rayon et U au plus affine.
    return [
        compare("cercle mouillé", module_circle(t), reference_circle, 1e-12),
        check("rivage, hauteur limite humide", maximum(h), 2e-12),
        check("rivage, profondeur en retrait positive", float(np.min(near[0])), 0., lower=True),
        check("rivage, hauteur du côté sec", maximum(exact(*coordinates(t, -step), t)[0]), 1e-14),
        check("rivage, vitesse normale", maximum((vx-u)*nx + (vy-v)*ny), 2e-10),
    ]


def main():
    g = module.PARAMS["g"]
    h0, a, length, parameter = .1, 1., 4., .8
    center = length/2
    period = 2*np.pi*a/np.sqrt(8*g*h0)

    def own(x, y, t):
        return reference(x, y, t, g, h0, a, center, parameter)

    def own_bed(x, y):
        return reference_bed(x, y, h0, a, center)

    def circle(t):
        k, _ = motion(t, g, h0, a, parameter)
        return center, center, a/np.sqrt(k)

    geometry = {"h0": h0, "a": a, "L": length, "r0": parameter}
    checks = [check("paramètres publiés", maximum([module.PARAMS[k] - v
                                                  for k, v in geometry.items()]), 1e-14)]
    for t in (0., .21*period, .61*period):
        wet = circle(t)
        x, y = sample_xy(length, wet, 1e-5)
        # Deux formes algébriquement équivalentes. Les profondeurs et
        # débits sont à l'échelle de h0 et de h0 sqrt(g h0).
        checks.extend((
            compare(f"exact t={t:.5g}, {x.size} points", module.exact(x, y, t),
                    primitives(own(x, y, t)), 2e-12),
            compare(f"fond t={t:.5g}", (module.bed(x, y),), (own_bed(x, y),), 2e-14),
        ))
        cx, cy, r = wet
        edges_x = cx + r*np.array([-1.1, -.65, .35, .88, 1.1])
        edges_y = cy + r*np.array([-.65, .13, .57, 1.1])
        checks.append(compare(f"moyennes t={t:.5g}, mailles traversées par le rivage",
                              module.cell_average(edges_x, edges_y, t),
                              averages_2d(own, edges_x, edges_y, t, wet), 1e-12))
        checks.extend(circle_checks(module.exact, lambda s: module.disk(s)[:3], wet, t))

    t = .21*period
    x, y = sample_xy(length, circle(t), .055)

    def evaluate(factor, function=module.exact):
        return residual(function, module.bed, g, x, y, t, .016*factor, .01*factor)

    # Stencils entièrement secs ou humides. Défaut spatial polynomial
    # nul hors arrondi, erreur dominante de troncature temporelle.
    tolerance = 2e-8
    checks.extend(residual_checks(evaluate, tolerance, 1e-11))
    checks.append(check("rayon initial de la formule imprimée",
                        abs(module.disk(0.)[2] - np.sqrt(a*parameter)), 1e-12))
    checks.append(check("témoin, vitesse majorée de 10 %",
                        maximum(evaluate(.25, velocity_mutation(module.exact))),
                        tolerance, lower=True))
    return all(checks)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)

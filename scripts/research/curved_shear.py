"""Bound the ambiguity of a surface-mode frequency, then check it by independent shooting."""

import json
from fractions import Fraction as Q
from math import cosh, factorial, pi, sinh, sqrt, tanh

from scipy.integrate import solve_ivp
from scipy.optimize import brentq

K = 2
TIME = 224
LIMIT = Q(1, 8)
SLOPE = Q(1, 100)
CURVE = Q(1, 50)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def bounds():
    """Conservative rational comparisons for the inequalities in the accompanying note."""
    # The first unused Taylor term is 4^21/21!. Subsequent ratios are at most 4/22.
    partial = sum(Q(4**i, factorial(i)) for i in range(21))
    tail = Q(4**21, factorial(21)) / (1 - Q(4, 22))
    lo, hi = Q("54.59"), Q("54.60")
    require(lo < partial < partial + tail < hi, "exp(4) bracket")

    def coth(x):
        return (x + 1) / (x - 1)

    m = SLOPE / 2 + CURVE
    a, b = Q(".694"), Q(".695")
    require(a**2 < 1 / (2*coth(lo)) < 1 / (2*coth(hi)) < b**2, "rest speed")
    require(a - 2*m > 0, "critical point")
    require(3*((a+2*m)/(a-2*m))**4 < 6, "Taylor constant")
    energy = SLOPE**2/12 + CURVE**2/5
    variance = Q(".000355")
    require(4*coth(lo**2) * energy < variance, "weighted variance")
    require(a**2-variance > Q(".69")**2, "square root denominator")
    width = Q(".00181")
    require(7*variance / Q("1.38") < width, "speed width")

    def difference(x):
        return 2*CURVE * (Q(7, 4)-Q(3, 2)*coth(x))

    require(Q(".0076") < difference(lo) < difference(hi) < Q(".0078"), "weighted difference")
    delta_lo, delta_hi = Q(".0076") - width, Q(".0078") + width
    # 3.14 < pi < 22/7 suffices.
    lower, upper = Q(".41"), Q(".69")
    require(lower < K*TIME*delta_lo/(2*Q(22, 7)), "lower phase")
    require(K*TIME*delta_hi/(2*Q("3.14")) < upper, "upper phase")
    distance = min(lower, 1-upper)
    require(distance > 2*LIMIT, "circular distance too small")
    return dict(speed_difference=[float(delta_lo), float(delta_hi)],
                accumulated_cycles=[float(lower), float(upper)],
                common_accumulated_error_above=float(lower/2),
                common_circular_error_above=float(distance/2))


def moments(s, b):
    # Integrate the actual monomials, independently of the orthogonal basis identities.
    coefficients = (b-s/2, s-6*b, 6*b)
    mean = sum(x/(i+1) for i, x in enumerate(coefficients))
    first = sum(x/(i+2) for i, x in enumerate(coefficients)) - mean/2
    square = sum(x*y/(i+j+1) for i, x in enumerate(coefficients)
                 for j, y in enumerate(coefficients))
    return mean, first, square


def root(s, b, tol):
    """Unit bottom pressure, shoot to equality at the surface and normalize afterwards."""
    def surface(c):
        def derivative(y, state):
            u = s*(y-.5) + b*(6*y*y-6*y+1)
            a = (c-u)**2
            return state[1]/a, K*K*a*state[0]

        result = solve_ivp(derivative, [0., 1.], [0., 1.], method="DOP853",
                           rtol=tol, atol=tol/100)
        require(result.success, "shooting integration")
        return result.y[:, -1]

    def error(c):
        displacement, pressure = surface(c)
        return pressure-displacement

    c = brentq(error, .6, .8, xtol=1.e-14)
    eta, pressure = surface(c)
    require(abs(pressure/eta-1) < 1.e-11, "free surface residual")
    return c, 1./eta


def diagnostic(s, b):
    loose = root(s, b, 1.e-10)
    fine = root(s, b, 1.e-12)
    require(max(abs(p-q) for p, q in zip(loose, fine, strict=True)) < 1.e-9, "tolerance check")
    c, bed = fine
    if b == 0:
        a = tanh(K)
        d = sqrt(K*a+(s*a/2)**2)-s*a/2
        require(abs(c-(s/2+d/K)) < 1.e-11, "affine dispersion")
        require(abs(bed-(d+K*s)*d/(K*sinh(K))) < 1.e-11, "affine pressure")
        if s == 0:
            require(abs(bed-1/cosh(K)) < 1.e-11, "still water pressure")
    return dict(slope=s, curvature_coefficient=b, speed=c, bed_pressure_gain=bed)


def report():
    common = moments(SLOPE, CURVE)
    require(common == moments(SLOPE, -CURVE), "profiles are distinguishable")
    require(common == (Q(0), Q(1, 1200), SLOPE**2/12 + CURVE**2/5), "unexpected moments")
    require(moments(-SLOPE, CURVE) != common, "slope reversal undetected")
    require(moments(SLOPE, 0) != common, "erased curvature undetected")
    proof = bounds()
    s, b = float(SLOPE), float(CURVE)
    controls = [diagnostic(x, 0.) for x in (0., s, -s)]
    plus, minus = diagnostic(s, b), diagnostic(s, -b)
    delta = plus["speed"] - minus["speed"]
    phase = K*TIME*delta/(2*pi)
    for value, key in [(delta, "speed_difference"), (phase, "accumulated_cycles")]:
        lower, upper = proof[key]
        require(lower < value < upper, "shooting outside analytic bounds")
    circular = abs(phase-round(phase))
    require(circular > 2*float(LIMIT), "common prediction not excluded")
    return dict(k=K, duration=TIME, tolerance_cycles=float(LIMIT), common_moments=list(map(str, common)),
                bounds=proof, affine_controls=controls, curved=[plus, minus],
                accumulated_cycles=phase, circular_distance_cycles=circular)


if __name__ == "__main__":
    print(json.dumps(report(), indent=2, allow_nan=False, sort_keys=True))

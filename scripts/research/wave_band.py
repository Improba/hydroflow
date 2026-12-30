"""Exact continuous-band checks for two uniform, still-water wave symbols."""

import argparse
import json
from dataclasses import dataclass, replace
from fractions import Fraction as Q
from math import comb, factorial

N = 32  # Bernstein degree
T = 224


@dataclass(frozen=True)
class Band:
    degree: int
    K: Q
    e: Q
    r: Q
    s: Q


BANDS = (
    Band(3, Q("2.1"), Q("0.00080"), Q("0.020"), Q("1.45")),
    Band(5, Q("2.7"), Q("0.00063"), Q("0.005"), Q("1.65")),
)

# Coefficients in ascending powers of X, ordered as D, F, L, P.
COLUMNS = {
    3: (
        [1, Q(2, 21)],
        [1, Q(3, 7), Q(1, 105)],
        [1, -Q(1, 14)],
        [1, -Q(1, 14), Q(1, 280)],
    ),
    5: (
        [1, Q(4, 33), Q(1, 495)],
        [1, Q(5, 11), Q(2, 99), Q(1, 10395)],
        [1, -Q(1, 22), Q(1, 792)],
        [1, -Q(1, 22), Q(1, 792), -Q(1, 33264)],
    ),
}


def require(condition, reason):
    if not condition:
        raise ArithmeticError(reason)


def add(p, q):
    out = [Q(0)] * max(len(p), len(q))
    for poly in (p, q):
        for i, a in enumerate(poly):
            out[i] += a
    return out


def product(*polys):
    result = [Q(1)]
    for p in polys:
        out = [Q(0)] * (len(result) + len(p) - 1)
        for i, a in enumerate(result):
            for j, b in enumerate(p):
                out[i + j] += a * b
        result = out
    return result


def compose(p, x):
    result = [p[-1]]
    for a in reversed(p[:-1]):
        result = add(product(result, x), [a])
    return result


def value(p, x):
    return sum(a * x**i for i, a in enumerate(p))


def derivative(p):
    return [i * a for i, a in enumerate(p) if i]


def bernstein_minimum(p, end):
    """Minimum of all coefficients after mapping [0,end] onto [0,1]."""
    require(len(p) <= N + 1 and p[-1] != 0, "unexpected polynomial degree")
    weights = [Q(a) * end**j / comb(N, j) for j, a in enumerate(p)]
    coefficients = [
        sum(w * comb(i, j) for j, w in enumerate(weights[:i + 1]))
        for i in range(N + 1)
    ]
    least = min(coefficients)
    return {"degree": len(p) - 1, "index": coefficients.index(least), "minimum": least}


def hyperbolic_bounds(offset, end):
    # cosh(k) or sinh(k)/k in powers of y = k^2.
    low = [Q(1, factorial(2 * j + offset)) for j in range(9)]
    n = 18 + offset
    require(2 * end < (n + 1) * (n + 2), "tail ratio must be below half")
    return low, low + [Q(2, factorial(n))]


def inequalities(band):
    """Clear positive denominators after separately bounding each factor."""
    end = band.K**2
    require(0 < end < 32**2, "sinc series requires an argument below one here")
    a_lo = [1, -Q(1, 6144)]
    a_hi = a_lo + [Q(1, 120 * 32**4)]
    x_lo = product([0, 1], a_lo, a_lo)
    x_hi = product([0, 1], a_hi, a_hi)
    c_lo, c_hi = hyperbolic_bounds(0, end)
    _, j_hi = hyperbolic_bounds(1, end)

    D, F, L, P = COLUMNS[band.degree]
    require(all(a > 0 for a in D + F), "D and F must be positive and increasing")
    # 0 <= X_lo <= X <= X_hi <= y. A decreasing P needs reversed endpoints.
    for p in (P, L):
        decreasing = product([-1], derivative(p))
        require(bernstein_minimum(decreasing, end)["minimum"] > 0, "monotonicity")
        require(value(p, end) > 0, "transfer sign")
    d_lo = compose(D, x_lo)
    f_lo, f_hi = compose(F, x_lo), compose(F, x_hi)
    p_lo, p_hi = compose(P, x_hi), compose(P, x_lo)
    return {
        "frequency_lower": add(product(a_lo, a_lo, d_lo, c_lo),
                               product([-(1 - band.e)**2], f_hi, j_hi)),
        "gain_lower": add(product(p_lo, c_lo), product([band.r - 1], f_hi)),
        "gain_upper": add(product([1 + band.r], f_lo), product([-1], p_hi, c_hi)),
    }


def negative_controls():
    failures = []
    for band in BANDS:
        for name, trial, key in (
            ("halve_e", replace(band, e=band.e / 2), "frequency_lower"),
            ("divide_r_by_100", replace(band, r=band.r / 100), "gain_upper"),
            ("extend_K", replace(band, K=band.K + Q("0.1")), "frequency_lower"),
        ):
            result = bernstein_minimum(inequalities(trial)[key], trial.K**2)
            require(result["minimum"] < 0, f"missed control {name} at degree {band.degree}")
            failures.append({
                "degree": band.degree, "change": name, "failed_inequality": key,
                "negative_coefficient_index": result["index"], "certified": False,
            })
    return failures


def pi_bounds():
    # Machin's identity with two adjacent partial sums for each arctangent.
    def atan_bounds(x):
        terms = [(-1)**j * x**(2*j + 1) / (2*j + 1) for j in range(10)]
        return sum(terms), sum(terms[:-1])

    a, b = atan_bounds(Q(1, 5))
    c, d = atan_bounds(Q(1, 239))
    low, high = Q("3.1415926535"), Q("3.1415926536")
    require(low < 16*a - 4*d < 16*b - 4*c < high, "pi bounds")
    return low, high


def symbol_bounds(k):
    """Enclose X at one point with rational alternating sums for sinc."""
    theta = k / 32
    require(0 < theta < 1, "sine bounds")
    terms = [(-1)**j * theta**(2*j) / factorial(2*j + 1) for j in range(6)]
    return (k * sum(terms))**2, (k * sum(terms[:-1]))**2


def sign_limits(degree, pi_lo, pi_hi):
    """Bracket first loss of a strictly positive transfer for 0 < k < 16 pi."""
    _, _, L, P = COLUMNS[degree]
    positive, crossing = (P, L) if degree == 3 else (L, P)
    c, b, a = positive
    require(a > 0 and b*b < 4*a*c, "non-crossing transfer")
    slope = derivative(crossing)
    if degree == 3:
        require(slope[0] < 0, "slope of cubic L")
        x_lo = x_hi = Q(14)
        k_lo, k_hi = Q("3.7502361"), Q("3.7502362")
    else:
        c, b, a = slope
        require(a < 0 and b*b < 4*a*c, "slope of quintic P")
        x_lo, x_hi = Q("29.21693066"), Q("29.21693067")
        k_lo, k_hi = Q("5.4313085"), Q("5.4313086")
    require(value(crossing, x_lo) >= 0 >= value(crossing, x_hi), "root in X")
    require(symbol_bounds(k_lo)[1] < x_lo <= x_hi < symbol_bounds(k_hi)[0], "root in k")
    return {
        "degree": degree,
        "first_zero": "bed_velocity" if degree == 3 else "bed_pressure",
        "X": [x_lo, x_hi], "k": [k_lo, k_hi],
        "wavelength_over_depth": [2*pi_lo / k_hi, 2*pi_hi / k_lo],
    }


def certify(band, pi_lo, pi_hi):
    require(0 < band.e < 1 and 0 < band.r <= Q("0.05"), "transfer tolerance")
    require(band.s > 0 and band.s**2 >= band.K > 0, "frequency upper bound")
    checks = {key: bernstein_minimum(poly, band.K**2) for key, poly in inequalities(band).items()}
    require(all(row["minimum"] > 0 for row in checks.values()), "band not certified")

    delta = T * (band.s * band.e + band.s**3 / 12288)
    b = 1 / ((1 - band.K**2 / 2048) * (1 - band.e)) - 1
    pressure = delta + b + band.r * (1 + b)
    require(delta <= pi_lo / 4 and pressure <= Q("0.35"), "horizon exceeded")
    return {
        **vars(band),
        "minimum_wavelength_over_depth": [2*pi_lo / band.K, 2*pi_hi / band.K],
        "bernstein": checks,
        "upper_bounds": {
            "phase_radians": delta, "phase_cycles": delta / (2*pi_lo),
            "absolute_pressure_gain_error": band.r, "launch_mismatch": b,
            "relative_elevation_and_discharge": delta + b,
            "relative_pressure": pressure,
        },
    }


def proof():
    controls = negative_controls()
    pi_lo, pi_hi = pi_bounds()
    return {
        "negative_controls": controls,
        "bernstein_degree": N, "T": T, "dx": Q(1, 16), "dt": Q(1, 32),
        "shear": 0, "pi": [pi_lo, pi_hi],
        "sign_limits": [sign_limits(b.degree, pi_lo, pi_hi) for b in BANDS],
        "bands": [certify(b, pi_lo, pi_hi) for b in BANDS],
        "passed": True,
    }


if __name__ == "__main__":
    argparse.ArgumentParser(description=__doc__).parse_args()
    try:
        report = proof()
    except ArithmeticError as error:
        report = {"passed": False, "reason": str(error)}
    print(json.dumps(report, default=str, separators=(",", ":")))
    raise SystemExit(0 if report["passed"] else 1)

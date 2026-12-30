"""One fixed two-coefficient wave column and its rational checks for Q12-R."""

from fractions import Fraction as Q
import json
import math
from numbers import Real


LAMBDA = Q(1287, 8870)
ANCHOR = Q(117, 20)
X_MAX = Q(27, 10) ** 2

# Derivative norm squared, mass, integral and bed slope of b1 + lambda b2.
A = Q(1, 5) + LAMBDA**2 / 9
B = Q(2, 105) - 2 * LAMBDA / 315 + 2 * LAMBDA**2 / 693
I = -Q(1, 8) + LAMBDA / 48
T = -Q(1, 2) + 3 * LAMBDA / 8

# D, F, P and L all have constant coefficient A. See reduced-column.md.
F1 = B + A / 3
F2 = B / 3 - Q(1, 225)
P1 = F1 - A / 2
P2 = F2 - B / 2 - I / 15
L1 = B + T / 15


def _transfers(x):
    d = A + B * x
    f = A + x * (F1 + x * F2)
    p = A + x * (P1 + x * P2)
    slope = A + x * L1
    return f / d, p / f, slope / d


def _real_scalar(value):
    # Some duration scalars register as numbers.Real. Keep the rational checks
    # dependency-free while restricting typed inputs to integer and float kinds.
    kind = getattr(getattr(value, "dtype", None), "kind", None)
    return isinstance(value, Real) and not isinstance(value, bool) and kind in (None, "i", "u", "f")


def column(kappa, *, shear=None):
    """Return R, instantaneous bed pressure gain G and bed slope S at staggered kappa."""
    if not _real_scalar(shear) or shear != 0:
        raise ValueError("the reduced column requires explicit zero shear")
    if not _real_scalar(kappa) or not kappa > 0:
        raise ValueError("expected a positive real staggered wavenumber")
    kappa = float(kappa)
    x = kappa * kappa
    if not math.isfinite(x * x):
        raise ValueError("wavenumber outside the finite range for the column polynomials")
    return _transfers(x)


def _original(x, quintic):
    """Original controls in the uniform-packet normalisation, evaluated at rational X."""
    if quintic:
        d = 1 + 4 * x / 33 + x**2 / 495
        f = 1 + 5 * x / 11 + 2 * x**2 / 99 + x**3 / 10395
        slope = 1 - x / 22 + x**2 / 792
        p = slope - x**3 / 33264
    else:
        d = 1 + 2 * x / 21
        f = 1 + 3 * x / 7 + x**2 / 105
        slope = 1 - x / 14
        p = slope + x**2 / 280
    return f / d, p / f, slope / d


def _record(values):
    return dict(zip(("R", "G", "S"), map(str, values), strict=True))


def _anchor():
    x = ANCHOR
    ratio = (x / 315) / (Q(1, 9) + 2 * x / 693)
    a = x / (15 * (A + B * x))
    b = LAMBDA * a
    # Residuals of both unrestricted free rows in the junction basis.
    row1 = -x / 15 + (Q(1, 5) + 2 * x / 105) * a - x * b / 315
    row2 = -x * a / 315 + (Q(1, 9) + 2 * x / 693) * b
    reduced = _transfers(x)
    quintic = _original(x, True)
    return {
        "X": str(x),
        "lambda_from_last_row": str(ratio),
        "quintic_free_residuals": [str(row1), str(row2)],
        "reduced": _record(reduced),
        "quintic": _record(quintic),
        "passed": x == (Q(21, 10)**2 + X_MAX) / 2 and ratio == LAMBDA
        and row1 == row2 == 0 and reduced == quintic,
    }


def _long_wave():
    # Match terms in D R = F, F G = P and D S = L through the first differences.
    r1 = (F1 - B) / A
    g1 = (P1 - F1) / A
    r2 = (F2 - B * r1) / A
    g2 = (P2 - F2 - F1 * g1) / A
    s1 = (L1 - B) / A
    dr, dg, ds = r2 + Q(1, 45), g2 - Q(5, 24), s1 + Q(1, 6)
    return {
        "reduced_minus_cubic": {
            "R_X2": str(dr), "G_X2": str(dg), "S_X": str(ds), "speed_X2": str(-dr / 2),
        },
        "passed": r1 == Q(1, 3) and g1 == -Q(1, 2)
        and dr == Q(1, 45) - 1 / (225 * A) > 0
        and dg == -I / (15 * A) - Q(1, 24) < 0
        and ds == T / (15 * A) + Q(1, 6) > 0,
    }


def _signs():
    # An affine minimum is at an endpoint. Also check the vertex of a convex quadratic.
    points = [Q(0), X_MAX]
    if P2 > 0 and 0 < -P1 / (2 * P2) < X_MAX:
        points.append(-P1 / (2 * P2))
    min_p = min(A + x * (P1 + x * P2) for x in points)
    min_l = min(A, A + X_MAX * L1)
    return {
        "X_interval": ["0", str(X_MAX)],
        "positive_denominator_coefficients": min(A, B, F1, F2) > 0,
        "min_P": str(min_p),
        "min_L": str(min_l),
        "passed": min(A, B, F1, F2, min_p, min_l) > 0,
    }


def _adverse():
    x = Q(36)
    reduced = _transfers(x)
    cubic = _original(x, False)
    quintic = _original(x, True)
    return {
        "kappa": 6,
        "reduced": _record(reduced),
        "cubic": _record(cubic),
        "quintic": _record(quintic),
        "exact_G": 1 / math.cosh(6),
        "exact_S": 6 / math.sinh(6),
        "passed": reduced[2] < 0 < reduced[1] and cubic[2] < 0 < cubic[1]
        and quintic[1] < 0 < quintic[2],
    }


def _rejects_shear():
    for kwargs in ({}, *({"shear": s} for s in (None, False, "0", 0j, math.nan, math.inf, 1, -1))):
        try:
            column(1, **kwargs)
        except ValueError:
            continue
        return False
    return column(1, shear=0) == column(1, shear=0.0)


def self_check():
    """Report exact identities separately from in-band sign acceptance."""
    anchor = _anchor()
    long_wave = _long_wave()
    adverse = _adverse()
    signs = _signs()
    refusal = _rejects_shear()
    passed = refusal and all(check["passed"] for check in (anchor, long_wave, adverse))
    return {
        "status": "passed" if passed else "failed",
        "sign_status": "passed" if signs["passed"] else "failed",
        "lambda": str(LAMBDA),
        "anchor": anchor,
        "long_wave": long_wave,
        "signs": signs,
        "adverse": adverse,
        "explicit_zero_shear": refusal,
    }


if __name__ == "__main__":
    report = self_check()
    print(json.dumps(report, indent=2, allow_nan=False))
    if report["status"] != "passed" or report["sign_status"] != "passed":
        raise SystemExit(1)

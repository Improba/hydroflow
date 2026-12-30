"""Controlled-rounding scalar screen for transition-bound.md, never a solver.

Every mathematical quantity is an Arb enclosure. Integer indices are exact;
decimal input strings denote decimal real numbers, not binary64 approximations.
Call configure_precision before constructing modes. No physical computation is
performed on import. The caller owns prereview, freeze, provenance and archiving.
"""

from bisect import bisect_left
from dataclasses import dataclass

import flint
from flint import arb, ctx


NCELL = 8192
NSTEPS = 7168
INDICES = tuple(range(6, 36)) + tuple(range(72, 153))


def configure_precision(bits=160):
    """Require the frozen binding and at least 128 bits of working precision."""
    if flint.__version__ != "0.8.0":
        raise RuntimeError("python-flint==0.8.0 is required")
    if type(bits) is not int or bits < 128:
        raise ValueError("precision must be an integer of at least 128 bits")
    ctx.prec = bits


def _precision():
    if ctx.prec < 128 or flint.__version__ != "0.8.0":
        raise RuntimeError("call configure_precision before evaluating bounds")


def _real(value):
    """Reject accidental binary64 inputs on the certified arithmetic path."""
    if type(value) not in (int, str, arb):
        raise TypeError("use an integer, decimal string or Arb enclosure")
    result = arb(value)
    if not result.is_finite():
        raise ValueError("nonfinite input")
    return result


def parameters():
    _precision()
    return {"h": arb(1) / 16, "dt": arb(1) / 32,
            "period": arb(512), "launch": arb(10),
            "amplitude": arb(1) / 1000, "gate": arb(7) / 20,
            "short_center": arb.pi() * 7 / 16,
            "short_width": arb(11) / 50,
            "long_center": arb(1) / 4, "long_width": arb(1) / 16}


def score_steps():
    return tuple(range(3840, NSTEPS + 1, 4))


@dataclass(frozen=True)
class Mode:
    j: int
    k: arb
    a: arb
    S: arb
    C: arb
    kappa: arb
    c: arb
    f1: arb
    R: arb
    phi: arb
    omega: arb


def build_modes():
    """Exact decimal/rational launch with both discrete temporal branches.

    The cumulative cubic basis has K=diag(1,1/5), G00=1/3,
    G01=-1/15, G11=2/105. Eliminating the shape coefficient gives
    f1=-M01/M11 and R=M00-M01**2/M11.
    """
    p = parameters()
    modes = []
    bands = ((range(6, 36), p["long_center"], p["long_width"]),
             (range(72, 153), p["short_center"], p["short_width"]))
    for indices, center, width in bands:
        wave_numbers = [2 * arb.pi() * j / p["period"] for j in indices]
        # General Arb powers can be indeterminate on intervals crossing
        # zero, including the short band's exact centre at j=112.
        offsets = [(k - center) / width for k in wave_numbers]
        weights = [(-(z * z) / 2).exp() for z in offsets]
        normalization = sum(weights, arb(0))
        for j, k, weight in zip(indices, wave_numbers, weights):
            a = p["amplitude"] * weight / normalization
            z = k * p["h"] / 2
            sine, C = z.sin_cos()
            S = sine / z
            kappa = 2 * sine / p["h"]
            X = kappa**2
            M11 = arb(1) / 5 + 2 * X / 105
            f1 = X / (15 * M11)
            R = 1 + X / 3 - X**2 / (225 * M11)
            c = (k.tanh() / k).sqrt()
            phi = 2 * (p["dt"] * kappa / (2 * R.sqrt())).atan()
            modes.append(Mode(j, k, a, S, C, kappa, c, f1, R,
                              phi, k * c))
    return tuple(modes)


def prepare_coefficient(modes, x=None):
    """Return (phi, cosine weight, sine weight) for psi_c,1 at one face."""
    p = parameters()
    x = arb(170) + p["h"] if x is None else _real(x)
    terms = []
    for m in modes:
        sine, cosine = (m.k * (x - p["launch"])).sin_cos()
        common = m.f1 * m.a * m.S
        terms.append((m.phi, common * m.c / m.C * cosine,
                      common / m.R.sqrt() * sine))
    return tuple(terms)


def evaluate_coefficient(terms, step):
    """Evaluate an endpoint directly, avoiding accumulated interval widening."""
    _precision()
    if type(step) is not int or step < 0:
        raise ValueError("step must be a nonnegative integer")
    total = arb(0)
    for phi, cosine_weight, sine_weight in terms:
        sine, cosine = (step * phi).sin_cos()
        total += cosine_weight * cosine + sine_weight * sine
    if not total.is_finite():
        raise ArithmeticError("nonfinite endpoint enclosure")
    return total


def coefficient(modes, step, x=None):
    return evaluate_coefficient(prepare_coefficient(modes, x), step)


def histories(modes, x, steps=None):
    """Physical right-going Airy and cubic histories, including both branches.

    Q12-E reconstructs E/S and q/S, where q is the adjacent-face mean.
    The right-going split gives a*(cos(alpha)*cos(n*phi) +
    (sqrt(R)*c/C+C/(sqrt(R)*c))/2*sin(alpha)*sin(n*phi)).
    The complete-spectrum observation equals this launch-band expression
    on the uniform trajectory only. beta0 below uses every resolved mode.
    """
    p = parameters()
    x = _real(x)
    steps = score_steps() if steps is None else tuple(steps)
    if any(type(n) is not int or n < 0 for n in steps):
        raise ValueError("history steps must be nonnegative integers")
    airy, cubic = [arb(0) for _ in steps], [arb(0) for _ in steps]
    for m in modes:
        alpha = m.k * (x - p["launch"])
        sine, cosine = alpha.sin_cos()
        factor = m.R.sqrt() * m.c / m.C
        cosine_weight = m.a * cosine
        sine_weight = m.a * (factor + 1 / factor) * sine / 2
        for i, n in enumerate(steps):
            sn, cn = (n * m.phi).sin_cos()
            cubic[i] += cosine_weight * cn + sine_weight * sn
            airy[i] += m.a * (alpha - m.omega * n * p["dt"]).cos()
    if not all(v.is_finite() for v in airy + cubic):
        raise ArithmeticError("nonfinite history enclosure")
    return tuple(airy), tuple(cubic)


def beta0(x):
    """Elevation block dual norm by real Parseval, all 8192 frequencies."""
    p = parameters()
    x = _real(x)
    total = arb(1)  # The mean coefficient is counted once.
    for j in range(1, NCELL // 2):
        z = arb.pi() * j / NCELL
        total += 2 * (z / z.sin())**2
    z = arb.pi() / 2
    nyquist = (arb.pi() * (x - p["h"] / 2) / p["h"]).cos()
    edge = nyquist * z / z.sin()
    total += edge * edge  # Real Nyquist counted once, including a zero crossing.
    result = (total / (4 * NCELL * p["h"])).sqrt()
    if not result.is_finite() or not (result > 0):
        raise ArithmeticError("invalid point functional norm")
    return result


def norm(values):
    _precision()
    terms = (_real(v) for v in values)
    result = sum((x*x for x in terms), arb(0)).sqrt()
    if not result.is_finite():
        raise ArithmeticError("nonfinite norm enclosure")
    return result


def history_margin(airy, cubic):
    """Absolute margin, never computed from rounded report figures."""
    if len(airy) != len(cubic) or not airy:
        raise ValueError("histories must have equal nonzero lengths")
    return parameters()["gate"] * norm(airy) - norm(
        [_real(c) - _real(a) for a, c in zip(airy, cubic)])


def residual_component(previous, current):
    """Signed r_i[n] at the retained b0 face x=170, endpoint difference."""
    p = parameters()
    return -(_real(current) - _real(previous)) / (15 * p["h"] * p["dt"])


def radius_increment(previous, current):
    p = parameters()
    Hii = p["h"] * (1 + arb(2) / (3 * p["h"]**2))
    return p["dt"] * abs(residual_component(previous, current)) / Hii.sqrt()


def _test(lhs, margin):
    lhs, margin = _real(lhs), _real(margin)
    lower, upper = lhs.lower(), margin.upper()
    relation = "inconclusive"
    if lower > upper:
        relation = "strict_violation"
    elif lhs.upper() <= margin.lower():
        relation = "satisfied"
    return {"lhs": lhs, "rhs": margin, "lower": lower, "upper": upper,
            "gap": lower - upper, "relation": relation}


def necessary_test(beta, radii, margin):
    """Equation (3); equality is satisfied, never a strict violation."""
    _precision()
    return _test(_real(beta) * norm(radii), margin)


def early_test(beta, radius, q, margin):
    """Equation (4); q counts scored saves at or after this endpoint."""
    _precision()
    if type(q) is not int or q < 0:
        raise ValueError("q must be a nonnegative integer")
    return _test(_real(beta) * arb(q).sqrt() * _real(radius), margin)


def screen(modes, *, shear, on_endpoint=None, on_history=None):
    """Stream the frozen one-face screen; no matrix or mixed trajectory.

    Callbacks receive (step,coefficient), including step zero, and
    (x,airy_tuple,cubic_tuple) for each of the two fixed physical probes.
    Exceptions, including failed independent controls, propagate to the caller.
    Result numbers remain Arb objects for the caller's outward serialization.
    """
    _precision()
    if type(shear) not in (int, float, arb) or shear != 0:
        raise ValueError("only known zero shear is supported")
    modes = tuple(modes)
    if tuple(m.j for m in modes) != INDICES:
        raise ValueError("the frozen 111 launch modes are required")
    probes = {}
    for x in (100, 170):
        airy, cubic = histories(modes, x)
        if on_history is not None:
            on_history(x, airy, cubic)
        airy_norm = norm(airy)
        error_norm = norm([c - a for a, c in zip(airy, cubic)])
        probes[str(x)] = {"beta0": beta0(x), "airy_norm": airy_norm,
                          "cubic_error_norm": error_norm,
                          "margin": parameters()["gate"] * airy_norm - error_norm,
                          "early_test": None, "final_test": None}
    saves = score_steps()
    saved_radii = []
    terms = prepare_coefficient(modes)
    previous = evaluate_coefficient(terms, 0)
    if on_endpoint is not None:
        on_endpoint(0, previous)
    radius = arb(0)
    status = "inconclusive"
    for step in range(1, NSTEPS + 1):
        current = evaluate_coefficient(terms, step)
        if on_endpoint is not None:
            on_endpoint(step, current)
        radius += radius_increment(previous, current)
        previous = current
        pos = bisect_left(saves, step)
        if pos < len(saves) and saves[pos] == step:
            saved_radii.append((step, radius))
        for probe in probes.values():
            probe["early_test"] = early_test(
                probe["beta0"], radius, len(saves) - pos, probe["margin"])
        if any(p["early_test"]["relation"] == "strict_violation"
               for p in probes.values()):
            status = "certificate_ruled_out"
            break
    else:
        for probe in probes.values():
            probe["final_test"] = necessary_test(
                probe["beta0"], [r for _, r in saved_radii], probe["margin"])
        relations = [p["final_test"]["relation"] for p in probes.values()]
        if "strict_violation" in relations:
            status = "certificate_ruled_out"
        elif all(r == "satisfied" for r in relations):
            status = "necessary_condition_survives"
    return {"status": status, "stop_step": step, "radius": radius,
            "saved_radii": tuple(saved_radii), "probes": probes}

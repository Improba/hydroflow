"""Exact simple wave and wall reflection for the preregistered horizontal zoom.

Derivation from the frictionless flat-bed shallow-water equations in
Delestre et al., SWASHES 2.2. The characteristic map transports constant
u - 2c. All comparisons use cell averages of conserved quantities.
"""

from math import comb, fsum, isfinite, sqrt

G = 9.81
C0 = sqrt(G)
GAUGES = (96, 224, 288, 352)
CUTS = (128, 160)
TIMES = range(37)

# Positive nodes and corresponding weights of Gauss-Legendre on [-1,1].
_HALF = (
    (0.1834346424956498, 0.3626837833783620),
    (0.5255324099163290, 0.3137066458778873),
    (0.7966664774136267, 0.2223810344533745),
    (0.9602898564975363, 0.1012285362903763),
)
_RULE = [(s * node, weight) for node, weight in _HALF for s in (-1, 1)]


def _check(ok, what):
    if not ok:
        raise ValueError(what)


def residuals(offset=0):
    """Exact residual coefficients after cancelling the common c_a / (g x_a).

    Use monomials c^i K^j with K = u - 2c. Scale both equations by two
    so the pressure in the momentum flux has an integer coefficient.
    """
    storage = {(2, 0): 2}
    mass = {(2, 1): 2, (3, 0): 4}
    impulse = {(2, 2): 2, (3, 1): 8, (4, 0): 9}
    speed = {(1, 0): 3, (0, 1): 1, (0, 0): offset}

    def equation(state, flux):
        # d(flux)/dc - speed * d(state)/dc
        poly = {(i-1, j): i*v for (i, j), v in flux.items()}
        for (i, j), v in state.items():
            for (p, q), a in speed.items():
                key = (i-1+p, j+q)
                poly[key] = poly.get(key, 0) - i*v*a
        return {f"c^{i} K^{j}": v for (i, j), v in poly.items() if v}

    return {"continuity": equation(storage, mass), "momentum": equation(mass, impulse)}


def _delta(r):
    return (1-r*r)**2 / 8


def _foot(x, t):
    """Foot in r, clipped at both support edges. Exterior water is uniform."""
    shifted = x - (5+C0)*t - 80
    if shifted <= -40 or shifted >= 40:
        return -1.0 if shifted < 0 else 1.0
    if not t:
        return shifted / 40
    lo, hi = -1.0, 1.0
    for _ in range(60):
        r = (lo + hi) / 2
        if 40*r + 3*t*_delta(r) < shifted:
            lo = r
        else:
            hi = r
    return (lo + hi) / 2


def _primitive(k, r, t):
    """Antiderivative of delta^k dx/dr using binomial expansion."""
    terms = [(-1)**j * comb(2*k, j) * r**(2*j+1)/(2*j+1) for j in range(2*k+1)]
    return 40 * fsum(terms)/8**k + 3*t*_delta(r)**(k+1)/(k+1)


def _mean(left, right, t, differences):
    """Integrate only excess over the ambient state on the support."""
    l, r = _foot(left, t), _foot(right, t)
    if l == r:
        return 1., 5.
    middle, scale = (l+r)/2, (r-l)/2
    width = right-left
    h, q = [], []
    for node, weight in _RULE:
        z = middle + scale * node
        c = C0 + _delta(z)
        jac = 40 - 1.5*t*z*(1-z*z)
        _check(jac > 0, "folded characteristic map")
        h.append(weight * jac * (c*c/G - 1))
        q.append(weight * jac * (c*c/G * (5 + 2*(c-C0)) - 5))
    means = 1 + fsum(h)*scale/width, 5 + fsum(q)*scale/width

    # Cross-check using independent integrals of the three powers of delta.
    a, b, d = [(_primitive(k, r, t) - _primitive(k, l, t))/width for k in (1, 2, 3)]
    excess = (2*C0*a+b)/G
    predicted = 1+excess, 5+5*excess+2*(a+(2*C0*b+d)/G)
    gap = max(abs(x-y) for x, y in zip(means, predicted))
    _check(gap <= 1e-11, "quadrature differs from primitive")
    differences.append(gap)
    return means


def _row(origin, dx, east, differences):
    _check(dx in (1, 0.25) and 0 <= origin < east <= 448, "invalid initial grid")
    n = int((east-origin)/dx)
    _check(n*dx == east-origin, "partial cell")
    row = [_mean(origin+i*dx, origin+(i+1)*dx, 0, differences) for i in range(n)]
    return [h for h, _ in row], [q for _, q in row]


def initial(origin, dx, east=448):
    """Return one longitudinal row of depth and discharge per unit width."""
    return _row(origin, dx, east, [])


def _jump(h, u, speed):
    mass = speed*(h-1) - (h*u-5)
    momentum = speed*(h*u-5) - (h*u*u-25 + G/2*(h*h-1))
    _check(max(abs(mass), abs(momentum)) < 1e-11, "jump residual")
    return {"mass": mass, "momentum": momentum}


def wall():
    """The wall state is at rest. Find the conjugate depth of the left shock."""
    lo, hi = 1., 8.
    for _ in range(60):
        h = (lo + hi)/2
        if (h-1)*sqrt(G*(h+1)/(2*h)) < 5:
            lo = h
        else:
            hi = h
    h = (lo+hi)/2
    speed = 5/(h-1)
    _check(-sqrt(G*h) < -speed < 5-C0, "wall shock fails entropy ordering")
    return {"depth": h, "speed": speed, "threshold": (1+h)/2, "jump": _jump(h, 0., -speed),
            "arrival_s": {str(cut): (208-cut)/speed for cut in CUTS}}


def arrival(cut, dx, time, dt):
    """Check one observed first crossing of the midpoint depth."""
    _check(cut in CUTS and dx in (1, 0.25), "wall grid")
    _check(0 < dt <= time <= 36 and isfinite(time), "wall time")
    speed = wall()["speed"]
    target, limit = (208-cut)/speed, 4*dx/speed + dt
    _check(abs(time-target) <= limit, "mistimed reflection")
    return {"target_s": target, "observed_s": time, "dt_s": dt,
            "error_s": abs(time-target), "limit_s": limit}


def _speeds():
    # The shock curve at test depth h* decreases with the endpoint depth.
    # A left shock's speed increases with left depth and decreases with h*.
    drop = 2*(1.5-1.15)*sqrt(G*(1.5+1.15)/(2*1.5*1.15))
    slow = 4.8 - sqrt(G*1.5*(1.5+0.95)/(2*0.95))
    _check(drop > 5.5-4.8 and slow > 0 and 4.8 > 1.1*sqrt(G*1.15), "unsafe envelope")
    mid = 5 - 3*sqrt(5*G/8)
    shock = (4*mid-5)/3
    right = mid + 8*C0
    _check(5 > 1.1*C0 and right > 1.1*6*C0, "jump endpoints")
    _check(mid-2*C0 < shock < 0 < 5-C0 and shock < mid+2*C0 < right+6*C0, "wave order")
    _check(abs((right-12*C0) - (mid-4*C0)) < 1e-11, "rarefaction invariant")
    return {"drop_lower": drop, "speed_lower": slow, "counterexample_speed": shock,
            "right_velocity": right, "counterexample_jump": _jump(4, mid, shock)}


def reference():
    """Check the protocol, then emit the exact output histories in SI."""
    bad = residuals(1)
    _check(all(bad.values()), "speed fault escaped")
    clean = residuals()
    _check(not any(clean.values()), "nonzero analytical residual")
    jac = 1 - (3/8)*(36/40)*8/(3*sqrt(3))
    crest = 80 + (5+C0+3/8)*36
    _check(jac > 0 and crest > 353 and 160 < 40+(5+C0)*36 < 120+(5+C0)*36 < 448,
           "invalid simple-wave window")
    _check(5 > 1.1*(C0+1/8), "wave is not outgoing")
    errors = []
    dose = 8*80*(_mean(40, 120, 0, errors)[0]-1)
    deviations = []
    _check(dose > 0, "empty pulse")
    for dx in (1., 0.25):
        row, flow = _row(0, dx, 448, errors)
        deviations.append(abs(8*dx*fsum(h-1 for h in row) - dose))
        for cut in CUTS:
            _check(all(h == 1 for h in row[int(cut/dx):])
                   and all(q == 5 for q in flow[int(cut/dx):]), "local initial projection")
    gauges = {}
    for x in GAUGES:
        values = [_mean(x, x+1, t, errors) for t in TIMES]
        gauges[str(x)] = {"depth": [h for h, _ in values], "stage": [h for h, _ in values],
                          "discharge": [8*q for _, q in values]}
    volumes = {str(cut): [] for cut in CUTS}
    for t in TIMES:
        deviations.append(abs(8*448*(_mean(0, 448, t, errors)[0]-1) - dose))
        for cut in CUTS:
            upstream = 8*cut*(_mean(0, cut, t, errors)[0]-1)
            volumes[str(cut)].append(40*t+dose-upstream)
    _check(max(deviations) <= 128*2**-52 * 448*8, "excess volume changed")
    return {"times": list(TIMES), "gauges": gauges, "volumes": volumes, "dose": dose,
            "checks": {"jacobian_lower": jac, "crest_at_end_m": crest,
                       "shifted_speed": bad, "residuals": clean,
                       "max_mean_gap": max(errors), "max_volume_gap_m3": max(deviations),
                       "wall": wall(), "speeds": _speeds()}}

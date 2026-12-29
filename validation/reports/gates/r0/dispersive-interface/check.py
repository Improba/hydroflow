"""Linear scattering at a steadily moving change of vertical polynomial space."""

import json
from dataclasses import dataclass
from functools import cache

import sympy as sp
from mpmath import mp

mp.dps = 55
RESIDUAL = mp.mpf("1e-38")
HARMONICS = range(19, 24)
WEIGHTS = (1, 4, 6, 4, 1)


def zero(value):
    assert mp.norm(value) < RESIDUAL, value


def show(value):
    return float(mp.nstr(value, 12))


def level(n):
    b = mp.matrix([mp.sqrt(4 * i + 1) for i in range(n + 1)])
    stiffness = mp.matrix(n + 1)
    for i in range(n + 1):
        for j in range(n + 1):
            d = 2 * min(i, j)
            stiffness[i, j] = b[i] * b[j] * d * (d + 1) / 2
    return b, stiffness


B, K = level(2)


def dot(a, b):
    return mp.re(mp.fdot(a, b, conjugate=True))


@dataclass
class Mode:
    k: mp.mpf | mp.mpc
    p: mp.matrix  # potential vector, normalised to unit elevation
    speed: mp.mpf | None  # relative group speed or None for a decaying/growing exponential

    def direction(self):
        return mp.sign(self.speed if self.speed is not None else self.k.imag)


@cache
def spectrum(n, speed_percent, harmonic):
    """Count real roots exactly. Check continued-fraction roots against the matrix equation."""
    x = sp.Symbol("k")
    u = 0
    for j in range(2 * n + 1, 0, -1):
        u = x**2 / (2 * j - 1 + u)
    w = sp.Rational(harmonic, 20) + sp.Rational(speed_percent, 100) * x
    poly = sp.Poly(sp.cancel(u - w**2).as_numer_denom()[0], x)
    assert poly.degree() == 2 * (n + 1) and poly.is_sqf
    roots = mp.polyroots([int(c) for c in poly.all_coeffs()], extraprec=150, maxsteps=300)
    assert sum(k.imag == 0 for k in roots) == poly.count_roots(-sp.oo, sp.oo)
    assert min(abs(k - r) for i, k in enumerate(roots) for r in roots[:i]) > RESIDUAL
    b, stiffness = level(n)
    v = mp.mpf(speed_percent) / 100
    modes = []
    for k in roots:
        omega = mp.mpf(harmonic) / 20 + v * k
        matrix = stiffness + k**2 * mp.eye(n + 1)
        p = mp.lu_solve(matrix, -1j * omega * b)
        zero(1j * omega * mp.fdot(b, p) - 1)
        zero((matrix - omega**2 * b * b.T) * p)
        speed = None
        if not k.imag:
            assert omega > 0
            speed = k * omega * dot(p, p) - v
            assert abs(speed) > RESIDUAL
        modes.append(Mode(k, mp.matrix(list(p) + [0] * (2 - n)), speed))
    return modes


def trace(waves, sigma, v, distance=0):
    p, px, pt = (mp.matrix(3, 1) for _ in range(3))
    for mode, coefficient in waves:
        value = coefficient * mp.exp(1j * mode.k * distance) * mode.p
        p += value
        px += 1j * mode.k * value
        pt -= 1j * (sigma + v * mode.k) * value
    eta = -mp.fdot(B, pt)
    mass = px[0] - v * eta
    momentum = -pt[0] - v * px[0]
    energy = (abs(eta)**2 + dot(px, px) + dot(p, K * p)) / 4
    power = -dot(px, pt) / 2 - v * energy
    return px, eta, mass, momentum, power


def scatter(n, speed_percent, harmonic, faulty=False):
    v = mp.mpf(speed_percent) / 100
    sigma = mp.mpf(harmonic) / 20
    left = spectrum(n, speed_percent, harmonic)
    right = spectrum(2, speed_percent, harmonic)
    incoming = [m for m in left if m.speed is not None and m.speed > 0]
    incident = min(incoming, key=lambda m: m.k)
    reflected = [m for m in left if m.direction() < 0]
    transmitted = [m for m in right if m.direction() > 0]
    assert len(reflected) == n + 1 and len(transmitted) == 3

    def column(mode):
        flux = 1j * mode.k * mode.p
        if not faulty:
            flux -= v * B
        return mp.matrix(list(mode.p) + list(flux)[:n + 1])

    cols = list(map(column, reflected)) + [-column(m) for m in transmitted]
    matrix = mp.matrix([list(c) for c in cols]).T
    solution = mp.lu_solve(matrix, -column(incident))
    zero(matrix * solution + column(incident))
    back = list(zip(reflected, list(solution)[:n + 1], strict=True))
    out = list(zip(transmitted, list(solution)[n + 1:], strict=True))
    upstream = trace([(incident, 1)] + back, sigma, v)
    downstream = trace(out, sigma, v)
    gradient = downstream[0] - upstream[0]
    work = v * (dot(gradient, gradient) - v**2 * abs(mp.fdot(B, gradient))**2) / 4
    power = incident.speed / 2

    def flux(waves):
        return sum(m.speed * abs(c)**2 / 2 for m, c in waves if m.speed is not None)

    zero(upstream[4] - power - flux(back))
    zero(downstream[4] - flux(out))
    zero(downstream[3] - upstream[3])
    if faulty:
        assert abs(downstream[2] - upstream[2]) > RESIDUAL
        assert abs(downstream[4] - upstream[4] - work) > RESIDUAL
        return dict(mass_jump_amplitude=show(abs(downstream[2] - upstream[2])),
                    relative_unexplained_power=show((downstream[4] - upstream[4] - work) / power))

    zero(downstream[2] - upstream[2])
    zero(downstream[4] - upstream[4] - work)
    # Independent invariant: wave action across the face.
    action = 0
    for waves in (back, out):
        for mode, c in waves:
            if mode.speed is not None:
                action += abs(mode.speed) * abs(c)**2 / (sigma + v * mode.k)
    zero(action - incident.speed / (sigma + v * incident.k))

    channels = sorted([(m, c) for m, c in out if m.speed is not None], key=lambda pair: pair[0].k)
    reference = mp.exp(8j * channels[0][0].k)
    signal = trace(out, sigma, v, 8)[1]
    if n == 2:
        zero(signal - reference)
        zero(flux(back))
        zero(work)

    row = dict(sigma=show(sigma), k_incident=show(incident.k),
               k_right_real=sorted(show(m.k) for m in right if m.speed is not None),
               k_transmitted=[show(m.k) for m, _ in channels],
               transmitted_power_ratio=[show(flux([(m, c)]) / power) for m, c in channels],
               reflected_power_ratio=show(-flux(back) / power), work_ratio=show(work / power),
               probe_gain=show(abs(signal)), probe_phase_turns=show(mp.arg(signal / reference) / (2 * mp.pi)))
    # Exact linear water: sigma < sqrt(k) - v*k <= 1/(4*v) for a positive outgoing k and v.
    blocked = speed_percent > 0 and 4 * speed_percent * harmonic >= 2000
    return row, mp.matrix([power, -flux(back), flux(out), work, abs(signal - reference)**2,
                           flux(out) if blocked else 0])


def band(speed):
    totals = mp.matrix(6, 1)
    rows = []
    for harmonic, weight in zip(HARMONICS, WEIGHTS, strict=True):
        scatter(2, speed, harmonic)
        row, metrics = scatter(1, speed, harmonic)
        totals += weight**2 * metrics
        rows.append(row)
    power, reflection, transmission, work, error, blocked = totals
    zero(reflection + transmission - power - work)
    return dict(v=show(mp.mpf(speed) / 100), reflected_power_ratio=show(reflection / power),
                transmitted_power_ratio=show(transmission / power), work_ratio=show(work / power),
                transmitted_share_excluded_by_exact_bound=show(blocked / transmission),
                relative_probe_rms_error=show(mp.sqrt(error / sum(w**2 for w in WEIGHTS))), tones=rows)


if __name__ == "__main__":
    report = dict(bands=[band(v) for v in (-20, 0, 20, 23)],
                  fixed_face_control_at_v_023_sigma_105=scatter(1, 23, 21, True))
    print(json.dumps(report, indent=2))

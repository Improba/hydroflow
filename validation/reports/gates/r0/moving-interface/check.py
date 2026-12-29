"""A compact wave packet crossing a subcritical moving pressure-closure interface."""

import json
import math
from fractions import Fraction


def scattering(a, b, speed):
    if abs(speed) >= min(a, b):
        raise ValueError("incoming and outgoing directions require subcritical speed")
    reflected = (b - a) * (a - speed) / ((a + b) * (a + speed))
    transmitted = 2 * a * (a - speed) / ((a + b) * (b - speed))
    return reflected, transmitted


def pulse(tau):
    if abs(tau) >= 1:
        return 0.0
    return math.cos(math.pi * tau / 2) ** 2


def field(x, t, a, b, v, r, transmission, side):
    distance = x - v * t
    if side == "left":
        incident = pulse(t - distance / (a - v))
        reflected = r * pulse(t - distance / (-a - v))
        return incident + reflected, a * (incident - reflected)
    eta = transmission * pulse(t - distance / (b - v))
    return eta, b * eta


def integrate(t, a, b, v, r, transmission, intervals=2048):
    # Split the quadrature at the discontinuity and use each one-sided trace there.
    mass = momentum = energy = 0.0
    for side, start, end, c in (("left", -8, v * t, a), ("right", v * t, 8, b)):
        dx = (end - start) / intervals
        for index in range(intervals + 1):
            x = start + dx * index
            eta, q = field(x, t, a, b, v, r, transmission, side)
            # Composite Simpson rule on each side.
            weight = dx * (1 if index in (0, intervals) else (4 if index % 2 else 2)) / 3
            mass += weight * eta
            momentum += weight * q
            energy += weight * (c ** 2 * eta ** 2 + q ** 2) / 2
    return mass, momentum, energy


def experiment(speed, right_speed, static_law=False):
    a, b, v = Fraction(1), Fraction(right_speed), Fraction(speed)
    r, trans = scattering(a, b, 0 if static_law else v)
    eta_left = 1 + r
    q_left = a * (1 - r)
    eta_right = trans
    q_right = b * trans
    mass_jump = (q_right - v * eta_right) - (q_left - v * eta_left)
    momentum_jump = (b ** 2 * eta_right - v * q_right) - (a ** 2 * eta_left - v * q_left)
    # Independent far-field inventories from each outgoing pulse width.
    mass_in = a - v
    mass_out = (a + v) * r + (b - v) * trans
    momentum_in = a * (a - v)
    momentum_out = -a * (a + v) * r + b * (b - v) * trans
    assert mass_out - mass_in == mass_jump
    assert momentum_out - momentum_in == momentum_jump
    if static_law:
        assert mass_jump != 0 and momentum_jump == 0
    else:
        assert mass_jump == momentum_jump == 0
    incoming_energy = a ** 2 * (a - v)  # common pulse integral cancels in ratios
    reflected_energy = a ** 2 * (a + v) * r ** 2 / incoming_energy
    transmitted_energy = b ** 2 * (b - v) * trans ** 2 / incoming_energy
    def relative_energy_flux(c, eta, q):
        return c ** 2 * eta * q - v * (c ** 2 * eta ** 2 + q ** 2) / 2

    work = (relative_energy_flux(b, eta_right, q_right)
            - relative_energy_flux(a, eta_left, q_left)) / incoming_energy
    assert reflected_energy + transmitted_energy - 1 == work
    if v == 0 or a == b:
        assert reflected_energy + transmitted_energy == 1
    if a == b:
        assert r == 0 and trans == 1

    af, bf, vf, rf, tf = map(float, (a, b, v, r, trans))
    samples = [integrate(t, af, bf, vf, rf, tf) for t in (-2, -0.75, -0.125, 0, 0.5, 0.875, 2)]
    mass_residual = max(abs(m - float(mass_in)) for m, _, _ in samples)
    momentum_residual = max(abs(p - float(momentum_in)) for _, p, _ in samples)
    energy_ratio = samples[-1][2] / samples[0][2]
    assert abs(energy_ratio - float(reflected_energy + transmitted_energy)) < 1e-8
    if not static_law:
        assert max(mass_residual, momentum_residual) < 1e-6
    return {
        "left_speed": af, "right_speed": bf, "interface_speed": vf,
        "reflected_elevation": rf, "transmitted_elevation": tf,
        "reflected_to_incident_lab_frequency": float((a - v) / (a + v)) if r else None,
        "transmitted_to_incident_lab_frequency": float(b * (a - v) / (a * (b - v))),
        "squared_norm_energy_reflected_fraction": float(reflected_energy),
        "squared_norm_energy_transmitted_fraction": float(transmitted_energy),
        "interface_work_over_incident_energy": float(work),
        "energy_ratio_quadrature": energy_ratio,
        "relative_mass_flux_jump_at_unit_pulse": str(mass_jump),
        "relative_momentum_flux_jump_at_unit_pulse": str(momentum_jump),
        "max_mass_residual_quadrature": mass_residual,
        "max_momentum_residual_quadrature": momentum_residual,
    }


def main():
    cases = {
        "stationary": experiment("0", "3/4"),
        "approaching": experiment("-1/2", "3/4"),
        "receding": experiment("1/2", "3/4"),
        "no_contrast": experiment("1/2", "1"),
        "faulty_static_law_on_moving_face": experiment("1/2", "3/4", static_law=True),
    }
    for excluded in (Fraction(3, 4), Fraction(1)):
        try:
            scattering(1, Fraction(3, 4), excluded)
        except ValueError:
            continue
        raise AssertionError("inadmissible speed accepted")
    print(json.dumps(cases, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

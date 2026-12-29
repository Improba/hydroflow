"""Finite smooth gravity-wave packet with a temporary change of pressure closure."""

import cmath
import json
import math


def advance(state, k, speed, duration):
    eta, discharge = state
    angle = k * speed * duration
    cosine, sine = math.cos(angle), -1j * math.sin(angle)
    return (cosine * eta + sine * discharge / speed,
            cosine * discharge + sine * speed * eta)


def energy(state, speed):
    eta, discharge = state
    return (abs(eta) ** 2 + abs(discharge / speed) ** 2) / 2


def branches(state, speed):
    eta, discharge = state
    return (eta + discharge / speed) / 2, (eta - discharge / speed) / 2


def simulate(k, carrier, hydro_duration, gap, count):
    speed = math.sqrt(math.tanh(k) / k)
    initial = (1, speed)
    # Both surrounding high-detail intervals are common to switch and reference.
    state = advance(initial, k, speed, 1)
    elapsed = 1
    removed = restored = 0.0
    phase_error = 0.0
    for _ in range(count):
        removed += energy(state, 1) - energy(state, speed)
        start = state
        # Trace forward phase continuously in the restored basis, even for long dwells.
        subdivisions = max(1, math.ceil(8 * k * hydro_duration / math.pi))
        previous = branches(start, speed)[0]
        for index in range(1, subdivisions + 1):
            t = hydro_duration * index / subdivisions
            state = advance(start, k, 1, t)
            forward = branches(state, speed)[0]
            phase_error += -cmath.phase(forward / previous) - k * speed * hydro_duration / subdivisions
            previous = forward
        restored += energy(state, speed) - energy(state, 1)
        state = advance(state, k, speed, gap)
        elapsed += hydro_duration + gap
    state = advance(state, k, speed, 1)
    reference = advance(initial, k, speed, elapsed + 1)
    forward, backward = branches(state, speed)
    plus = abs(forward)
    minus = abs(backward)
    total = energy(state, speed)
    ratio = 1 / speed
    gamma = (ratio + 1 / ratio) / 2
    beta = (ratio - 1 / ratio) / 2
    theta = k * hydro_duration
    if count == 1:
        expected = complex(math.cos(theta), -gamma * math.sin(theta))
        assert abs(forward / reference[0] - expected * cmath.exp(1j * speed * theta)) < 1e-12
        assert abs(minus - beta * abs(math.sin(theta))) < 1e-12
    if k == carrier and count > 1:
        assert abs(minus - math.sinh(count * math.log(ratio))) < 1e-12
    assert abs(total - 1 - removed - restored) < 1e-11
    assert abs(plus ** 2 - minus ** 2 - 1) < 1e-11
    return {
        "phase_turns": phase_error / math.tau,
        "forward_amplitude_ratio": plus,
        "backward_amplitude_ratio": minus,
        "energy_ratio": total,
        "downgrade_jump": removed,
        "upgrade_jump": restored,
        "forward_complex_error": abs(forward - reference[0]),
        "budget_residual": abs(total - 1 - removed - restored),
    }


def packet(carrier, periods, count=1):
    duration = math.tau * periods / carrier
    carrier_speed = math.sqrt(math.tanh(carrier) / carrier)
    gap = math.pi / (2 * carrier * carrier_speed) if count > 1 else 0
    # Finite Fourier series with common phase and a smooth envelope.
    weights = (1, 4, 6, 4, 1)
    total = sum(w ** 2 for w in weights)
    modes = []
    phase_cap = backward_cap = gain_cap = 0.0
    for offset in range(-2, 3):
        k = carrier * (1 + offset / 8)
        row = simulate(k, carrier, duration, gap, count)
        modes.append(row)
        speed = math.sqrt(math.tanh(k) / k)
        gamma = (speed + 1 / speed) / 2
        beta = (1 / speed - speed) / 2
        theta = k * duration
        if count == 1:
            phase = (1 - speed) * theta + min((gamma - 1) / 2, (gamma - 1) * theta)
            upper_backward = beta * min(theta, 1)
            assert abs(row["phase_turns"]) <= phase / math.tau + 1e-12
            assert row["backward_amplitude_ratio"] <= upper_backward + 1e-12
            assert row["forward_amplitude_ratio"] - 1 <= gamma - 1 + 1e-12
            phase_cap = max(phase_cap, phase / math.tau)
            backward_cap = max(backward_cap, upper_backward)
            gain_cap = max(gain_cap, gamma - 1)


    def mean(key, power=1):
        return sum(w ** 2 * row[key] ** power for w, row in zip(weights, modes)) / total

    result = {
        "carrier_kH": carrier,
        "hydrostatic_carrier_periods_per_dwell": periods,
        "dwells": count,
        "carrier": modes[2],
        "max_abs_phase_turns": max(abs(row["phase_turns"]) for row in modes),
        "max_forward_gain": max(row["forward_amplitude_ratio"] - 1 for row in modes),
        "backward_rms_amplitude_ratio": math.sqrt(mean("backward_amplitude_ratio", 2)),
        "forward_rms_complex_error": math.sqrt(mean("forward_complex_error", 2)),
        "energy_ratio": mean("energy_ratio"),
        "downgrade_jump": mean("downgrade_jump"),
        "upgrade_jump": mean("upgrade_jump"),
        "max_budget_residual": max(row["budget_residual"] for row in modes),
    }
    if count == 1:
        result["single_dwell_bounds"] = {
            "phase_turns": phase_cap, "backward_amplitude_ratio": backward_cap, "forward_gain": gain_cap,
        }
    return result


def main():
    cases = {
        "zero_dwell": packet(1, 0),
        "long_wave": packet(0.25, 0.25),
        "short_wave": packet(3, 0.25),
        "carrier_cancellation": packet(3, 0.5),
        "long_dwell": packet(1, 4),
        "four_pulses": packet(1, 0.25, 4),
        "single_pulse": packet(1, 0.25),
    }
    assert cases["zero_dwell"]["forward_rms_complex_error"] < 1e-12
    print(json.dumps(cases, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Independently sample the uniform odd-polynomial wave bands against Airy theory."""

import cmath
import json
import math
from dataclasses import dataclass


DX = 1 / 16
DT = 1 / 32
END_TIME = 224
SAVE_EVERY = 1 / 8
CLUSTERED_SAMPLES = 512
LOW_K_SAMPLES = 30
FIELD_LIMIT = 0.35
PHASE_LIMIT = 1 / 8
GAIN_LIMIT = 0.05
IDENTITY_TOLERANCE = 1e-12
BANDS = {3: (2.1, 0.00080, 0.020), 5: (2.7, 0.00063, 0.005)}


def solve(augmented):
    """Reduce a small augmented matrix using Gaussian elimination with partial pivoting."""
    size = len(augmented)
    for col in range(size):
        pivot = max(range(col, size), key=lambda row: abs(augmented[row][col]))
        augmented[col], augmented[pivot] = augmented[pivot], augmented[col]
        pivot_row = augmented[col]
        for row in augmented[col + 1:]:
            multiplier = row[col] / pivot_row[col]
            row[col:] = [a - multiplier * b for a, b in zip(row[col:], pivot_row[col:])]

    answer = []
    for row in reversed(augmented):
        col = size - len(answer) - 1
        known = math.fsum(a * b for a, b in zip(row[col + 1:size], reversed(answer)))
        answer.append((row[-1] - known) / row[col])
    return answer[::-1]


@dataclass(frozen=True)
class Column:
    inertia: float
    slope: float
    gain: float


def column(degree, kappa):
    powers = range(1, degree + 1, 2)
    x = kappa * kappa
    # Integrate each pair of monomials and their derivatives over the unit depth.
    # The last row prescribes the surface value and the last unknown is the inertia.
    equations = [
        [i * j / (i + j - 1) + x / (i + j + 1) for j in powers] + [-1.0, 0.0]
        for i in powers
    ]
    equations.append([1.0] * len(powers) + [0.0, 1.0])
    *coefficients, inertia = solve(equations)
    shape_integral = math.fsum(a / (i + 1) for a, i in zip(coefficients, powers))
    return Column(inertia, coefficients[0], 1 - x * shape_integral / inertia)


@dataclass(frozen=True)
class Airy:
    omega: float
    speed: float
    bed_gain: float
    relation_residual: float


def airy(k):
    omega = math.sqrt(k * math.tanh(k))
    speed = omega / k
    bed_gain = 1 / math.cosh(k)
    # Integrate the exact horizontal velocity and recover pressure from bed momentum.
    integrated_discharge = math.sinh(k) * bed_gain / omega
    momentum_gain = omega**2 / (k * math.sinh(k))
    residual = max(abs(integrated_discharge - speed), abs(momentum_gain - bed_gain))
    return Airy(omega, speed, bed_gain, residual)


@dataclass(frozen=True)
class CellWave:
    column: Column
    spatial_omega: float
    midpoint_omega: float
    elevation_rate: float
    discharge_rate: float

    def at(self, t):
        # Solve the two cell-variable oscillators with initial E = q/c = 1.
        angle = self.midpoint_omega * t
        real = math.cos(angle)
        imaginary = -math.sin(angle) / self.spatial_omega
        return complex(real, self.elevation_rate * imaginary), complex(real, self.discharge_rate * imaginary)

    def midpoint_residual(self, t):
        elevation, discharge = self.at(t)
        next_elevation, next_discharge = self.at(t + DT)
        elevation_defect = next_elevation - elevation + 0.5j * DT * self.elevation_rate * (
            next_discharge + discharge
        )
        discharge_defect = next_discharge - discharge + 0.5j * DT * self.discharge_rate * (
            next_elevation + elevation
        )
        return max(abs(elevation_defect), abs(discharge_defect))


def cell_wave(degree, k, reference):
    theta = k * DX / 2
    kappa = 2 * math.sin(theta) / DX
    projection = math.cos(theta)
    solved = column(degree, kappa)
    # q = cos(theta) Q. In the state (E, q/c), both initial amplitudes are one.
    elevation_rate = kappa * reference.speed / projection
    discharge_rate = kappa * projection / (reference.speed * solved.inertia)
    spatial_omega = math.sqrt(elevation_rate * discharge_rate)
    # The complex midpoint factor has this argument after rationalizing the denominator.
    step = spatial_omega * DT
    midpoint_omega = math.atan2(step, 1 - (step / 2) ** 2) / DT
    return CellWave(solved, spatial_omega, midpoint_omega, elevation_rate, discharge_rate)


def phase_cycles(wave, reference, t):
    return abs(reference.omega - wave.midpoint_omega) * t / math.tau


def adverse_controls():
    k = 2.5
    reference = airy(k)
    wave = cell_wave(3, k, reference)
    end_elevation, _ = wave.at(END_TIME)
    elevation_error = abs(end_elevation - cmath.exp(-1j * reference.omega * END_TIME))
    phase = phase_cycles(wave, reference, END_TIME)
    gain_error = abs(wave.column.gain - reference.bed_gain)
    travel_passed = phase <= PHASE_LIMIT and gain_error <= GAIN_LIMIT and elevation_error > 0.60

    kappa = 6
    cubic_slope = column(3, kappa).slope
    quintic_gain = column(5, kappa).gain
    exact_slope = kappa / math.sinh(kappa)
    exact_gain = 1 / math.cosh(kappa)
    signs_passed = cubic_slope < 0 < exact_slope and quintic_gain < 0 < exact_gain
    return {
        "cubic_history": {
            "k": k,
            "time_s": END_TIME,
            "absolute_phase_cycles": phase,
            "absolute_bed_gain_error": gain_error,
            "absolute_elevation_error": elevation_error,
            "required_elevation_error_above": 0.60,
            "passed": travel_passed,
        },
        "high_frequency_signs": {
            "kappa": kappa,
            "cubic_bed_slope": cubic_slope,
            "exact_bed_slope": exact_slope,
            "quintic_bed_gain": quintic_gain,
            "exact_bed_gain": exact_gain,
            "passed": signs_passed,
        },
    }


def wavenumbers(limit):
    # Include the upper endpoint and add dyadic probes near the excluded zero mode.
    clustered = {
        limit * math.sin(math.pi * index / (2 * CLUSTERED_SAMPLES)) ** 2
        for index in range(1, CLUSTERED_SAMPLES)
    }
    return sorted(clustered | {limit} | {math.ldexp(limit, -index) for index in range(1, LOW_K_SAMPLES + 1)})


def sample_band(degree, upper_k, e_bound, r_bound, times):
    ks = wavenumbers(upper_k)
    minimum_m = minimum_slope = minimum_gain = math.inf
    maximum_r = gain_error = phase = airy_residual = midpoint_residual = 0.0
    elevation_peak = discharge_peak = pressure_peak = (0.0, 0.0, 0.0)
    for k in ks:
        reference = airy(k)
        wave = cell_wave(degree, k, reference)
        gain = wave.column.gain
        relative_gain = gain / reference.bed_gain
        minimum_m = min(minimum_m, wave.spatial_omega / reference.omega)
        minimum_slope = min(minimum_slope, wave.column.slope)
        minimum_gain = min(minimum_gain, gain)
        maximum_r = max(maximum_r, abs(relative_gain - 1))
        gain_error = max(gain_error, abs(gain - reference.bed_gain))
        phase = max(phase, phase_cycles(wave, reference, END_TIME))
        airy_residual = max(airy_residual, reference.relation_residual)
        midpoint_residual = max(midpoint_residual, wave.midpoint_residual(END_TIME - DT))
        for t in times:
            exact = cmath.exp(-1j * reference.omega * t)
            elevation, discharge = wave.at(t)
            elevation_peak = max(elevation_peak, (abs(elevation - exact), k, t))
            discharge_peak = max(discharge_peak, (abs(discharge - exact), k, t))
            pressure_peak = max(pressure_peak, (abs(relative_gain * elevation - exact), k, t))

    passed = (
        minimum_m >= 1 - e_bound
        and maximum_r <= r_bound
        and minimum_slope > 0
        and minimum_gain > 0
        and gain_error <= GAIN_LIMIT
        and phase <= PHASE_LIMIT
        and max(elevation_peak[0], discharge_peak[0], pressure_peak[0]) <= FIELD_LIMIT
        and max(airy_residual, midpoint_residual) <= IDENTITY_TOLERANCE
    )
    return {
        "minimum_sampled_k": ks[0],
        "maximum_sampled_k": ks[-1],
        "wavenumber_samples": len(ks),
        "space_time_samples": len(ks) * len(times),
        "minimum_m": minimum_m,
        "required_minimum_m": 1 - e_bound,
        "maximum_relative_bed_gain_error": maximum_r,
        "required_maximum_relative_bed_gain_error": r_bound,
        "minimum_bed_slope": minimum_slope,
        "minimum_bed_gain": minimum_gain,
        "maximum_absolute_bed_gain_error": gain_error,
        "maximum_absolute_phase_cycles": phase,
        "peak_absolute_elevation_error": elevation_peak,
        "peak_absolute_discharge_over_c_error": discharge_peak,
        "peak_pressure_error_relative_to_airy_bed_gain": pressure_peak,
        "maximum_airy_relation_residual": airy_residual,
        "maximum_midpoint_step_residual": midpoint_residual,
        "passed": passed,
    }


def main():
    controls = adverse_controls()
    times = tuple(index * SAVE_EVERY for index in range(int(END_TIME / SAVE_EVERY) + 1))
    bands = {degree: sample_band(degree, *limits, times) for degree, limits in BANDS.items()}
    passed = all(control["passed"] for control in controls.values()) and all(
        band["passed"] for band in bands.values()
    )
    report = {
        "adverse_controls": controls,
        "scope": (
            "Finite numerical samples of a flat, uniform zero-shear column. "
            "The continuous bounds require analytical proof."
        ),
        "initial_cell_state": "E = q/c = 1, with the common spatial factor removed",
        "peak_tuple": "error magnitude, physical k, time in seconds",
        "sampling": {
            "dx_m": DX,
            "dt_s": DT,
            "saved_time_step_s": SAVE_EVERY,
            "last_time_s": END_TIME,
            "times_per_wavenumber": len(times),
        },
        "limits": {
            "complex_field_error": FIELD_LIMIT,
            "absolute_phase_cycles": PHASE_LIMIT,
            "absolute_bed_gain_error": GAIN_LIMIT,
            "identity_residual": IDENTITY_TOLERANCE,
        },
        "band_samples_by_polynomial_degree": bands,
        "passed": passed,
    }
    print(json.dumps(report, indent=2, allow_nan=False))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())

"""Uniform linear surface modes for the U2 piecewise-linear vertical closure."""

import math


def _shape(order: int, step: float, k_squared: float) -> tuple[list[float], float, float, float]:
    """Assemble K, eliminate the fixed endpoints, and recover the upward reactions."""
    stiffness = 1.0 / step
    mass = k_squared * step / 6.0
    diagonal = [0.0] * (order + 1)
    off_diagonal = [0.0] * order
    for left in range(order):
        diagonal[left] += stiffness + 2.0 * mass
        diagonal[left + 1] += stiffness + 2.0 * mass
        off_diagonal[left] += -stiffness + mass

    shape = [0.0] * (order + 1)
    shape[-1] = 1.0
    if order > 1:
        # Thomas elimination on the positive definite interior block. Store the
        # right-hand side in the interior slots of the solution array.
        pivots = diagonal[1:-1]
        shape[-2] = -off_diagonal[-1]
        for node in range(2, order):
            factor = off_diagonal[node - 1] / pivots[node - 2]
            pivots[node - 1] -= factor * off_diagonal[node - 1]
            shape[node] -= factor * shape[node - 1]
        shape[-2] /= pivots[-1]
        for node in range(order - 2, 0, -1):
            shape[node] = (shape[node] - off_diagonal[node] * shape[node + 1]) / pivots[node - 1]

    surface = diagonal[-1] * shape[-1] + off_diagonal[-1] * shape[-2]
    bed = -(diagonal[0] * shape[0] + off_diagonal[0] * shape[1])
    residual = 0.0
    for node in range(1, order):
        row = off_diagonal[node - 1] * shape[node - 1] + diagonal[node] * shape[node]
        row += off_diagonal[node] * shape[node + 1]
        residual = max(residual, abs(row))
    return shape, surface, bed, residual


def _shape_integrals(shape: list[float], step: float, k_squared: float) -> tuple[float, float, float]:
    """Integrate f, z f, and the kinetic energy weight independently of K."""
    integral = moment = energy = 0.0
    for index in range(len(shape) - 1):
        lower, upper = shape[index], shape[index + 1]
        z_lower = -1.0 + index * step
        mean = (lower + upper) / 2.0
        slope = (upper - lower) / step
        integral += step * mean
        moment += step * (z_lower * mean + step * (lower + 2.0 * upper) / 6.0)
        energy += step * (slope * slope + k_squared * (lower * lower + lower * upper + upper * upper) / 3.0)
    return integral, moment, energy


def _mode(
    k: float, k_squared: float, shear: float, speed: float, shape: list[float],
    step: float, surface: float, bed: float,
) -> tuple[float, float, float]:
    """Return frequency, weak bed pressure, and maximum absolute mode residual."""
    # Normalize eta to one, so A is the surface-frame speed and Q its bed-frame speed.
    current = shear / 2.0
    discharge = current + speed
    omega = k * discharge
    bed_pressure = (speed + shear) * speed * bed
    flux = current * current + 2.0 * current * speed + (1.0 - shear * speed) / surface
    residual = max(
        abs(speed * (speed * surface + shear) - 1.0),
        abs(k * speed * shape[0]),
        abs(k * speed * shape[-1] - (omega - k * current)),
    )

    # Integrate P_v' from the surface. For t in [0,1], the first three moments
    # of the linear f integrate (speed - s*z)*f and its t-weight exactly.
    pressure = 1.0
    integrated_flux = current * current
    pressure_scale = k_squared * speed * step
    for index in range(len(shape) - 2, -1, -1):
        lower, upper = shape[index], shape[index + 1]
        z_lower = -1.0 + index * step
        intrinsic_lower = speed - shear * z_lower
        intrinsic_delta = -shear * step
        mean = (lower + upper) / 2.0
        first_moment = (lower + 2.0 * upper) / 6.0
        second_moment = (lower + 3.0 * upper) / 12.0
        slope = (upper - lower) / step
        mean_pressure = pressure - pressure_scale * (
            intrinsic_lower * first_moment + intrinsic_delta * second_moment
        )
        pressure_below = pressure - pressure_scale * (intrinsic_lower * mean + intrinsic_delta * first_moment)

        # Weak local derivatives compare the vertical traces with horizontal
        # momentum at faces. The layer flux instead uses the piecewise constant P_m.
        lower_derivative = slope - k_squared * step * (mean - first_moment)
        upper_derivative = slope + k_squared * step * first_moment
        lower_trace = speed * (intrinsic_lower * lower_derivative + shear * lower)
        upper_trace = speed * ((intrinsic_lower + intrinsic_delta) * upper_derivative + shear * upper)
        momentum_pressure = speed * (intrinsic_lower * slope + shear * lower)
        pressure_defect = -pressure_scale * shear * step * mean / 6.0
        residual = max(
            residual,
            abs(pressure - upper_trace),
            abs(pressure_below - lower_trace),
            abs(mean_pressure - momentum_pressure - pressure_defect),
        )
        mean_current = current + shear * (z_lower + step / 2.0)
        integrated_flux += step * (2.0 * mean_current * speed * slope + momentum_pressure)
        pressure = pressure_below

    residual = max(
        residual, abs(pressure - bed_pressure), abs(integrated_flux - flux),
        abs(omega * discharge - k * integrated_flux),
    )
    return omega, bed_pressure, residual


def solve(k: float, s: float | None, order: int, cells: int = 0) -> dict:
    """Solve both real modes at H=g=1 and report the positive intrinsic branch's bed gain.

    Orders 0 and -1 are the hydrostatic and still-water SGN projections.
    A centered periodic grid uses at least three cells per wavelength. Time is exact.
    Residuals are absolute in the scaled equations and include both branches.
    """
    if s is None or not math.isfinite(s):
        raise ValueError("a finite signed shear is required")
    if not math.isfinite(k) or k <= 0.0:
        raise ValueError("k must be finite and positive")
    if type(order) is not int or order not in (-1, 0, 1, 2, 4, 8):
        raise ValueError("order must be -1, 0, 1, 2, 4 or 8")
    if type(cells) is not int or (cells != 0 and cells < 3):
        raise ValueError("cells must be zero or an integer of at least three")

    k_eff = float(k)
    if cells:
        angle = math.tau / cells
        k_eff *= math.sin(angle) / angle
    k_squared = k_eff * k_eff

    direct_solves = 0
    surface = bed = None
    if order == 0:
        omega, omega_minus, bed_gain, residual = k_eff, -k_eff, 1.0, 0.0
    elif order == -1:
        mass = 1.0 + k_squared / 3.0
        omega = k_eff / math.sqrt(mass)
        omega_minus = -omega
        # Integrate vertical acceleration from the linear vertical velocity.
        bed_gain = 1.0 - omega * omega / 2.0
        residual = abs(mass * omega * omega - k_squared)
    else:
        step = 1.0 / order
        shape, surface, bed, weak_residual = _shape(order, step, k_squared)
        direct_solves = int(order > 1)
        integral, moment, energy = _shape_integrals(shape, step, k_squared)

        # Use the product of the roots for the speed that would lose digits to
        # subtraction. Their signs select the branches in the surface frame.
        root_scale = math.hypot(s, 2.0 * math.sqrt(surface)) / 2.0 + abs(s) / 2.0
        if s >= 0.0:
            speed_plus, speed_minus = 1.0 / root_scale, -root_scale / surface
        else:
            speed_plus, speed_minus = root_scale / surface, -1.0 / root_scale
        omega, bed_gain, plus_residual = _mode(k_eff, k_squared, s, speed_plus, shape, step, surface, bed)
        omega_minus, _, minus_residual = _mode(k_eff, k_squared, s, speed_minus, shape, step, surface, bed)

        # The real, distinct modes span the state. Their orthogonality in the
        # independently integrated energy rules out energy exchange for any mix.
        residual = max(
            weak_residual, plus_residual, minus_residual,
            abs(surface - energy), 1.0 - surface,
            abs(surface - bed - k_squared * integral),
            abs(bed - (1.0 + k_squared * moment)),
            abs(1.0 + energy * speed_plus * speed_minus),
        )

    return {
        "omega": omega,
        "bed_gain": bed_gain,
        "omega_minus": omega_minus,
        "k_eff": k_eff,
        "surface_reaction": surface,
        "bed_reaction": bed,
        "residual_max": residual,
        "direct_solves": direct_solves,
    }

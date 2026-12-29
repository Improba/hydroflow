"""Check the registered L10 manufactured solution from the inviscid shallow-water equations.

Run from the repository root with Python 3.11 or later. This check uses
finite Fourier polynomials and direct edge integration, independently of
both the manufactured reference program and the discrete order certificate.
"""

from hashlib import sha256
import json
from math import cos, isclose, pi, sin, sqrt
from pathlib import Path
import tomllib

CASE = Path("validation/cases/l10-manufactured-vortex/case.toml")
REFERENCE = Path("validation/reports/gates/r0/manufactured/results.json")


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def add(*terms):
    result = {}
    for term in terms:
        for mode, coefficient in term.items():
            result[mode] = result.get(mode, 0) + coefficient
    return {mode: coefficient for mode, coefficient in result.items() if coefficient}


def scale(poly, factor):
    return {mode: factor * coefficient for mode, coefficient in poly.items()}


def multiply(left, right):
    terms = []
    for (i, j), a in left.items():
        for (k, l), b in right.items():
            terms.append({(i + k, j + l): a * b})
    return add(*terms)


def derivative(poly, axis):
    # X = k*x and Y = 2*k*y. Both operators below omit the common factor k.
    return {mode: 1j * mode[axis] * (axis + 1) * a for mode, a in poly.items()}


def normal_trace(poly, axis, upper):
    # At the upper x wall, X = pi. At either y wall Y is zero modulo 2*pi.
    terms = []
    for mode, coefficient in poly.items():
        if upper and axis == 0 and mode[0] % 2:
            coefficient = -coefficient
        terms.append({(0, mode[1 - axis]): coefficient})
    return add(*terms)


def point_value(poly, x_phase, y_phase):
    return sum(a * complex(cos(i*x_phase + j*y_phase), sin(i*x_phase + j*y_phase))
               for (i, j), a in poly.items()).real


def residual(u, v, bed, include_mixed=True):
    # Normalize velocity by U and bed by U**2/g. Depth is constant, so the
    # pressure gradient vanishes and the depth factor cancels in each equation.
    mixed = multiply(u, v) if include_mixed else {}
    return (
        add(derivative(u, 0), derivative(v, 1)),
        add(derivative(multiply(u, u), 0), derivative(mixed, 1), derivative(bed, 0)),
        add(derivative(mixed, 0), derivative(multiply(v, v), 1), derivative(bed, 1)),
    )


def check_fourier_balance():
    # These are the sine and cosine coefficients of exp(i*(m*X+n*Y)).
    # Products, derivatives and additions here use only exactly representable
    # Gaussian dyadics, so the vanishing polynomials are exact.
    sx, cx = {(1, 0): -0.5j, (-1, 0): 0.5j}, {(1, 0): 0.5, (-1, 0): 0.5}
    sy, cy = {(0, 1): -0.5j, (0, -1): 0.5j}, {(0, 1): 0.5, (0, -1): 0.5}
    u = multiply(sx, cy)
    v = scale(multiply(cx, sy), -0.5)
    bed = scale(add(multiply(sx, sx), scale(multiply(sy, sy), 0.25)), -0.5)
    faults = {
        "flat_bed": (residual(u, v, {}), (1, 2)),
        "reversed_bed": (residual(u, v, scale(bed, -1)), (1, 2)),
        "omitted_mixed_flux": (residual(u, v, bed, include_mixed=False), (1, 2)),
        "reversed_transverse_velocity": (residual(u, scale(v, -1), bed), (0,)),
    }
    controls = {}
    for name, (equations, expected) in faults.items():
        require(all(equations[i] for i in expected), f"{name} vanished as a polynomial")
        witness = [point_value(poly, pi/6, pi/6) for poly in equations]
        require(all(abs(witness[i]) > 0.01 for i in expected), f"{name} witness vanished")
        controls[name] = [float(f"{a:.12g}") for a in witness]
    shifted_u = {mode: a * (1j ** mode[0]) for mode, a in u.items()}
    leak = point_value(normal_trace(shifted_u, 0, False), 0, 0)
    require(leak == 1, "phase-shifted vortex admitted")

    require(residual(u, v, bed) == ({}, {}, {}), "nonzero conservative residual")
    for axis, velocity in enumerate((u, v)):
        for upper in (False, True):
            require(not normal_trace(velocity, axis, upper), "nonzero normal wall discharge")
    return {
        "conservative_residuals": [0, 0, 0],
        "normal_wall_discharges": [0, 0, 0, 0],
        "normalized_residuals_at_L_over_6_L_over_12": controls,
        "normalized_wall_leak_after_x_phase_shift_pi_over_2": leak,
    }


def edge_integral(index, phase_step):
    a, b = index * phase_step, (index + 1) * phase_step
    return (cos(a) - cos(b)) / phase_step, (sin(b) - sin(a)) / phase_step


def check_projection(setup, samples):
    require(setup["boundaries"] == "wall" and setup["friction"] == "none", "boundary or source")
    require(setup["bed_sampling"] == "cell-center", "incorrect bed projection")
    depth, gravity = setup["depth_m"], setup["gravity_m_s2"]
    froude = setup["peak_froude"]
    require(depth > setup["dry_depth_threshold_m"] > 0 and 0 < froude < 1, "reference regime")
    speed = froude * sqrt(gravity * depth)
    rows = []
    for n, sample in zip(setup["cells_per_side"], samples, strict=True):
        require(n == sample["N"], "sample grid mismatch")
        a, b = pi / n, 2 * pi / n
        factor = sin(a/2)/(a/2) * sin(b/2)/(b/2)
        center_control = depth*speed*sin(a/2)*cos(b/2)
        center_error = abs(center_control * factor - center_control)
        require(center_error > 1e-6, "point sample admitted")
        for i in range(n):
            sx, cx = edge_integral(i, a)
            x = (i + 0.5) * a
            for j in range(n):
                sy, cy = edge_integral(j, b)
                y = (j + 0.5) * b
                require(isclose(sx*cy, sin(x)*cos(y)*factor, rel_tol=0, abs_tol=2e-14), "x mean mismatch")
                require(isclose(cx*sy, cos(x)*sin(y)*factor, rel_tol=0, abs_tol=2e-14), "y mean mismatch")
        sx, cx = edge_integral(0, a)
        sy, cy = edge_integral(0, b)
        bed = -((speed*sin(a/2))**2 + (speed/2*sin(b/2))**2)/(2*gravity)
        first = [depth, depth*speed*sx*cy, -depth*speed/2*cx*sy, bed]
        for observed, archived in zip(first, sample["cell_0_0_h_qx_qy_z_SI"], strict=True):
            require(isclose(observed, float(archived), rel_tol=1e-12), "archived first cell mismatch")
        require(isclose(factor, float(sample["mean_over_center_discharge"]), rel_tol=1e-14), "sinc factor")
        rows.append({
            "N": n,
            "checked_cell_means": n*n,
            "first_cell_h_qx_qy_z_SI": [float(f"{a:.12g}") for a in first],
            "first_cell_qx_error_using_center_sample": float(f"{center_error:.8g}"),
        })
    return rows


def main():
    case = tomllib.loads(CASE.read_text())
    setup = case["setup"]
    reference_bytes = REFERENCE.read_bytes()
    reference = json.loads(reference_bytes)
    result = {
        "case": case["id"],
        "setup_sha256": sha256(json.dumps(setup, sort_keys=True).encode()).hexdigest(),
        "archived_reference_result_sha256": sha256(reference_bytes).hexdigest(),
        "balance": check_fourier_balance(),
        "projection": check_projection(setup, reference["samples"]),
    }
    print(json.dumps(result, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

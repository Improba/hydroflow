"""Analytical checks only. Run at the repository root with the pinned SymPy."""

import hashlib
import json
from pathlib import Path
import tomllib

import sympy as sp

CASE = Path("validation/cases/l10-manufactured-vortex/case.toml")
x, y, t = sp.symbols("x y t", real=True)


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def residual(h, qx, qy, z, g, *, mixed=True):
    """Conservative shallow-water residual for a fixed bed without friction."""
    pressure = g * h**2 / 2
    shear = qx * qy / h if mixed else 0
    return (
        sp.diff(h, t) + sp.diff(qx, x) + sp.diff(qy, y),
        sp.diff(qx, t) + sp.diff(qx**2 / h + pressure, x) + sp.diff(shear, y) + g * h * sp.diff(z, x),
        sp.diff(qy, t) + sp.diff(qy**2 / h + pressure, y) + sp.diff(shear, x) + g * h * sp.diff(z, y),
    )


def vortex(h, g, k, speed):
    """Manufacture the fields from two harmonics."""
    a, b = sp.sin(k * x), sp.sin(2 * k * y)
    qx = h * speed * a * sp.cos(2 * k * y)
    qy = -h * speed / 2 * sp.cos(k * x) * b
    z = -speed**2 * (a**2 + b**2 / 4) / (2 * g)
    return h, qx, qy, z


def walls(qx, qy, side):
    return [q.subs(axis, value) for q, axis in [(qx, x), (qy, y)] for value in (0, side)]


def mean_factor(k, width):
    a = k * width / 2
    return sp.sin(a) * sp.sin(2 * a) / (2 * a**2)


def check_projection(k):
    # Separable modes on a square. Check each sine and cosine factor by direct integration.
    d = sp.Symbol("d", positive=True)
    s = sp.Symbol("s", real=True)
    factors = []
    for frequency in [k, 2 * k]:
        angle = frequency * d / 2
        factors.append(sp.sin(angle) / angle)
        for mode in [sp.sin, sp.cos]:
            f = mode(frequency * s)
            avg = sp.integrate(f, (s, x - d / 2, x + d / 2)) / d
            require(sp.trigsimp(avg - f.subs(s, x) * factors[-1]) == 0, "wrong cell mean")
    require(sp.simplify(sp.prod(factors) - mean_factor(k, d)) == 0, "wrong 2D factor")


def check_identities():
    h, g, k, speed = sp.symbols("H g k U", positive=True)
    _, qx, qy, z = vortex(h, g, k, speed)
    side = sp.pi / k
    point = {x: side / 6, y: side / 12}

    # Each altered input must fail exactly, at a point with active transport in both axes.
    altered = {
        "flat_bed": residual(h, qx, qy, 0, g),
        "reversed_bed": residual(h, qx, qy, -z, g),
        "missing_mixed_flux": residual(h, qx, qy, z, g, mixed=False),
        "reversed_qy": residual(h, qx, -qy, z, g),
    }
    witnesses = {}
    for name, vector in altered.items():
        values = [sp.simplify(r.subs(point)) for r in vector]
        failures = values[:1] if name == "reversed_qy" else values[1:]
        require(all(v.is_zero is False for v in failures), name)
        witnesses[name] = list(map(str, values))

    shift = {x: x + side / 6}
    bad_walls = walls(qx.subs(shift), qy.subs(shift), side)
    leak = sp.simplify(bad_walls[0].subs(y, 0))
    require(leak.is_zero is False, "shifted vortex admitted")
    require(mean_factor(k, side / 16) < 1, "center sample admitted as a mean")

    equations = [sp.trigsimp(r) for r in residual(h, qx, qy, z, g)]
    boundary = walls(qx, qy, side)
    require(equations == [0] * 3 and boundary == [0] * 4, "invalid reference")
    check_projection(k)
    return {
        "altered_residuals_at_L_over_6_L_over_12": witnesses,
        "shifted_qx_at_origin": str(leak),
        "conservative_residuals": list(map(str, equations)),
        "wall_normal_discharges": list(map(str, boundary)),
        "projection": "both harmonics integrated exactly",
    }


def samples(case):
    setup = case["setup"]
    require(setup["boundaries"] == "wall" and setup["friction"] == "none", "wrong model")
    require(setup["bed_sampling"] == "cell-center", "wrong bed sampling")
    require(setup["depth_m"] > setup["dry_depth_threshold_m"] > 0, "inactive depth")
    require(0 < setup["peak_froude"] < 1, "not subcritical")
    require(0 < setup["cfl"] < 1 and setup["final_time_s"] > 0, "time settings")
    grids = setup["cells_per_side"]
    require(all(m["grids"] == grids for m in case["metric"]), "grid mismatch")
    h, g, side, froude = (sp.Rational(str(setup[key])) for key in
                          ["depth_m", "gravity_m_s2", "side_m", "peak_froude"])
    k = sp.pi / side
    _, qx, qy, z = vortex(h, g, k, froude * sp.sqrt(g * h))
    result = []
    for n in grids:
        d = side / n
        factor = mean_factor(k, d)
        center = {x: d / 2, y: d / 2}
        values = [h, qx * factor, qy * factor, z]
        result.append({
            "N": n,
            "cell_0_0_h_qx_qy_z_SI": [str(v.subs(center).evalf(18)) for v in values],
            "mean_over_center_discharge": str(factor.evalf(18)),
        })
    return result


if __name__ == "__main__":
    raw = CASE.read_bytes()
    case = tomllib.loads(raw.decode())
    reference, = case["reference"]["files"]
    require(Path(reference["path"]).resolve() == Path(__file__).resolve(), "wrong reference")
    digest = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    require(digest == reference["sha256"], "reference digest mismatch")
    print(json.dumps({
        "sympy": sp.__version__,
        "case_sha256": hashlib.sha256(raw).hexdigest(),
        "reference_sha256": digest,
        "identities": check_identities(),
        "samples": samples(case),
    }, indent=2))

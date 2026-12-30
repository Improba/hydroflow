#!/usr/bin/env python3
"""Independent linear Euler reference for technical U2 verification.

Source: Ellingsen and Brevik, arXiv:1311.1073v2, section 3, equations 19-27,
https://arxiv.org/pdf/1311.1073v2. Consulted directly, without candidate code.
Only two-dimensional, inviscid, constant-vorticity gravity waves are covered.
Use g=H=1, U(z)=s*(z+1/2), -1<=z<=0, and exp(i*(k*x-omega*t)).
Eulerian pressure means the perturbation at the fixed bed, excluding the
background hydrostatic pressure. Set eta=1 solely to normalize amplitudes.

Independent derivation, recorded before reading the verification protocol:
Let q=omega-k*s/2. With zero perturbation vorticity and impermeable bed,
w=-i*q*sinh(k*(z+1))/sinh(k) and u=q*cosh(k*(z+1))/sinh(k).
The surface condition p(0)/rho=1 and horizontal Euler imply
q*q+s*tanh(k)*q-k*tanh(k)=0. Choose its positive intrinsic root, then
omega=k*s/2+q. Horizontal Euler gives the pressure profile
p(z)/rho=q*((omega-k*U(z))*cosh(k*(z+1))+s*sinh(k*(z+1)))/(k*sinh(k)).
Thus B=p(-1)/(rho*g*eta)=q*(omega+k*s/2)/(k*sinh(k)).
The lab-frame phase must also be positive to label this branch right-going.

The checker does not reuse this pressure expression. Vertical Euler gives
dp/dz=(omega-k*U(z))*q*sinh(k*(z+1))/sinh(k). Integrate down from p(0)=1
and compare the resulting bed gain with the supplied B. Also integrate upward
from B, then check horizontal Euler and the surface pressure.
This detects independently a wrong omega or bed gain. Continuity and both
kinematic boundaries are checked on the reconstructed velocity amplitudes.
Balance cancellations use abs(sum(terms))/max(1,sum(abs(terms))). Boundary
and bed-gain residuals are absolute. The dispersion polynomial is also checked.
Composite Simpson quadrature uses n=2048 equal subintervals. For gradient f,
f''''=q*k**4*((omega-k*U)*sinh(k*(z+1))-4*s*cosh(k*(z+1)))/sinh(k).
On [-1,0], |f''''| <= |q|*k**4*(|omega|+|k*s|/2+4*|s|/tanh(k)).
The absolute integral truncation error is bounded by L**5*max|f''''|/(180*n**4),
where L<=1. Report the full-depth bound and require it below the residual cutoff.
This bounds truncation only; the separate numerical cutoff also allows roundoff.
"""

import argparse
import hashlib
import json
import math
from pathlib import Path
import sys
import tomllib


def reference(k, s):
    """Return lab frequency and Eulerian bed pressure transfer for g=H=1."""
    if not math.isfinite(k) or not math.isfinite(s) or not 0.0 < k <= 20.0:
        raise ValueError("Reference requires finite s and 0 < k <= 20")
    tangent = math.tanh(k)
    half = 0.5 * s * tangent
    radical = math.sqrt(k * tangent + half * half)
    q = k * tangent / (radical + half) if half >= 0.0 else radical - half
    omega = k * s / 2.0 + q
    if omega <= 0.0:
        raise ValueError("Positive intrinsic branch is not right-going in the laboratory frame")
    return omega, q * (omega + k * s / 2.0) / (k * math.sinh(k))


def integrated_pressure(k, s, omega, initial_pressure, z, anchor=-1.0):
    """Integrate vertical Euler from either boundary without analytic transfer."""
    if z == anchor:
        return initial_pressure
    n = 2048
    step = (z - anchor) / n
    q = omega - k * s / 2.0

    def gradient(y):
        intrinsic = omega - k * s * (y + 0.5)
        return intrinsic * q * math.sinh(k * (y + 1.0)) / math.sinh(k)

    terms = [gradient(anchor), gradient(z)]
    terms.extend((4 if j % 2 else 2) * gradient(anchor + j * step) for j in range(1, n))
    return initial_pressure + step * math.fsum(terms) / 3.0


def quadrature_bound(k, s, omega):
    """Full-depth composite Simpson truncation bound; excludes roundoff."""
    q = omega - k * s / 2.0
    derivative_bound = abs(q) * k**4 * (abs(omega) + abs(k * s) / 2.0
                                      + 4.0 * abs(s) / math.tanh(k))
    return derivative_bound / (180.0 * 2048**4)


def balance_residual(*terms):
    return abs(math.fsum(terms)) / max(1.0, math.fsum(map(abs, terms)))


def residuals(k, s, omega, bed_gain):
    """Test independently supplied outputs against integrated linear Euler."""
    q = omega - k * s / 2.0
    horizontal = []
    continuity = []
    for j in range(17):
        z = -1.0 + j / 16.0
        sine = math.sinh(k * (z + 1.0)) / math.sinh(k)
        cosine = math.cosh(k * (z + 1.0)) / math.sinh(k)
        u, v = q * cosine, q * sine  # w=-i*v
        intrinsic = omega - k * s * (z + 0.5)
        pressure = integrated_pressure(k, s, omega, bed_gain, z)
        terms = (intrinsic * u, s * v, k * pressure)
        horizontal.append(balance_residual(-terms[0], -terms[1], terms[2]))
        derivative_v = q * k * cosine
        continuity.append(balance_residual(k * u, -derivative_v))
    surface_pressure = integrated_pressure(k, s, omega, bed_gain, 0.0)
    bed_pressure = integrated_pressure(k, s, omega, 1.0, -1.0, anchor=0.0)
    result = {
        "horizontal_euler": max(horizontal),
        "surface_pressure_from_vertical_euler": abs(surface_pressure - 1.0),
        "bed_gain_from_surface_vertical_euler": abs(bed_pressure - bed_gain),
        "dispersion": balance_residual(q * q, s * math.tanh(k) * q, -k * math.tanh(k)),
        "continuity": max(continuity),
        "bed_normal_velocity": abs(q * math.sinh(0.0)),
        "surface_kinematic": abs(q * math.sinh(k) / math.sinh(k) - q),
    }
    result["maximum"] = max(result.values())
    return result


def assess(k, s, omega, bed_gain, protocol):
    exact_omega, exact_gain = reference(k, s)
    phase_error = abs(omega - exact_omega) * protocol["time_pi"] / 2.0
    pressure_error = abs(bed_gain - exact_gain)
    residual = residuals(k, s, omega, bed_gain)
    phase_pass = phase_error <= protocol["phase_limit_cycles"]
    pressure_pass = pressure_error <= protocol["pressure_limit"]
    euler_pass = residual["maximum"] <= protocol["residual_limit"]
    return {
        "k": k, "s": s, "omega": omega, "bed_gain": bed_gain,
        "phase_error_cycles": phase_error, "bed_gain_absolute_error": pressure_error,
        "phase_pass": phase_pass, "pressure_pass": pressure_pass, "euler_pass": euler_pass,
        "accepted": phase_pass and pressure_pass and euler_pass,
        "simpson_absolute_error_bound": quadrature_bound(k, s, omega),
        "residuals": residual,
    }


def negative_control(name, protocol):
    k, s = 1.0, -0.5 if name == "erase-sign" else 0.0
    omega, gain = reference(k, s)
    if name == "erase-sign":
        omega, gain = reference(k, abs(s))
    elif name == "hydrostatic":
        gain = 1.0
    elif name == "shared-bias":
        omega += protocol["bias_omega"]
    else:
        raise ValueError("Unknown negative control")
    result = assess(k, s, omega, gain, protocol)
    result["control"] = name
    required_check = "pressure_pass" if name == "hydrostatic" else "phase_pass"
    result["required_physical_check"] = required_check
    result["expected_failure_observed"] = not result[required_check] and not result["euler_pass"]
    if name == "hydrostatic":
        result["expected_failure_observed"] &= result["phase_pass"]
    if name == "shared-bias":
        # Both hypothetical levels report the same biased frequency and bed gain.
        # Agreement is deliberately exact and provides no independent error evidence.
        result["coarse"] = {"omega": omega, "bed_gain": gain}
        fine_omega, fine_gain = reference(k, s)
        result["fine"] = {"omega": fine_omega + protocol["bias_omega"], "bed_gain": fine_gain}
        phase_gap = abs(result["coarse"]["omega"] - result["fine"]["omega"]) * protocol["time_pi"] / 2.0
        gain_gap = abs(result["coarse"]["bed_gain"] - result["fine"]["bed_gain"])
        result["interlevel_phase_difference_cycles"] = phase_gap
        result["interlevel_bed_gain_difference"] = gain_gap
        result["agreement_only_would_accept"] = (phase_gap <= protocol["phase_limit_cycles"]
                                                 and gain_gap <= protocol["pressure_limit"])
        result["expected_failure_observed"] &= (result["pressure_pass"]
                                                and result["coarse"] == result["fine"]
                                                and phase_gap == 0.0 and gain_gap == 0.0
                                                and result["agreement_only_would_accept"]
                                                and abs(result["phase_error_cycles"] - 0.25)
                                                <= protocol["residual_limit"])
    return result


def load_protocol(path):
    raw = path.read_bytes()
    protocol = tomllib.loads(raw.decode("utf-8"))
    if protocol["version"] != 1 or protocol["g"] != 1.0 or protocol["h"] != 1.0:
        raise ValueError("Only protocol version 1 with g=H=1 is supported")
    for key in ("time_pi", "phase_limit_cycles", "pressure_limit", "residual_limit", "bias_omega"):
        if not math.isfinite(protocol[key]) or protocol[key] <= 0.0:
            raise ValueError("Protocol limits, time and bias must be finite and positive")
    pairs = []
    for suite, expected_count in (("development", 9), ("reserved", 6)):
        if not protocol[suite]["k"] or not protocol[suite]["s"]:
            raise ValueError("Reference suite cannot be empty")
        suite_pairs = [(k, s) for k in protocol[suite]["k"] for s in protocol[suite]["s"]]
        if len(suite_pairs) != expected_count:
            raise ValueError("Frozen suites require nine development and six reserved pairs")
        pairs.extend(suite_pairs)
    if len(pairs) != 15 or len(set(pairs)) != 15:
        raise ValueError("Frozen reference requires fifteen distinct (k, s) pairs")
    return protocol, hashlib.sha256(raw).hexdigest()


def report(protocol, digest, control):
    output = {
        "schema_version": 1,
        "scope": "Independent analytic reference and integrated linear Euler residuals; no candidate",
        "source": "https://arxiv.org/pdf/1311.1073v2, section 3, equations 19-27",
        "baseline_commit": protocol["baseline_commit"],
        "input_sha256": digest,
        "generator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "normalization": {"g": 1.0, "h": 1.0, "eta_amplitude": 1.0},
        "sampling": {"vertical_points": 17, "simpson_subintervals_per_integral": 2048},
        "residual_scaling": {
            "horizontal_euler_continuity_dispersion": "abs(sum(terms))/max(1,sum(abs(terms)))",
            "bed_gain_and_boundary_conditions": "absolute",
            "maximum": "maximum of the individually scaled residuals",
        },
        "limits": {key: protocol[key] for key in
                   ("time_pi", "phase_limit_cycles", "pressure_limit", "residual_limit", "bias_omega")},
    }
    if control:
        output["negative_control"] = negative_control(control, protocol)
        output["accepted"] = output["negative_control"]["accepted"]
        return output

    # Evaluate adverse controls first, then the correct signed references.
    controls = [negative_control(name, protocol) for name in ("erase-sign", "hydrostatic", "shared-bias")]
    cases = []
    for suite in ("development", "reserved"):
        for k in protocol[suite]["k"]:
            for s in protocol[suite]["s"]:
                omega, gain = reference(k, s)
                cases.append({"suite": suite, "k": k, "s": s, "omega": omega, "bed_gain": gain,
                              "simpson_absolute_error_bound": quadrature_bound(k, s, omega),
                              "residuals": residuals(k, s, omega, gain)})
    zero_shear_errors = []
    for case in cases:
        if case["s"] == 0.0:
            k = case["k"]
            zero_shear_errors.extend((abs(case["omega"] - math.sqrt(k * math.tanh(k))),
                                      abs(case["bed_gain"] - 1.0 / math.cosh(k))))
    zero_shear_maximum = max(zero_shear_errors)
    residual_maximum = max(case["residuals"]["maximum"] for case in cases)
    bound_maximum = max(item["simpson_absolute_error_bound"] for item in cases + controls)
    output.update({
        "negative_controls": controls,
        "cases": cases,
        "zero_shear_limit_maximum_absolute_error": zero_shear_maximum,
        "maximum_reference_residual": residual_maximum,
        "maximum_simpson_absolute_error_bound_including_controls": bound_maximum,
        "distinct_case_count": len({(case["k"], case["s"]) for case in cases}),
        "accepted": (all(item["expected_failure_observed"] for item in controls)
                     and residual_maximum <= protocol["residual_limit"]
                     and bound_maximum <= protocol["residual_limit"]
                     and zero_shear_maximum <= protocol["residual_limit"]),
    })
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    default_protocol = Path(__file__).resolve().parents[2] / "validation/references/vertical-modes.toml"
    parser.add_argument("--protocol", type=Path, default=default_protocol)
    parser.add_argument("--control", choices=("erase-sign", "hydrostatic", "shared-bias"),
                        help="Emit a deliberately invalid result and exit nonzero when rejected")
    args = parser.parse_args()
    try:
        protocol, digest = load_protocol(args.protocol)
        output = report(protocol, digest, args.control)
    except (ValueError, KeyError, TypeError, OSError, OverflowError) as error:
        print(json.dumps({"accepted": False, "error": str(error)}, sort_keys=True, allow_nan=False))
        return 2
    print(json.dumps(output, indent=2, sort_keys=True, allow_nan=False))
    return 0 if output["accepted"] else 1


if __name__ == "__main__":
    sys.exit(main())

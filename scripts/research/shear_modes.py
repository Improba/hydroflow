"""Linear right-going shear-wave reference. Run with python3 -I -B.

Ellingsen & Brevik, section 3, equations (19)-(25), https://arxiv.org/pdf/1311.1073
Use exp(i*(kx-omega*t)), unit elevation amplitude and g=H=k=1. The perturbation
potential is A*cosh(z+1). The kinematic condition gives A=-i*(omega-U(0))/sinh(1).
Combining it with surface pressure gives sigma**2+s*tanh(1)*sigma=tanh(1),
where sigma=omega-U(0). The positive intrinsic root travels right in all three cases.
All pressure values are Eulerian perturbations divided by rho*g*eta_hat.
"""

import argparse
import json
import math
import sys


HORIZON = 8 * math.pi
REQUEST_CYCLES = 1 / 8
PANELS = 2048
# Composite Simpson error on the unit interval <= max|f''''| / (180 * PANELS**4).
# For these modes f=(omega-U(z))*sigma*sinh(z+1)/sinh(1), so |f''''| < 8,
# including the sign-erased trial. Allow 64 binary64 epsilons for O(1)
# arithmetic and libm evaluations with correctly rounded or near-rounded results.
NUMERIC_TOL = 8 / (180 * PANELS**4) + 64 * sys.float_info.epsilon


def frequency(shear):
    tangent = math.tanh(1)
    shift = shear * tangent / 2
    return shear / 2 - shift + math.sqrt(tangent + shift**2)


def vertical_pressure_drop(shear, omega, sigma):
    """Integrate p_z = i*(omega-U)*w from bed to surface with real p amplitudes."""
    def sample(index):
        above_bed = index / PANELS
        local_current = shear * (above_bed - 0.5)
        return (omega - local_current) * sigma * math.sinh(above_bed) / math.sinh(1)

    interior = math.fsum((4 if j % 2 else 2) * sample(j) for j in range(1, PANELS))
    return (sample(0) + interior + sample(PANELS)) / (3 * PANELS)


def inspect_mode(shear, erase_sign):
    omega = frequency(abs(shear) if erase_sign else shear)
    sigma = omega - shear / 2
    # From the vertical eigenfunction and the surface kinematic condition:
    # u = b*cosh(z+1), w = -i*b*sinh(z+1). Thus w(-1)=0 identically.
    b = sigma / math.sinh(1)
    # Horizontal Euler momentum at each boundary: p=(omega-U)*u+i*s*w.
    surface_pressure = sigma * b * math.cosh(1) + shear * b * math.sinh(1)
    bed_pressure = (omega + shear / 2) * b
    # Independently anchor pressure at the free surface (p=1) and integrate
    # vertical momentum down to the bed. The displaced-surface pressure is atmospheric.
    bed_from_surface = 1 - vertical_pressure_drop(shear, omega, sigma)
    residuals = {
        "surface_dynamic": surface_pressure - 1,
        "bed_pressure_transfer": bed_pressure - bed_from_surface,
    }
    if shear == 0:
        residuals["still_water_bed_transfer"] = bed_pressure - 1 / math.cosh(1)
    return {
        "s": shear,
        "omega": omega,
        "unwrapped_cycles": omega * HORIZON / math.tau,
        "bed_pressure_transfer": bed_pressure,
        "residuals": residuals,
        "verified": all(abs(value) <= NUMERIC_TOL for value in residuals.values()),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--erase-sign", action="store_true", help="fail on the sign-erased frequency")
    args = parser.parse_args()
    control = inspect_mode(-0.5, True)
    failures = []
    output = {"numerical_tolerance": NUMERIC_TOL, "erased_negative_mode": control}
    if control["verified"]:
        failures.append("Negative control unexpectedly passed")
    elif args.erase_sign:
        failures.append("Erased sign violates the signed Euler pressure conditions")
    else:
        modes = [inspect_mode(shear, False) for shear in (-0.5, 0.0, 0.5)]
        gap = abs(modes[-1]["unwrapped_cycles"] - modes[0]["unwrapped_cycles"])
        # Both signed profiles integrate to q=0 and integral(U**2 dz)=s**2/12.
        # Triangle inequality: for any common prediction, max(error+,error-) >= gap/2.
        output.update(
            modes=modes,
            signed_pair_common_base={"depth": 1, "discharge": 0, "integrated_speed_squared": 0.5**2 / 12},
            horizon=HORIZON,
            requested_cycles=REQUEST_CYCLES,
            gap_cycles=gap,
            common_prediction_minimax_cycles=gap / 2,
            common_prediction_meets_both=(gap / 2 <= REQUEST_CYCLES),
        )
        if not all(mode["verified"] for mode in modes):
            failures.append("Signed or still-water mode violates the Euler checks")
        if gap / 2 <= REQUEST_CYCLES:
            failures.append("Signed pair does not establish the requested phase obstruction")
    output["failures"] = failures
    print(json.dumps(output, sort_keys=True, separators=(",", ":"), allow_nan=False))
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())

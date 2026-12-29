"""Cross-check every L04 step against the scalar implicit Manning recurrence."""

import argparse
import json
from pathlib import Path

import numpy as np

from replay import case, centers, digest, strip, two


def measure(s, ratio, dx, axis, variant):
    h, g, n, slope = (s[k] for k in ("normal_depth_m", "gravity_m_s2", "manning_n", "bed_slope"))
    nx = s["cells_along"]
    normal = h**(2/3) * np.sqrt(slope) / n
    acceleration = g * slope
    speed = last_time = 0.
    h_error = u_error = transverse_error = 0.
    cfl_dt_bound = s["cfl"] * dx / (2 * np.sqrt(g * h))
    rate = acceleration / normal
    contraction = np.exp(-s["final_time_s"] * np.log1p(rate * cfl_dt_bound) / cfl_dt_bound)
    comp = 1 if axis == "x" else 2

    def compare(time, state):
        nonlocal last_time, speed, h_error, u_error, transverse_error
        dt = time - last_time
        forcing = speed + dt * acceleration
        # The positive root of v + (g S dt / u_n**2) * v**2 = forcing.
        speed = 2 * forcing / (1 + np.sqrt(1 + 4 * dt * acceleration / normal**2 * forcing))
        last_time = time
        h_error = max(h_error, float(np.max(abs(state[0] / h - 1.))))
        u_error = max(u_error, float(np.max(abs(state[comp] / state[0] - speed))) / normal)
        transverse_error = max(transverse_error, float(np.max(abs(state[3 - comp] / state[0]))) / normal)

    simulate = two.simuler

    def observed(*args, **kwargs):
        return simulate(*args, **kwargs, observer=compare)

    two.simuler = observed
    try:
        _, summary = strip(s, axis, np.full(nx, h), np.zeros(nx), -slope * centers(nx, dx), dx,
                           variant=variant, fall=slope*nx*dx, friction=n)
    finally:
        two.simuler = simulate
    return {**summary, "variant": variant, "bed_step_to_depth": ratio,
            "max_step_relative_depth_error": h_error, "max_step_relative_velocity_error": u_error,
            "max_step_relative_transverse_velocity": transverse_error,
            "scalar_final_deviation": abs(speed / normal - 1.),
            "scalar_final_deviation_bound": contraction}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    s = case("l04")["setup"]
    ratios = zip(s["step_ratios_r"], s["cell_size_m"], strict=True)
    rows = [measure(s, r, dx, axis, variant) for r, dx in ratios
            for axis in s["directions"] for variant in ("nominal", "audusse")]
    data = {"sha256": {p.name: digest(p) for p in (Path(__file__), Path(__file__).with_name("replay.py"))},
            "setup": s, "rows": rows}
    args.output.write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()

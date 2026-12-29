"""Measure the uniform Manning sheet with the qualified TELEMAC installation."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tomllib

import numpy as np
from data_manip.formats.selafin import Selafin
from strip_grid import DEPTH, U, V, digest, grid, project, write_selafin


def simulate(folder, setup, axis, reference, pad, frame_interval):
    folder.mkdir()
    nx, ny, dx = setup["cells_along"], setup["rows_across"], setup["cell_size_m"]
    total = nx + 2 * pad
    s, x, y, triangles, boundary = grid(total, ny, dx, axis)
    zero = np.zeros_like(s)
    h = np.full_like(s, setup["depth_m"])
    speed = np.full_like(s, setup["initial_discharge_m2_s"] / setup["depth_m"])
    u, v = (speed, zero) if axis == "x" else (zero, speed)
    write_selafin(folder / "grid.slf", x, y, triangles, boundary, [("BOTTOM", "M", zero)])
    write_selafin(folder / "initial.slf", x, y, triangles, boundary,
                  [(U, "M/S", u), (V, "M/S", v), (DEPTH, "M", h)])
    with (folder / "boundaries.cli").open("x") as stream:
        for index, node in enumerate(boundary, start=1):
            flags = "4 4 4" if s[node] in (0, total * dx) else "2 2 2"
            stream.write(f"{flags} 0.0 0.0 0.0 0.0 2 0.0 0.0 0.0 {node + 1} {index}\n")
    (folder / "strip.cas").write_text(f"""TITLE = 'HydroFlow frictional decay {axis}'
GEOMETRY FILE = 'grid.slf'
GEOMETRY FILE FORMAT = 'SERAFIND'
BOUNDARY CONDITIONS FILE = 'boundaries.cli'
RESULTS FILE = 'result.slf'
RESULTS FILE FORMAT = 'SERAFIND'
INITIAL TIME SET TO ZERO = YES
PREVIOUS COMPUTATION FILE = 'initial.slf'
PREVIOUS COMPUTATION FILE FORMAT = 'SERAFIND'
EQUATIONS = 'SAINT-VENANT FV'
FINITE VOLUME SCHEME = 5
FINITE VOLUME SCHEME SPACE ORDER = 1
FINITE VOLUME SCHEME TIME ORDER = 1
GRAVITY ACCELERATION = {setup['gravity_m_s2']}
LAW OF BOTTOM FRICTION = 4
FRICTION COEFFICIENT = {setup['manning_n']}
LAW OF FRICTION ON LATERAL BOUNDARIES = 0
TIDAL FLATS = YES
DIFFUSION OF VELOCITY = NO
VELOCITY DIFFUSIVITY = 0.0
VARIABLE TIME-STEP = YES
DESIRED COURANT NUMBER = {setup['cfl']}
TIME STEP = {frame_interval}
DURATION = {setup['final_time_s']}
ADAPTATION OF TIME STEP TO GRAPHIC PRINTOUTS = NO
GRAPHIC PRINTOUT PERIOD = 1
LISTING PRINTOUT PERIOD = 1
VARIABLES FOR GRAPHIC PRINTOUTS = 'U,V,H'
MASS-BALANCE = YES
""", encoding="ascii")
    with (folder / "solver.log").open("x") as log:
        subprocess.run(["telemac2d.py", "strip.cas"], cwd=folder, stdout=log,
                       stderr=subprocess.STDOUT, check=True, timeout=600)
    log = (folder / "solver.log").read_text()
    for marker in ("HLLC SCHEME", "FIRST ORDRE IN SPACE", "DOUBLE PRECISION FORMAT",
                   "2 LIQUID BOUNDARIES", "CORRECT END OF RUN"):
        if marker not in log:
            raise ValueError(f"Missing solver diagnostic: {marker}")
    data = Selafin(str(folder / "result.slf"))
    if not all(np.array_equal(a, b) for a, b in ((triangles, data.ikle2), (x, data.meshx), (y, data.meshy))):
        raise ValueError("Unexpected output mesh")
    names = [name.strip() for name in data.varnames]
    fields = [names.index(name) for name in (DEPTH, U, V)]
    times = data.tags["times"]
    if times[0] != 0 or abs(times[-1] - setup["final_time_s"]) > 32 * np.spacing(setup["final_time_s"]):
        raise ValueError("Unexpected time interval")
    if np.any(np.diff(times) <= 0):
        raise ValueError("Non-increasing time")
    history = []
    for index, time in enumerate(times):
        hn, un, vn = data.get_variables_at(index, fields)
        if not np.all(np.isfinite([hn, un, vn])):
            raise ValueError("Non-finite output")
        if index == 0 and not all(np.array_equal(a, b) for a, b in ((hn, h), (un, u), (vn, v))):
            raise ValueError("Incorrect restart fields")
        long, transverse = (un, vn) if axis == "x" else (vn, un)
        hc_all, qc_all = project(hn, long, triangles, ny, total)
        hc, qc = hc_all[:, pad:pad + nx], qc_all[:, pad:pad + nx]
        trace_error = None
        if pad:
            observed = slice(pad - 1, pad + nx + 2)
            fields_on_strip = [a.reshape(ny + 1, total + 1)[:, observed] for a in (hn, long, transverse)]
            trace_error = [max(float(abs(a[:, 1] - a[:, 0]).max()),
                               float(abs(a[:, -1] - a[:, -2]).max())) for a in fields_on_strip]
            transverse = fields_on_strip[-1]
        history.append(dict(time_s=float(time), min_q=float(qc.min()), max_q=float(qc.max()),
                            max_trace_differences_h_u_v=trace_error,
                            max_depth_deviation_m=float(abs(hc - setup["depth_m"]).max()),
                            max_transverse_m_s=float(abs(transverse).max())))
    steps = int(re.findall(r"^\s*ITERATION\s+(\d+)", log, re.MULTILINE)[-1])
    if frame_interval < 1:
        expected = np.arange(steps + 1) * frame_interval
        if expected[-1] != setup["final_time_s"]:
            raise ValueError("Fixed-step audit requires the declared uniform timeline")
        missing = np.setdiff1d(expected, times)
        if len(missing):
            if list(missing) != [frame_interval] or list(times) != [0.0, *expected[2:]]:
                raise ValueError(f"Unexpected missing outputs: {missing}")
            # TELEMAC omits the first update in its full-run graphical output.
            # Repeat that identical first step with the output at its terminating time.
            first_setup = {**setup, "final_time_s": frame_interval}
            first = simulate(folder / "first", first_setup, axis, reference, pad, frame_interval)
            history.insert(1, first["last_frame"])
        elif not np.array_equal(times, expected):
            raise ValueError("Unexpected recorded timeline")
    summary = {}
    if frame_interval < 1:
        summary["audited_step_endpoints"] = len(history) - 1
        if len(missing):
            summary["supplementary_first_step_sha256"] = first["sha256"]
    if pad:
        summary["max_saved_trace_differences_h_longitudinal_transverse_velocity"] = [
            max(row["max_trace_differences_h_u_v"][i] for row in history) for i in range(3)]
    return {
        **summary,
        "saved_frames": len(times),
        "first_frame": history[0],
        "last_frame": history[-1],
        "max_saved_depth_deviation_m": max(row["max_depth_deviation_m"] for row in history),
        "max_saved_transverse_m_s": max(row["max_transverse_m_s"] for row in history),
        "max_saved_discharge_range": max(row["max_q"] - row["min_q"] for row in history),
        "solver_steps": steps,
        "max_relative_error": float((abs(qc - reference) / reference).max()),
        "sha256": {name: digest(folder / name) for name in
                   ("grid.slf", "boundaries.cli", "strip.cas", "initial.slf", "result.slf")},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--pad", type=int, default=0)
    parser.add_argument("--frame-interval", type=float, default=1.0)
    args = parser.parse_args()
    path = args.inputs / "case.toml"
    case = tomllib.loads(path.read_text())
    reference = case["reference"]["files"][0]
    csv = args.inputs / Path(reference["path"]).name
    if digest(csv) != reference["sha256"]:
        raise ValueError("Analytical reference hash mismatch")
    coords, _, q = np.loadtxt(csv, delimiter=",").T
    setup = case["setup"]
    if not np.array_equal(coords, (np.arange(setup["cells_along"]) + 0.5) * setup["cell_size_m"]):
        raise ValueError("Unexpected observation cell centres")
    results = {axis: simulate(args.output / axis, setup, axis, q, args.pad, args.frame_interval)
               for axis in setup["directions"]}
    report = {"padding_columns_at_each_end": args.pad, "axes": results, "reference": reference,
              "nominal_time_step_s": args.frame_interval, "script_sha256": digest(Path(__file__)),
              "grid_module_sha256": digest(args.inputs / "strip_grid.py"), "case_sha256": digest(path)}
    (args.output / "results.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()

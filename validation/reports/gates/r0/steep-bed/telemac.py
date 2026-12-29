"""Replay the Bernoulli strip at corpus grid spacing with the qualified TELEMAC image."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import sys
import tomllib

import numpy as np


def run(folder, setup, n, dx, axis, analytic, reconstruction):
    from data_manip.formats.selafin import Selafin
    from replay import DEPTH, U, V, digest, grid, project, write_selafin

    folder.mkdir()
    rows = setup["rows_across"]
    s, x, y, triangles, wall = grid(n, rows, dx, axis)
    zero = np.zeros_like(s)
    bed = -s * setup["bed_slope"]
    initial_h = zero + setup["inflow_depth_m"]
    longitudinal = zero + setup["inflow_velocity_m_s"]
    u, v = (longitudinal, zero) if axis == "x" else (zero, longitudinal)
    write_selafin(folder / "grid.slf", x, y, triangles, wall, [("BOTTOM", "M", bed)])
    write_selafin(folder / "initial.slf", x, y, triangles, wall,
                  [(U, "M/S", u), (V, "M/S", v), (DEPTH, "M", initial_h)])
    with (folder / "boundaries.cli").open("x") as stream:
        for index, node in enumerate(wall, start=1):
            column = node % (n + 1)
            if column == 0:
                code = f"5 6 6 {initial_h[node]:.17g} {u[node]:.17g} {v[node]:.17g}"
            elif column == n:
                code = "4 4 4 0.0 0.0 0.0"
            else:
                code = "2 2 2 0.0 0.0 0.0"
            stream.write(f"{code} 0.0 2 0.0 0.0 0.0 {node + 1} {index}\n")
    (folder / "strip.cas").write_text(f"""TITLE = 'HydroFlow Bernoulli strip {axis}'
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
OPTION OF THE HYDROSTATIC RECONSTRUCTION = {reconstruction}
FINITE VOLUME SCHEME SPACE ORDER = 1
FINITE VOLUME SCHEME TIME ORDER = 1
GRAVITY ACCELERATION = {setup['gravity_m_s2']}
LAW OF BOTTOM FRICTION = 0
LAW OF FRICTION ON LATERAL BOUNDARIES = 0
TIDAL FLATS = YES
DIFFUSION OF VELOCITY = NO
VELOCITY DIFFUSIVITY = 0.0
VARIABLE TIME-STEP = YES
DESIRED COURANT NUMBER = {setup['cfl']}
TIME STEP = 1.0
DURATION = {setup['final_time_s']}
ADAPTATION OF TIME STEP TO GRAPHIC PRINTOUTS = NO
GRAPHIC PRINTOUT PERIOD = 100000000
LISTING PRINTOUT PERIOD = 100000000
VARIABLES FOR GRAPHIC PRINTOUTS = 'U,V,H'
MASS-BALANCE = YES
""", encoding="ascii")
    with (folder / "solver.log").open("x") as log:
        subprocess.run(["telemac2d.py", "strip.cas"], cwd=folder, stdout=log,
                       stderr=subprocess.STDOUT, check=True, timeout=600)
    data = Selafin(str(folder / "result.slf"))
    if not (np.array_equal(data.ikle2, triangles) and np.array_equal(data.meshx, x) and
            np.array_equal(data.meshy, y)):
        raise ValueError(f"{folder.name}: output mesh differs")
    log = (folder / "solver.log").read_text()
    for marker in ("HLLC SCHEME", "FIRST ORDRE IN SPACE", "DOUBLE PRECISION FORMAT",
                   "2 LIQUID BOUNDARIES", "CORRECT END OF RUN"):
        if marker not in log:
            raise ValueError(f"{folder.name}: missing {marker}")
    times = data.tags["times"]
    if times[0] != 0. or abs(times[-1] - setup["final_time_s"]) > 32 * np.spacing(setup["final_time_s"]):
        raise ValueError(f"{folder.name}: unexpected output times {times}")
    names = [name.strip() for name in data.varnames]
    initial = data.get_variables_at(0, [names.index(k) for k in (DEPTH, U, V)])
    h, u_new, v_new = data.get_variables_at(len(times) - 1, [names.index(k) for k in (DEPTH, U, V)])
    # Actual inlet values are recorded separately because the boundary routine can replace DOFs.
    hp, qp = project(h, u_new if axis == "x" else v_new, triangles, rows, n)
    inlet, outlet = (np.arange(s.size) % (n + 1) == k for k in (0, n))
    along = u_new if axis == "x" else v_new
    c = np.sqrt(setup["gravity_m_s2"] * h)
    initial_velocity_gap = max(abs(initial[1] - u).max(), abs(initial[2] - v).max())
    return {
        "cells": n, "spacing_m": dx, "axis": axis, "output_times_s": times.tolist(),
        "initial_max_depth_difference_m": float(abs(initial[0] - initial_h).max()),
        "initial_max_velocity_difference_m_s": float(initial_velocity_gap),
        "row_l1_depth_m2": (abs(hp - analytic[:, 1]).sum(axis=1) * dx).tolist(),
        "row_mean_discharge_m2_s": qp.mean(axis=1).tolist(),
        "final_inlet_nodal_depth_m": h[inlet].tolist(),
        "final_inlet_longitudinal_velocity_m_s": along[inlet].tolist(),
        "final_outlet_minimum_froude": float((along[outlet] / c[outlet]).min()),
        "final_minimum_nodal_depth_m": float(h.min()),
        "sha256": {name: digest(folder / name) for name in
                   ("grid.slf", "initial.slf", "boundaries.cli", "strip.cas", "result.slf", "solver.log")},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("image")
    parser.add_argument("--cells", nargs="+", type=int)
    parser.add_argument("--reconstruction", type=int, choices=(1, 2), default=1)
    args = parser.parse_args()
    sys.path.insert(0, str(args.input))
    from replay import digest

    case_path = args.input / "l03.toml"
    setup = tomllib.loads(case_path.read_text())["setup"]
    tasks = []
    with ThreadPoolExecutor(max_workers=2) as pool:
        for n, dx in zip(setup["cells_along"], setup["cell_size_m"], strict=True):
            if args.cells and n not in args.cells:
                continue
            path = args.input / f"bernoulli-{n}.csv"
            analytic = np.loadtxt(path, delimiter=",")
            assert np.allclose(analytic[:, 0], (np.arange(n) + 0.5) * dx)
            for axis in setup["directions"]:
                work = args.output / f"{n}-{axis}"
                task = pool.submit(run, work, setup, n, dx, axis, analytic, args.reconstruction)
                tasks.append((task, work, path))
        rows = []
        for task, work, path in tasks:
            row = task.result()
            row["bernoulli_sha256"] = digest(path)
            rows.append(row)
            (work / "metrics.json").write_text(json.dumps(row, indent=2, allow_nan=False) + "\n")
            print(f"Completed {work.name}", flush=True)
    data = {"image_id": args.image, "setup": setup, "case_sha256": digest(case_path),
            "hydrostatic_reconstruction": args.reconstruction,
            "replay_sha256": digest(Path(__file__)), "mesh_helpers_sha256": digest(args.input / "replay.py"),
            "results": rows}
    (args.output / "telemac.json").write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()

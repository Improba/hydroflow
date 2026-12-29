"""Run HydroFlow's synthetic dam breaks in the qualified TELEMAC container."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import struct
import subprocess
import tomllib

import numpy as np

CASES = {
    "a05": "a05-rupture-fond-mouille",
    "a06": "a06-rupture-fond-sec",
}
DEPTH = "WATER DEPTH"
U = "VELOCITY U"
V = "VELOCITY V"
ORACLE = Path("validation/reports/gates/r0/seuils/resultats/oracle-seuils-2.json")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def grid(nx, ny, dx, axis):
    s, r = np.meshgrid(np.arange(nx + 1) * dx, np.arange(ny + 1) * dx)
    node = np.arange(s.size).reshape(s.shape)
    sw = node[:-1, :-1]
    se = node[:-1, 1:]
    ne = node[1:, 1:]
    nw = node[1:, :-1]
    triangles = np.stack((sw, se, ne, sw, ne, nw), axis=-1).reshape(-1, 3)
    wall = np.concatenate((node[0, :-1], node[:-1, -1], node[-1, :0:-1], node[:0:-1, 0]))
    if axis == "y":
        return s.ravel(), r.ravel(), s.ravel(), triangles[:, ::-1], wall[::-1]
    return s.ravel(), s.ravel(), r.ravel(), triangles, wall


def write_selafin(path, x, y, triangles, wall, fields):
    """Write Fortran records for a double-precision SELAFIN mesh and one frame."""
    with path.open("xb") as stream:
        def record(data):
            size = struct.pack(">i", len(data))
            stream.write(size + data + size)

        def integer(values):
            record(np.asarray(values, dtype=">i4").tobytes())

        def real(values):
            record(np.asarray(values, dtype=">f8").tobytes())

        record(f"{'HydroFlow synthetic strip':72}SERAFIND".encode("ascii"))
        integer([len(fields), 0])
        for name, unit, _ in fields:
            record(f"{name:16}{unit:16}".encode("ascii"))
        integer([0] * 10)
        integer([len(triangles), len(x), 3, 1])
        integer(triangles + 1)
        boundary_numbers = np.zeros(len(x), dtype=int)
        boundary_numbers[wall] = np.arange(1, len(wall) + 1)
        integer(boundary_numbers)
        real(x)
        real(y)
        real([0])
        for _, _, values in fields:
            real(values)


def generate(folder, setup, axis, nominal_dt):
    nx, ny, dx = setup["cells_along"], setup["rows_across"], setup["cell_size_m"]
    s, x, y, triangles, wall = grid(nx, ny, dx, axis)
    if not np.isclose(nx * dx, setup["domain_length_m"]) or not np.isclose(ny * dx, setup["domain_width_m"]):
        raise ValueError("Strip spacing and dimensions disagree")
    dam_index = round(setup["dam_position_m"] / dx)
    if not np.isclose(dam_index * dx, setup["dam_position_m"]):
        raise ValueError("The dam must be on a strip face")
    left, right = setup["depth_left_m"], setup["depth_right_m"]
    node_column = np.arange(s.size) % (nx + 1)
    h = np.where(node_column < dam_index, left, right)
    h[node_column == dam_index] = (left + right) / 2
    zero = np.zeros_like(s)
    write_selafin(folder / "grid.slf", x, y, triangles, wall, [("BOTTOM", "M", zero)])
    write_selafin(folder / "initial.slf", x, y, triangles, wall,
                  [(U, "M/S", zero), (V, "M/S", zero), (DEPTH, "M", h)])
    with (folder / "walls.cli").open("x") as stream:
        for index, node in enumerate(wall, start=1):
            stream.write(f"2 2 2 0.0 0.0 0.0 0.0 2 0.0 0.0 0.0 {node + 1} {index}\n")
    (folder / "strip.cas").write_text(f"""TITLE = 'HydroFlow synthetic strip {axis}'
GEOMETRY FILE = 'grid.slf'
GEOMETRY FILE FORMAT = 'SERAFIND'
BOUNDARY CONDITIONS FILE = 'walls.cli'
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
LAW OF BOTTOM FRICTION = 0
LAW OF FRICTION ON LATERAL BOUNDARIES = 0
TIDAL FLATS = YES
DIFFUSION OF VELOCITY = NO
VELOCITY DIFFUSIVITY = 0.0
VARIABLE TIME-STEP = YES
DESIRED COURANT NUMBER = {setup['cfl']}
TIME STEP = {nominal_dt}
DURATION = {setup['final_time_s']}
ADAPTATION OF TIME STEP TO GRAPHIC PRINTOUTS = NO
GRAPHIC PRINTOUT PERIOD = 1
LISTING PRINTOUT PERIOD = 100
VARIABLES FOR GRAPHIC PRINTOUTS = 'U,V,H'
MASS-BALANCE = YES
""", encoding="ascii")
    return x, y, triangles, h, zero


def project(h, u, triangles, ny, nx):
    """Integrate affine depth and the product of affine depth and velocity."""
    h, u = h[triangles], u[triangles]
    h_triangle = h.sum(axis=1) / 3
    q_triangle = (h.sum(axis=1) * u.sum(axis=1) + (h * u).sum(axis=1)) / 12
    h_cells = h_triangle.reshape(ny, nx, 2).mean(axis=-1)
    q_cells = q_triangle.reshape(ny, nx, 2).mean(axis=-1)
    return h_cells, q_cells


def analyze(folder, setup, axis, generated, analytic):
    from data_manip.formats.selafin import Selafin

    data = Selafin(str(folder / "result.slf"))
    x, y, triangles, initial_h, initial_u = generated
    if not np.array_equal(data.ikle2, triangles):
        raise ValueError("Output connectivity differs from input")
    if not np.array_equal(data.meshx, x) or not np.array_equal(data.meshy, y):
        raise ValueError("Output vertices differ from input")
    times = data.tags["times"]
    if times[0] != 0.0 or abs(times[-1] - setup["final_time_s"]) > 32 * np.spacing(setup["final_time_s"]):
        raise ValueError(f"Unexpected time range: {times[0]} to {times[-1]}")
    if np.any(np.diff(times) <= 0):
        raise ValueError("Output times are not strictly increasing")
    log = (folder / "solver.log").read_text()
    for marker in ("HLLC SCHEME", "FIRST ORDRE IN SPACE", "DOUBLE PRECISION FORMAT",
                   "1 SOLID BOUNDARIES", "CORRECT END OF RUN"):
        if marker not in log:
            raise ValueError(f"Expected solver diagnostic is absent: {marker}")
    if re.search(r"[1-9]\d* LIQUID BOUNDAR", log):
        raise ValueError("Expected an entirely closed strip")
    steps = int(re.findall(r"^\s*ITERATION\s+(\d+)", log, re.MULTILINE)[-1])
    names = [name.strip() for name in data.varnames]
    variables = [names.index(DEPTH), names.index(U if axis == "x" else V)]
    nx, ny, dx = setup["cells_along"], setup["rows_across"], setup["cell_size_m"]
    min_nodal = float("inf")
    min_cell = float("inf")
    for index in range(len(times)):
        h, u = data.get_variables_at(index, variables).astype(np.float64)
        if not np.all(np.isfinite(h)) or not np.all(np.isfinite(u)):
            raise ValueError(f"Non-finite output at t={times[index]}")
        if index == 0 and (not np.array_equal(h, initial_h) or not np.array_equal(u, initial_u)):
            raise ValueError("Initial output differs from the intended restart fields")
        h_cells, q_cells = project(h, u, triangles, ny, nx)
        min_nodal = min(min_nodal, float(h.min()))
        min_cell = min(min_cell, float(h_cells.min()))
    result = {
        "time_s": float(times[-1]),
        "stored_steps": len(times) - 1,
        "solver_steps": steps,
        "row_l1_depth_m2": (abs(h_cells - analytic[:, 1]).sum(axis=1) * dx).tolist(),
        "row_l1_discharge_m3_s": (abs(q_cells - analytic[:, 2]).sum(axis=1) * dx).tolist(),
        "every_step_saved": len(times) == steps + 1,
        "min_saved_nodal_depth_m": min_nodal,
        "min_saved_projected_depth_m": min_cell,
        "final_projected_volume_m3": float(h_cells.sum() * dx ** 2),
        "sha256": {name: digest(folder / name) for name in
                   ("grid.slf", "walls.cli", "initial.slf", "strip.cas", "result.slf")},
    }
    return result, h_cells


def run(root, output, key, nominal_dt):
    case_path = root / "validation/cases" / CASES[key] / "case.toml"
    case = tomllib.loads(case_path.read_text())
    setup = case["setup"]
    if (setup["grid"], setup["bed_formula_m"], setup["friction"], setup["initial_velocity_m_s"],
        setup["upstream_boundary"], setup["downstream_boundary"], setup["long_side_boundaries"],
        setup["precision"], setup["scheme_config"]) != (
            "strip", "0", "none", 0, "wall", "wall", "wall", "double", "order1"):
        raise ValueError("Case no longer represents the expected first-order flat-bed wall-bounded test")
    reference = case["reference"]["files"][0]
    csv_path = root / reference["path"]
    if digest(csv_path) != reference["sha256"]:
        raise ValueError("Analytical reference hash mismatch")
    analytic = np.loadtxt(csv_path, delimiter=",")
    nx, ny, dx = setup["cells_along"], setup["rows_across"], setup["cell_size_m"]
    if analytic.shape != (nx, 3) or not np.allclose(analytic[:, 0], (np.arange(nx) + 0.5) * dx):
        raise ValueError("Analytical cell centres differ from the projection mesh")
    volume = setup["domain_width_m"] * (setup["dam_position_m"] * setup["depth_left_m"] +
              (setup["domain_length_m"] - setup["dam_position_m"]) * setup["depth_right_m"])
    result = {"case_id": case["id"], "case_sha256": digest(case_path), "analytic": reference,
              "rectangles": nx * ny, "triangles": 2 * nx * ny, "nodes": (nx + 1) * (ny + 1),
              "dx_m": dx, "initial_volume_m3": volume,
              "initial_dam_projection_l1_depth_m2": dx * (setup["depth_left_m"] - setup["depth_right_m"]) / 2,
              "axes": {}}
    projected = {}
    for axis in setup["directions"]:
        folder = output / f"{key}-{axis}"
        folder.mkdir()
        generated = generate(folder, setup, axis, nominal_dt)
        with (folder / "solver.log").open("x") as log:
            subprocess.run(["telemac2d.py", "strip.cas"], cwd=folder, stdout=log,
                           stderr=subprocess.STDOUT, check=True, timeout=600)
        result["axes"][axis], projected[axis] = analyze(folder, setup, axis, generated, analytic)
        print(f"Completed {key}-{axis}", flush=True)
    for quantity in ("depth_m2", "discharge_m3_s"):
        column = f"row_l1_{quantity}"
        result[f"max_{column}"] = max(max(row[column]) for row in result["axes"].values())
    result["max_transposition_gap_m"] = float(abs(projected["x"] - projected["y"]).max())
    result["negative_saved_projected_depth_part_m"] = max(
        0.0, -min(axis["min_saved_projected_depth_m"] for axis in result["axes"].values()))
    historical = json.loads((root / ORACLE).read_text())["cas"][case["id"]]["metriques"]
    comparison = {}
    for metric, field in (("l1-depth", "max_row_l1_depth_m2"),
                          ("l1-discharge", "max_row_l1_discharge_m3_s")):
        error = result[field]
        oracle = historical[metric]["oracle"]
        candidate = historical[metric]["seuil"]
        comparison[metric] = {"telemac_error": error, "research_oracle_error": oracle,
                              "historical_candidate": candidate,
                              "inside_historical_candidate": error <= candidate}
    result["comparison"] = comparison
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("image")
    parser.add_argument("cases", choices=tuple(CASES), nargs="+")
    parser.add_argument("--nominal-time-step", type=float, default=1.)
    args = parser.parse_args()
    if not math.isfinite(args.nominal_time_step) or args.nominal_time_step <= 0:
        parser.error("--nominal-time-step must be finite and positive")
    result = {"image_id": args.image, "replay_sha256": digest(Path(__file__)),
              "oracle_file": str(ORACLE), "oracle_sha256": digest(args.root / ORACLE),
              "telemac_nominal_time_step_s": args.nominal_time_step, "cases": {}}
    for key in args.cases:
        result["cases"][key] = run(args.root, args.output, key, args.nominal_time_step)
        with (args.output / f"{key}.json").open("x") as stream:
            json.dump(result["cases"][key], stream, indent=2, allow_nan=False)
            stream.write("\n")
    with (args.output / "results.json").open("x") as stream:
        json.dump(result, stream, indent=2, allow_nan=False)
        stream.write("\n")


if __name__ == "__main__":
    main()

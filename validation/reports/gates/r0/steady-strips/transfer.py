"""Generate the synthetic input decks and inspect binary TELEMAC results."""

import json
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory

import numpy as np
from scipy.io import FortranFile, FortranEOFError

from replay import grid, digest, write_selafin, U, V, DEPTH, project
from steady import load, fields, scores


def make(p, mod, axis, folder, end, old):
    dx = p["cell_size_m"]
    s, x, y, triangles, wall = grid(p["cells_along"], p["rows_across"], dx, axis)
    z, (h, q) = fields(p, s, mod, old=old)
    if "initial_wet_limit_m" in p:
        h[s == p["initial_wet_limit_m"]] *= 0.5
    u = np.divide(q, h, where=h > 0, out=np.zeros_like(h))
    zero = np.zeros_like(s)
    vectors = (u, zero) if axis == "x" else (zero, u)
    write_selafin(folder / "grid.slf", x, y, triangles, wall, [("BOTTOM", "M", z)])
    write_selafin(folder / "initial.slf", x, y, triangles, wall,
                  [(U, "M/S", vectors[0]), (V, "M/S", vectors[1]), (DEPTH, "M", h)])
    outlet = p.get("outflow_surface_m", p.get("outflow_depth_m"))
    discharge = p["inflow_discharge_m2_s"] * p["domain_width_m"]
    with (folder / "edges.cli").open("x") as stream:
        for index, node in enumerate(wall, start=1):
            code = "2 2 2"
            if s[node] == 0:
                code = "4 5 5"
            elif s[node] == p["domain_length_m"]:
                code = "5 4 4" if outlet else "4 4 4"
            stream.write(f"{code} 0.0 0.0 0.0 0.0 2 0.0 0.0 0.0 {node + 1} {index}\n")
    stage = f"PRESCRIBED ELEVATIONS = {outlet} ; {outlet}" if outlet else ""
    friction = "LAW OF BOTTOM FRICTION = 0"
    if "manning_n" in p:
        friction = f"LAW OF BOTTOM FRICTION = 4\nFRICTION COEFFICIENT = {p['manning_n']}"
    (folder / "strip.cas").write_text(f"""TITLE = 'HydroFlow steady strip {axis}'
GEOMETRY FILE = 'grid.slf'
GEOMETRY FILE FORMAT = 'SERAFIND'
BOUNDARY CONDITIONS FILE = 'edges.cli'
RESULTS FILE = 'result.slf'
RESULTS FILE FORMAT = 'SERAFIND'
INITIAL TIME SET TO ZERO = YES
PREVIOUS COMPUTATION FILE = 'initial.slf'
PREVIOUS COMPUTATION FILE FORMAT = 'SERAFIND'
EQUATIONS = 'SAINT-VENANT FV'
FINITE VOLUME SCHEME = 5
FINITE VOLUME SCHEME SPACE ORDER = 1
FINITE VOLUME SCHEME TIME ORDER = 1
GRAVITY ACCELERATION = {p['gravity_m_s2']}
{friction}
PRESCRIBED FLOWRATES = {discharge} ; {discharge}
{stage}
LAW OF FRICTION ON LATERAL BOUNDARIES = 0
TIDAL FLATS = YES
DIFFUSION OF VELOCITY = NO
VELOCITY DIFFUSIVITY = 0.0
VARIABLE TIME-STEP = YES
DESIRED COURANT NUMBER = {p['cfl']}
TIME STEP = 1.0
DURATION = {float(end)}
ADAPTATION OF TIME STEP TO GRAPHIC PRINTOUTS = NO
GRAPHIC PRINTOUT PERIOD = 10
LISTING PRINTOUT PERIOD = 1000
VARIABLES FOR GRAPHIC PRINTOUTS = 'U,V,H,B'
MASS-BALANCE = YES
""", encoding="ascii")


def snapshots(path):
    with FortranFile(path, header_dtype=">u4") as data:
        def ints():
            return data.read_ints(">i4")

        def floats():
            return data.read_reals(">f8")

        def string():
            return data.read_record("S1").tobytes().decode("ascii")

        assert string().endswith("SERAFIND")
        count = ints().sum()
        names = [string()[:16].strip() for _ in range(count)]
        if ints()[-1]:
            ints()
        nt, nn, vertices, _ = ints()
        assert vertices == 3
        triangles = ints().reshape(nt, vertices) - 1
        ints()
        yield floats(), floats(), triangles
        while True:
            try:
                time, = floats()
            except FortranEOFError:
                break
            values = {name: floats() for name in names}
            assert all(len(val) == nn and np.isfinite(val).all() for val in values.values())
            yield float(time), values


def analyze(p, ref, mod, axis, folder, end, old):
    with TemporaryDirectory() as temp:
        make(p, mod, axis, Path(temp), end, old)
        for deck in Path(temp).iterdir():
            assert digest(folder / deck.name) == digest(deck)
    log = (folder / "solver.log").read_text()
    for marker in ("HLLC SCHEME", "FIRST ORDRE IN SPACE", "DOUBLE PRECISION FORMAT",
                   "2 SOLID BOUNDARIES", "2 LIQUID BOUNDARIES", "CORRECT END OF RUN"):
        assert marker in log, marker
    steps = int(re.findall(r"^\s*ITERATION\s+(\d+)", log, re.MULTILINE)[-1])
    fluxes = re.findall(r"FLUX BOUNDARY\s+\d+:\s*([-+.\dE]+)", log)
    data = snapshots(folder / "result.slf")
    restart = snapshots(folder / "initial.slf")
    terrain = snapshots(folder / "grid.slf")
    mesh = next(data)
    for check in (next(restart), next(terrain)):
        assert all(np.array_equal(a, b) for a, b in zip(mesh, check, strict=True))
    t0, state = next(data)
    assert t0 == 0
    assert all(np.array_equal(state[k], v) for k, v in next(restart)[1].items())
    assert np.array_equal(state["BOTTOM"], next(terrain)[1]["BOTTOM"])
    velocity = U if axis == "x" else V
    for i, (t, values) in enumerate(data):
        assert t > t0
        t0 = t
    assert abs(t - end) <= 32 * np.spacing(float(end)), t
    h, q = project(values[DEPTH], values[velocity], mesh[2], p["rows_across"], p["cells_along"])
    assert np.min(h) > 0
    result = dict(steps=steps, sampled_frames=i+2, time_s=t, errors=scores(p, h, q, ref),
                  final_boundary_fluxes_m3_s=list(map(float, fluxes[-2:])),
                  min_outlet_Fr=float((q[:, -1] / (h[:, -1] * np.sqrt(p["gravity_m_s2"] * h[:, -1]))).min()),
                  sha256={k: digest(folder / k) for k in
                          ("initial.slf", "grid.slf", "edges.cli", "strip.cas", "result.slf")})
    return result


def cases(root):
    for path in sorted(Path("validation/cases").glob("a0[78]*/case.toml")):
        name = path.parent.name
        end = json.loads((root / (name + "-scout.json")).read_text())["end_s"]
        for axis in ("x", "y"):
            yield path, axis, root / "transfer" / (name + "-" + axis), end, False
            if name.startswith("a08"):
                yield path, axis, root / "transfer" / (name + "-old-" + axis), 800, True


if __name__ == "__main__":
    root = Path(sys.argv[1])
    for path, axis, folder, end, old in cases(root):
        p, ref, x, mod = load(path)
        folder.mkdir(parents=True)
        make(p, mod, axis, folder, end, old)

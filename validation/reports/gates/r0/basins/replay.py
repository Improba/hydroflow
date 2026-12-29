"""Generate offline Thacker tests and compare TELEMAC and the historical research oracle."""

import argparse
import hashlib
import importlib
import importlib.util
from decimal import Decimal, ROUND_CEILING
import json
import re
import sys
import tomllib
from pathlib import Path
from types import SimpleNamespace

import numpy as np
from scipy.io import FortranFile, FortranEOFError

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
sys.path.insert(0, str(ROOT / "validation/references"))
IMAGE = "sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7"


def support(folder):
    spec = importlib.util.spec_from_file_location(folder, HERE.parent / folder / "replay.py")
    library = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(library)
    return library


mesh = support("equal-grid")
long = support("ten-periods")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def configuration(key):
    short = key == "short"
    shape = "planar" if short else key
    path = ROOT / "validation/cases/a11-thacker-plan/case.toml" if short else long.CASE
    case = tomllib.loads(path.read_text())
    setup = case["setup"]
    setup_text = path.read_text().partition("[setup]\n")[2].partition("[reference]\n")[0]
    setup_sha = hashlib.sha256(setup_text.encode()).hexdigest()
    split = json.loads((HERE.parent / "mixed-invariants/results.json").read_text())
    require(setup_sha == split["cases"][case["id"]]["setup_sha256"], "Setup changed")
    module = importlib.import_module(f"analytic.thacker_{shape}")
    n, dx = setup["cells_x"], setup["cell_size_m"]
    edges = np.linspace(0, setup["domain_x_m"], n + 1)
    centers = (edges[:-1] + edges[1:]) / 2
    require(setup["cells_y"] == n and setup["domain_y_m"] == edges[-1] == n * dx, "Invalid square")
    require([setup[k] for k in ("boundaries", "friction", "bed_sampling", "precision", "scheme_config")]
            == ["wall", "none", "cell-center", "double", "order1"], "Unsupported setup")
    prefix = "" if short else f"{shape}_"
    params = {"L": edges[-1], "g": setup["gravity_m_s2"]}
    for k in module.PARAMS.keys() - params.keys():
        params[k] = setup[f"{prefix}param_{k}"]
    require(module.PARAMS == params, "Physical inputs differ")
    T = module.period()
    require(short or T == setup[f"{prefix}period_s"], "Period mismatch")
    times = [T * (tick / 10) for tick in range(10 * setup["periods"] + 1)]
    require(times[-1] == setup[f"{prefix}final_time_s"], "Terminal time mismatch")
    return SimpleNamespace(key=key, short=short, shape=shape, case=case, setup=setup,
                           setup_sha=setup_sha, module=module, n=n, dx=dx, edges=edges,
                           centers=centers, T=T, times=times)


def generate(c, folder):
    folder.mkdir()
    _, x, y, triangles, wall = mesh.grid(c.n, c.n, c.dx, "x")
    h, u, v = c.module.exact(x, y, 0)
    mesh.write_selafin(folder / "grid.slf", x, y, triangles, wall, [("BOTTOM", "M", c.module.bed(x, y))])
    mesh.write_selafin(folder / "initial.slf", x, y, triangles, wall,
                       [(mesh.U, "M/S", u), (mesh.V, "M/S", v), (mesh.DEPTH, "M", h)])
    with (folder / "walls.cli").open("x") as stream:
        for index, node in enumerate(wall, start=1):
            stream.write(f"2 2 2 0.0 0.0 0.0 0.0 2 0.0 0.0 0.0 {node + 1} {index}\n")
    (folder / "basin.cas").write_text(f"""TITLE = 'HydroFlow Thacker {c.key}'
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
GRAVITY ACCELERATION = {c.setup["gravity_m_s2"]}
LAW OF BOTTOM FRICTION = 0
LAW OF FRICTION ON LATERAL BOUNDARIES = 0
TIDAL FLATS = YES
DIFFUSION OF VELOCITY = NO
VELOCITY DIFFUSIVITY = 0.0
VARIABLE TIME-STEP = YES
DESIRED COURANT NUMBER = {c.setup["cfl"]}
TIME STEP = {c.T / 10}
DURATION = {c.times[-1]}
ADAPTATION OF TIME STEP TO GRAPHIC PRINTOUTS = YES
GRAPHIC PRINTOUT PERIOD = 1
LISTING PRINTOUT PERIOD = 1
VARIABLES FOR GRAPHIC PRINTOUTS = 'U,V,H'
MASS-BALANCE = YES
""", encoding="ascii")


def prepare(root):
    for key in ["short", "radial", "planar"]:
        generate(configuration(key), root / key)


def references(c):
    ref = c.case["reference"]["files"]
    raw = np.array(c.module.cell_average(c.edges, c.edges, 0)).reshape(3, c.n, c.n)
    c.bed = c.module.bed(*np.meshgrid(c.centers, c.centers))
    if c.short:
        path = ROOT / ref[0]["path"]
        long.verify(path, ref[0]["sha256"])
        c.terminal = np.loadtxt(path, delimiter=",")[:, 2:].T.reshape(3, c.n, c.n)
        computed = np.array(c.module.cell_average(c.edges, c.edges, c.T)).reshape(3, c.n, c.n)
        require(np.array_equal(c.terminal, computed), "A11 terminal CSV mismatch")
        c.initial = raw
        c.csv_sha = ref[0]["sha256"]
    else:
        c.initial, cleared = long.solver_initial(raw, c.shape, c.setup)
        expected = [[85, 173]] if c.shape == "planar" else []
        require([cell["cell_yx"] for cell in cleared] == expected, "Unexpected tangent cells")
        c.terminal, _ = long.verify_csv(c.module, c.shape, c.setup, c.centers)
        c.csv_sha = c.setup[f"{c.shape}_reference_sha256"]
        depths = [raw[0]]
        for time in c.times[1:-1]:
            depths.append(c.module.cell_average(c.edges, c.edges, time)[0].reshape(c.n, c.n))
        depths.append(c.terminal[0])
        c.metrics = long.Metrics(c.shape, c.setup, c.centers, depths, c.bed)
    require(c.initial[0].min() == 0, "Invalid initial depth")


def l1(c, state, reference):
    names = ("l1-depth", "l1-discharge-x", "l1-discharge-y")
    return {key: long.integral(abs(diff), c.dx**2)
            for key, diff in zip(names, state - reference, strict=True)}


def summarize(c, samples, state):
    if c.short:
        return l1(c, state, c.terminal)
    metrics = c.metrics.summarize(samples, state[0], None)
    return {k: v for k, v in metrics.items() if k.endswith(c.shape) and not k.startswith("volume")}


def research(c, oracle, mutation):
    """Run the same Cauchy problem with intentional errors in the bed operator or restart."""
    reconstruction = importlib.import_module("oracle1d").audusse if mutation == "audusse" else oracle.srm
    bed = np.zeros_like(c.bed) if mutation == "omit-bed" else c.bed
    if mutation == "swapped-bed-lanes":
        bed = c.bed[:, np.arange(c.n) ^ 1]
    state = c.initial
    times = [0, c.T] if c.short else c.times
    frames = []
    steps = 0
    for tick, time in enumerate(times):
        if tick:
            if tick > 1 and mutation == "restart-depth-only":
                state[1:] = 0
            result = oracle.simuler(state, bed, c.dx, c.dx, t_fin=time - times[tick - 1],
                                    bords=(oracle.mur,) * 4, reconstruction=reconstruction,
                                    g=c.setup["gravity_m_s2"], cfl=c.setup["cfl"],
                                    seuil_sec=c.setup["dry_depth_threshold_m"])
            state = result.etat
            steps += result.pas
        if not c.short:
            frames.append(c.metrics.sample(state[0], tick, time))
    return {"steps": steps, "metrics": summarize(c, frames, state),
            "terminal_sha256": hashlib.sha256(state.tobytes()).hexdigest()}


def load_research(path):
    for name, sha in long.ORACLE_HASHES.items():
        long.verify(path / name, sha)
    sys.path.insert(0, str(path.resolve()))
    return importlib.import_module("oracle2d")


def run_research(root, source, keys):
    long.load_inputs()
    oracle = load_research(source)
    for key in keys:
        c = configuration(key)
        references(c)
        runs = {}
        variants = ["audusse", "srm"] if c.short else ["swapped-bed-lanes", "restart-depth-only"]
        for variant in ["omit-bed", *variants]:
            runs[variant] = research(c, oracle, variant)
            print(key, variant, runs[variant], flush=True)
        (root / f"{key}.json").write_text(json.dumps(runs, indent=2, allow_nan=False) + "\n")


def projected(c, folder):
    _, x, y, triangles, _ = mesh.grid(c.n, c.n, c.dx, "x")
    with FortranFile(folder / "result.slf", header_dtype=">u4") as data:
        require(data.read_record("S1").tobytes().endswith(b"SERAFIND"), "Expected double precision")
        require(data.read_record(">i4").tolist() == [3, 0], "Unexpected number of variables")
        variables = [data.read_record("S1").tobytes()[:16].decode().strip() for _ in range(3)]
        require(variables == [mesh.U, mesh.V, mesh.DEPTH], "Unexpected variables")
        if data.read_record(">i4")[-1]:
            data.read_record(">i4")
        require(data.read_record(">i4").tolist() == [len(triangles), len(x), 3, 1], "Wrong mesh size")
        require(np.array_equal(data.read_record(">i4"), triangles.ravel() + 1), "Wrong connectivity")
        data.read_record(">i4")
        for coordinate in x, y:
            require(np.array_equal(data.read_record(">f8"), coordinate), "Unexpected coordinates")
        for tick, expected in enumerate(c.times):
            time, = data.read_record(">f8")
            require(abs(time - expected) <= 32 * np.spacing(expected), f"Unexpected time {time} at {tick}")
            u, v, h = (data.read_record(">f8") for _ in range(3))
            require(np.isfinite([u, v, h]).all() and h.min() >= 0, "Invalid stored state")
            if tick == 0:
                require(np.array_equal([h, u, v], c.module.exact(x, y, 0)), "Wrong initial conditions")
            hh, qx = mesh.project(h, u, triangles, c.n, c.n)
            _, qy = mesh.project(h, v, triangles, c.n, c.n)
            # Compare a bilinear interpolant of nodal conserved fields on the same square.
            nodal = np.array([h, h * u, h * v]).reshape(3, c.n + 1, c.n + 1)
            mean = sum(nodal[:, j:j+c.n, i:i+c.n] for i in [0, 1] for j in [0, 1]) / 4
            yield np.array([hh, qx, qy]), mean
        try:
            data.read_record(">f8")
        except FortranEOFError:
            return
        raise ValueError("Unexpected extra frame")


def telemac(c, root):
    folder = root / c.key
    log = (folder / "solver.log").read_text()
    for marker in ("HLLC SCHEME", "FIRST ORDRE IN SPACE", "DOUBLE PRECISION FORMAT",
                   "1 SOLID BOUNDARIES", "CORRECT END OF RUN"):
        require(marker in log, f"Missing solver diagnostic: {marker}")
    require(not re.search(r"[1-9]\d* LIQUID BOUNDAR", log), "Expected closed domain")
    steps = int(re.findall(r"^\s*ITERATION\s+(\d+)", log, re.MULTILINE)[-1])
    samples, secondary = [], []
    for tick, (state, alternative) in enumerate(projected(c, folder)):
        if tick == 0:
            initial = l1(c, state, c.initial)
        if not c.short:
            samples.append(c.metrics.sample(state[0], tick, c.times[tick]))
            secondary.append(c.metrics.sample(alternative[0], tick, c.times[tick]))
    record = {"image": IMAGE, "steps": steps, "frames": tick + 1, "initial_error": initial,
              "metrics": summarize(c, samples, state),
              "sha256": {name: mesh.digest(folder / name) for name in
                         ["basin.cas", "initial.slf", "grid.slf", "walls.cli", "result.slf"]}}
    record["bilinear"] = summarize(c, secondary, alternative)
    if not c.short:
        record["samples_sha256"] = hashlib.sha256(json.dumps(samples, sort_keys=True).encode()).hexdigest()
    return record


def rounded(value):
    decimal = Decimal(str(value))
    exponent = Decimal(10) ** (decimal.adjusted() - 1)
    return float(decimal.quantize(exponent, rounding=ROUND_CEILING))


def compare(c, runs, external, history):
    limits = {}
    if c.short:
        trial = json.loads((ROOT / mesh.ORACLE).read_text())["cas"][c.case["id"]]["metriques"]
    else:
        for variant in ["audusse", "srm"]:
            saved = history[c.key][variant]
            runs[variant] = {"steps": saved["volume"]["steps"],
                             "metrics": {k: saved["metrics"][k] for k in external["metrics"]}}
        ref = c.metrics.reference
        limits[f"l1-depth-{c.key}"] = long.integral(abs(ref[95] - ref[-1]), c.dx**2)
        limits[f"amplitude-drift-{c.key}"] = history[c.key]["controls"]["frozen_amplitude"][
            "relative_amplitude_error"]
    records = {}
    for key, error in external["metrics"].items():
        nominal = runs["srm"]["metrics"][key]
        cap = rounded(1.5 * max(nominal, error))
        record = {"joint_envelope": cap}
        if c.short:
            cap = rounded(1.5 * nominal)
            require(cap == trial[key]["seuil"], "Historical candidate mismatch")
        if key in limits:
            bound = limits[key]
            record["degenerate_motion_error"] = bound
            if cap >= bound:
                cap = rounded((nominal + bound) / 2)
            require(cap < bound, "Degenerate motion passes")
        failed = [variant for variant, data in runs.items() if data["metrics"][key] > cap]
        require(nominal <= cap and set(failed) - {"audusse"}, f"Failed contrast: {key}")
        from_srm = c.short or cap != record["joint_envelope"] or nominal >= error
        record["basis"] = "oracle" if from_srm else "third-party"
        record["rejected_variants"] = failed
        record.update({"cap": cap, "telemac_inside": bool(error <= cap),
                       "bilinear_inside": bool(external["bilinear"][key] <= cap),
                       "audusse_inside": bool(runs["audusse"]["metrics"][key] <= cap)})
        records[key] = record
    return records


def collect(root):
    _, inputs = long.load_inputs()
    history_file = HERE.parent / "ten-periods/results.json"
    history = json.loads(history_file.read_text())
    require(history["inputs"]["pinned_sources"] == inputs["pinned_sources"], "Source change")
    require(history["oracle_sha256"] == long.ORACLE_HASHES, "Unexpected oracle version")
    report = {"pinned_sources": inputs["pinned_sources"], "dependencies": inputs["dependencies"],
              "python": inputs["python"], "oracle_sha256": long.ORACLE_HASHES,
              "archive_sha256": {str(p.relative_to(ROOT)): mesh.digest(p) for p in
                                 [history_file, ROOT / mesh.ORACLE, Path(mesh.__file__),
                                  Path(long.__file__), Path(__file__).resolve()]}}
    for key in ["short", "radial", "planar"]:
        c = configuration(key)
        references(c)
        runs = json.loads((root / f"{key}.json").read_text())
        external = telemac(c, root / "basins")
        caps = compare(c, runs, external, history)
        report[key] = {"id": c.case["id"], "setup_sha256": c.setup_sha, "oracle": runs,
                       "reference_sha256": c.csv_sha, "telemac": external, "thresholds": caps}
        print(key, caps, flush=True)
    (root / "results.json").write_text(json.dumps(report, allow_nan=False, indent=2) + "\n")


def verify_cases(root):
    results = json.loads((root / "results.json").read_text())
    for example in ["short", "planar"]:
        c = configuration(example)
        shapes = ["short"] if c.short else ["planar", "radial"]
        caps = {k: v for shape in shapes for k, v in results[shape]["thresholds"].items()}
        require(set(caps) == {m["name"] for m in c.case["metric"]}, "Missing or unexpected metric")
        for metric in c.case["metric"]:
            threshold, = metric["threshold"]
            item = caps[metric["name"]]
            expected = "order1", "max", item["basis"], item["cap"]
            actual = tuple(threshold[k] for k in ("config", "kind", "basis", "value"))
            require(actual == expected, f"Threshold mismatch for {metric['name']}")
        print(c.case["id"], "matches the computed thresholds")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["prepare", "research", "collect", "verify"])
    parser.add_argument("root", type=Path)
    parser.add_argument("--oracle", type=Path)
    args = parser.parse_args()
    if args.action == "prepare":
        folder = args.root / "basins"
        folder.mkdir()
        prepare(folder)
    elif args.action == "research":
        if not args.oracle:
            parser.error("Pass --oracle with the directory of the pinned in-house prototype")
        run_research(args.root, args.oracle, ["short", "radial", "planar"])
    elif args.action == "verify":
        verify_cases(args.root)
    else:
        collect(args.root)


if __name__ == "__main__":
    main()

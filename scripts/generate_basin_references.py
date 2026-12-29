"""Generate and validate the frozen Thacker inputs required by D1 basin verification."""

import argparse
import csv
from fractions import Fraction
from hashlib import sha256
import importlib
from importlib.metadata import version
from io import StringIO
import json
from math import cos, fsum, hypot, pi, sin, sqrt
from pathlib import Path
import platform
import sys
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]
GATE = Path("validation/reports/gates/d1/basins")
LOCAL = Path(".work/thacker")
LIBRARY = Path("validation/references/analytic")
REQUIREMENTS = Path("validation/references/requirements.txt")
A11 = "a11-thacker-plan"
L02 = "l02-thacker-dix-periodes"
TICKS_PER_PERIOD = 10
TANGENT_YX = (85, 173)
FULL_GRID_CHECK_TICKS = (0, 5, 90, 93, 100)

# These roundoff allowances check the analytical fixture generator only.
CHECK_ATOL = 3e-15


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def digest(contents):
    return sha256(contents).hexdigest()


def verify(contents, expected, label):
    require(digest(contents) == expected, f"{label}: SHA-256 mismatch")


def read_pinned(path, expected, provenance):
    contents = (ROOT / path).read_bytes()
    verify(contents, expected, path)
    provenance[str(path)] = expected
    return contents


def load_cases(provenance):
    lock = {
        file: hashed
        for line in (ROOT / "validation/cases.lock").read_text().splitlines()
        if line and not line.startswith("#")
        for hashed, file in [line.split("  ", 1)]
    }
    cases = {}
    for case in (A11, L02):
        group = []
        for name in (case, f"{case}-invariants"):
            path = f"validation/cases/{name}/case.toml"
            document = tomllib.loads(read_pinned(path, lock[path], provenance).decode())
            for entry in document["reference"]["files"]:
                reference, hashed = entry["path"], entry["sha256"]
                require(lock[reference] == hashed, f"{reference}: case and lock disagree")
                read_pinned(reference, hashed, provenance)
            group.append(document["setup"])
        require(group[0] == group[1], f"{case}: paired setups differ")
        cases[case] = group[0]
    return cases


def load_environment():
    versions = dict(line.split("==") for line in (ROOT / REQUIREMENTS).read_text().splitlines())
    for name, expected in versions.items():
        installed = version(name)
        require(installed == expected, f"{name}: expected {expected}, found {installed}")
    sys.path.insert(0, str(ROOT / LIBRARY))
    numpy = importlib.import_module("numpy")
    modules = {shape: importlib.import_module(f"thacker_{shape}") for shape in ("planar", "radial")}
    for shape, module in modules.items():
        require(Path(module.__file__).resolve() == ROOT / LIBRARY / f"thacker_{shape}.py",
                f"{shape}: unexpected module location")
    return numpy, modules, versions


def setup_geometry(case, shape, setup, module, np):
    cells = setup["cells_x"]
    size = setup["cell_size_m"]
    length = setup["domain_x_m"]
    require(cells == setup["cells_y"] and length == setup["domain_y_m"], "grid must be square")
    require(cells * size == length, "grid dimensions do not match")
    prefix = f"{shape}_" if case == L02 else ""
    params = {
        "g": setup["gravity_m_s2"],
        "L": length,
        "a": setup[f"{prefix}param_a"],
        "h0": setup[f"{prefix}param_h0"],
    }
    extra = "eta" if shape == "planar" else "r0"
    params[extra] = setup[f"{prefix}param_{extra}"]
    require(params == module.PARAMS, f"{case} {shape}: module parameters differ from case")
    period = float(module.period())
    if case == L02:
        require(period == setup[f"{shape}_period_s"], f"{shape}: module period mismatch")
    require(period * setup["periods"] == setup[f"{prefix}final_time_s"], f"{shape}: final time mismatch")
    edges = np.linspace(0.0, length, cells + 1)
    centers = 0.5 * (edges[:-1] + edges[1:])
    x, y = np.meshgrid(centers, centers)
    bed = module.bed(x, y)
    expected_bed = params["h0"] * (((x - length / 2)**2 + (y - length / 2)**2) / params["a"]**2 - 1.0)
    require(np.max(np.abs(bed - expected_bed)) <= CHECK_ATOL, "cell-center bed mismatch")
    return edges, x, y, bed


def disk_parameters(module, shape, time):
    """Derive the parabola coefficients and wet disk from the registered physical parameters."""
    p = module.PARAMS
    center = p["L"] / 2
    if shape == "planar":
        phase = sqrt(2 * p["g"] * p["h0"]) / p["a"] * time
        return center + p["eta"] * cos(phase), center + p["eta"] * sin(phase), p["a"], p["h0"] / p["a"]**2
    phase = sqrt(8 * p["g"] * p["h0"]) / p["a"] * time
    ratio = (p["r0"] / p["a"])**2
    alpha = 2 * sqrt(ratio) / (1 + ratio - (1 - ratio) * cos(phase))
    return center, center, p["a"] / sqrt(alpha), p["h0"] * alpha**2 / p["a"]**2


def check_initial(np, state, shape, module, x, y, width):
    h, qx, qy = state
    require(state.shape == (3, *x.shape) and np.isfinite(state).all(), "invalid initializer dimensions")
    require((h >= 0).all(), "negative depth in initializer")
    cx, cy, radius, kappa = disk_parameters(module, shape, 0.0)
    ox, oy = abs(x - cx), abs(y - cy)
    nearest_r2 = np.maximum(ox - width / 2, 0)**2 + np.maximum(oy - width / 2, 0)**2
    farthest_r2 = (ox + width / 2)**2 + (oy + width / 2)**2
    outside = nearest_r2 > radius**2 + CHECK_ATOL
    inside = farthest_r2 < radius**2
    exact = kappa * (radius**2 - ox**2 - oy**2 - width**2 / 6)
    require((h[outside] == 0).all(), "nonzero depth in disjoint cells")
    require(np.max(abs(h[inside] - exact[inside])) <= CHECK_ATOL, "wet cell average mismatch")
    volume = fsum(h.ravel()) * width**2
    expected_volume = pi * kappa * radius**4 / 2
    require(abs(volume - expected_volume) <= CHECK_ATOL, "initializer volume mismatch")
    require((qx == 0).all(), "unexpected initial x discharge")
    speed = 0.0
    if shape == "planar":
        p = module.PARAMS
        speed = p["eta"] * sqrt(2 * p["g"] * p["h0"]) / p["a"]
    require(np.max(abs(qy - speed * h)) <= CHECK_ATOL, "initial y discharge mismatch")
    return {"volume_m3": volume, "dry_cells": int(np.count_nonzero(h == 0)), "peak_depth_m": float(h.max())}


def correct_tangent(np, raw, case, shape, setup):
    state = raw.copy()
    negative_cells = {tuple(pair) for pair in np.argwhere(state[0] < 0)}
    tangent = case == L02 and shape == "planar"
    require(negative_cells <= ({TANGENT_YX} if tangent else set()), "unregistered negative average")
    if not tangent:
        return state, None
    iy, ix = TANGENT_YX
    width = Fraction(str(setup["cell_size_m"]))
    center = Fraction(str(setup["domain_x_m"])) / 2
    cx = center + Fraction(str(setup["planar_param_eta"]))
    dx = max(ix * width - cx, cx - (ix + 1) * width, 0)
    dy = max(iy * width - center, center - (iy + 1) * width, 0)
    radius = Fraction(str(setup["planar_param_a"]))
    require(dx**2 + dy**2 == radius**2, "registered tangent cell is not tangent")
    original = state[:, iy, ix].tolist()
    state[:, iy, ix] = 0.0
    return state, {
        "cell_yx": TANGENT_YX,
        "raw_h_qx_qy": original,
        "nearest_distance_squared_m2": str(radius**2),
    }


def binary(np, fields):
    return np.asarray(fields, dtype="<f8").tobytes(order="C")


def expect_rejection(operation, reason):
    try:
        operation()
    except ValueError as error:
        require(reason in str(error), f"wrong adverse-control failure: {error}")
        return str(error)
    raise ValueError(f"adverse control did not trigger: {reason}")


def l02_sample(np, shape, module, edges, bed, time, tick):
    middle = (len(edges) - 1) // 2 - 1
    depth, _, _ = module.cell_average(edges, edges[middle:middle + 2], time)
    core = np.flatnonzero(depth > module.PARAMS["h0"] / 2)
    require(len(core) > 1, f"{shape} tick {tick}: insufficient wet-core cells")
    first, last = int(core[0]), int(core[-1])
    require(len(core) == last - first + 1, f"{shape} tick {tick}: disconnected wet core")
    stage = depth + bed
    exact_tv = fsum(abs(np.diff(stage[first:last + 1])))
    return (shape, tick, time, first, last, exact_tv, float(depth[middle])), depth


def check_row(np, sample, depth, module, row_x, row_y, bed, width):
    shape, tick, time, first, last, tv, center_depth = sample
    require(np.isfinite(depth).all(), f"{shape} tick {tick}: nonfinite row depth")
    cx, cy, radius, kappa = disk_parameters(module, shape, time)
    ox, oy = abs(row_x - cx), abs(row_y - cy)
    inside = (ox + width / 2)**2 + (oy + width / 2)**2 < radius**2
    expected = kappa * (radius**2 - ox**2 - oy**2 - width**2 / 6)
    nearest_r2 = np.maximum(ox - width / 2, 0)**2 + max(oy - width / 2, 0)**2
    cutoff = module.PARAMS["h0"] / 2
    require((kappa * (radius**2 - nearest_r2[~inside]) <= cutoff).all(),
            f"{shape} tick {tick}: wet core could intersect shoreline")
    core = np.flatnonzero(inside & (expected > cutoff))
    require(np.array_equal(core, np.arange(first, last + 1)), f"{shape} tick {tick}: wet mask mismatch")
    require(np.max(abs(depth[inside] - expected[inside])) <= CHECK_ATOL,
            f"{shape} tick {tick}: row cell average mismatch")
    stage = expected[core] + bed[core]
    exact_tv = fsum(abs(right - left) for left, right in zip(stage[:-1], stage[1:]))
    require(abs(tv - exact_tv) <= len(core) * CHECK_ATOL, f"{shape} tick {tick}: row variation mismatch")
    middle = len(row_x) // 2 - 1
    if shape == "radial":
        require(inside[middle] and abs(center_depth - expected[middle]) <= CHECK_ATOL,
                f"{shape} tick {tick}: central depth mismatch")


def terminal_csv(case, shape, setup, module, local_outputs, provenance, check):
    if case == A11:
        path = LIBRARY / "data/thacker_planar.csv"
        expected = provenance[str(path)]
        time = setup["final_time_s"]
    else:
        path = LOCAL / setup[f"{shape}_reference_artifact"]
        expected = setup[f"{shape}_reference_sha256"]
        time = setup[f"{shape}_final_time_s"]

    with tempfile.TemporaryDirectory(dir=ROOT / LOCAL, prefix="reference-") as directory:
        generated = Path(directory) / path.name
        module.write_csv(generated, setup["cells_x"], time)
        regenerated = generated.read_bytes()
    verify(regenerated, expected, f"regenerated {path}")
    if case == A11 or check or (ROOT / path).exists():
        read_pinned(path, expected, provenance)
    else:
        local_outputs[path] = regenerated
        provenance[str(path)] = expected
    return expected


def generate_case(np, case, shape, setup, module, outputs, provenance, check):
    edges, x, y, bed = setup_geometry(case, shape, setup, module, np)
    cells = setup["cells_x"]
    width = setup["cell_size_m"]
    raw = np.asarray(module.cell_average(edges, edges, 0.0)).reshape(3, cells, cells)
    state, corrected = correct_tangent(np, raw, case, shape, setup)
    evidence = check_initial(np, state, shape, module, x, y, width)
    payload = binary(np, (bed, *state))
    terminal = terminal_csv(case, shape, setup, module, outputs, provenance, check)
    initial_path = GATE / "a11-initial.f64le" if case == A11 else LOCAL / f"l02-{shape}-initial.f64le"
    outputs[initial_path] = payload

    modified = bytearray(payload)
    modified[-1] ^= 1
    negative = raw.copy()
    negative[0, cells // 2, cells // 2] = -1.0
    swapped = state.transpose(0, 2, 1)
    controls = {
        "modified_initializer_byte": expect_rejection(
            lambda: verify(modified, digest(payload), initial_path.name), "SHA-256 mismatch"
        ),
        "negative_wet_cell": expect_rejection(
            lambda: correct_tangent(np, negative, case, shape, setup), "unregistered negative average"
        ),
    }
    if shape == "planar":
        controls["transposed_water_fields"] = expect_rejection(
            lambda: check_initial(np, swapped, shape, module, x, y, width), "nonzero depth in disjoint cells"
        )
    evidence.update({
        "initial_sha256": digest(payload),
        "raw_initial_sha256": digest(binary(np, (bed, *raw))),
        "tangent_correction": corrected,
        "terminal_sha256": terminal,
        "initializer_cells": cells**2,
        "adverse_controls": controls,
    })
    return edges, x, y, bed, evidence


def series(np, shape, module, setup, geometry, evidence):
    edges, x, y, bed = geometry
    middle = setup["cells_y"] // 2 - 1
    width = setup["cell_size_m"]
    sample_count = setup["periods"] * TICKS_PER_PERIOD + 1
    samples = []
    arguments = (module, x[middle], y[middle, 0], bed[middle])
    for tick in range(sample_count):
        timestamp = setup[f"{shape}_period_s"] * (tick / TICKS_PER_PERIOD)
        sample, depth = l02_sample(np, shape, module, edges, bed[middle], timestamp, tick)
        check_row(np, sample, depth, *arguments, width)
        if tick in FULL_GRID_CHECK_TICKS:
            full_depth, _, _ = module.cell_average(edges, edges, timestamp)
            full_row = full_depth.reshape(bed.shape)[middle]
            require(np.array_equal(depth, full_row), f"{shape} tick {tick}: full-grid row differs")
        if tick == 0:
            shifted_core = (*sample[:3], sample[3] + 1, *sample[4:])
            wrong_variation = (*sample[:5], sample[5] + 0.02, sample[6])
            evidence["adverse_controls"]["truncated_wet_mask"] = expect_rejection(
                lambda: check_row(np, shifted_core, depth, *arguments, width), "wet mask mismatch"
            )
            evidence["adverse_controls"]["modified_variation"] = expect_rejection(
                lambda: check_row(np, wrong_variation, depth, *arguments, width), "row variation mismatch"
            )
        samples.append(sample)
    evidence["row_samples"] = len(samples)
    evidence["full_grid_cross_check_ticks"] = FULL_GRID_CHECK_TICKS
    if shape == "radial":
        last_period = [row[-1] for row in samples[-TICKS_PER_PERIOD - 1:]]
        evidence["central_depth_range_m_last_period"] = max(last_period) - min(last_period)
    return samples


def write_outputs(outputs, check):
    for path, contents in outputs.items():
        if check:
            require((ROOT / path).read_bytes() == contents, f"{path}: regenerated bytes differ")
        else:
            (ROOT / path).write_bytes(contents)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare regenerated artifacts byte for byte")
    args = parser.parse_args()
    require(sys.flags.dont_write_bytecode, "run Python with -B")
    provenance, evidence, outputs = {}, {}, {}
    cases = load_cases(provenance)
    np, modules, versions = load_environment()
    (ROOT / LOCAL).mkdir(parents=True, exist_ok=True)
    (ROOT / GATE).mkdir(parents=True, exist_ok=True)
    rows = StringIO()
    table = csv.writer(rows, lineterminator="\n")
    table.writerow(("basin", "tick", "time_s", "first_wet", "last_wet", "exact_tv", "center_depth"))
    for case, shape in ((A11, "planar"), (L02, "planar"), (L02, "radial")):
        setup, module = cases[case], modules[shape]
        *geometry, report = generate_case(np, case, shape, setup, module, outputs, provenance, args.check)
        evidence[f"{case}/{shape}"] = report
        if case == L02:
            table.writerows(series(np, shape, module, setup, geometry, report))
    outputs[GATE / "l02-rows.csv"] = rows.getvalue().encode()
    manifest = "\n".join(
        f"{digest(contents)}  {path.name}"
        for path, contents in outputs.items()
        if path.suffix == ".f64le" or path == GATE / "l02-rows.csv"
    ) + "\n"
    outputs[GATE / "SHA256SUMS"] = manifest.encode()
    report = {
        "python": platform.python_version(),
        "packages": versions,
        "pinned_inputs": provenance,
        "evidence": evidence,
        "manifest_sha256": digest(manifest.encode()),
    }
    outputs[GATE / "references.json"] = (json.dumps(report, indent=2, sort_keys=True) + "\n").encode()
    write_outputs(outputs, args.check)
    print(f"Verified analytical basin fixtures ({report['manifest_sha256']})")


if __name__ == "__main__":
    main()

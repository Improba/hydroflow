"""Generate the eight frozen Córdoba steady-flow inputs from the local workbook."""

import hashlib
import importlib.util
import io
import json
import math
import os
from pathlib import Path
import sys
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parents[1]
CASE_PATH = "validation/cases/m01-ressauts-obstacle/case.toml"
R0 = "validation/reports/gates/r0"
PROFILES_PATH = f"{R0}/steady-profiles/inspect_profiles.py"
CHECK_PATH = f"{R0}/cordoba-score/check.py"


def verified_bytes(path, expected):
    content = path.read_bytes()
    if hashlib.sha256(content).hexdigest() != expected:
        raise ValueError(f"SHA-256 mismatch for {path}")
    return content


def import_reference(name, path, source):
    module_spec = importlib.util.spec_from_file_location(name, ROOT / path)
    module = importlib.util.module_from_spec(module_spec)
    sys.modules[name] = module
    # Execute the bytes that were checked, without consulting the bytecode cache.
    exec(compile(source, str(ROOT / path), "exec"), module.__dict__)
    return module


def frozen_inputs(cache):
    lock_text = (ROOT / "validation/cases.lock").read_text(encoding="utf-8")
    pins = {}
    for line in lock_text.splitlines():
        if line and not line.startswith("#"):
            digest, path = line.split("  ", 1)
            if path in pins:
                raise ValueError(f"Duplicate evidence lock entry for {path}")
            pins[path] = digest

    case = tomllib.loads(verified_bytes(ROOT / CASE_PATH, pins[CASE_PATH]).decode("utf-8"))
    references = case["reference"]["files"]
    sources = {}
    for reference in references:
        if "sha256" in reference:
            path = reference["path"]
            if reference["sha256"] != pins[path]:
                raise ValueError(f"Reference digest disagrees with evidence lock for {path}")
            sources[path] = verified_bytes(ROOT / path, pins[path])

    profiles = import_reference("inspect_profiles", PROFILES_PATH, sources[PROFILES_PATH])
    check = import_reference("cordoba_score_check", CHECK_PATH, sources[CHECK_PATH])
    require = check.require

    source, = (r for r in references if "manifest" in r)
    manifest = tomllib.loads((ROOT / "data/manifest.toml").read_text(encoding="utf-8"))
    dataset, = (r for r in manifest["dataset"] if r["id"] == source["manifest"])
    data, = (f for f in dataset["file"] if f["path"] == source["path"])
    workbook_digest = pins[f"manifest:{dataset['id']}/{data['path']}"]
    require(workbook_digest == data["sha256"], "Workbook manifest digest disagrees with evidence lock")
    workbook = verified_bytes(cache / data["path"], workbook_digest)
    require(len(workbook) == data["bytes"], "Unexpected workbook size")

    setup = case["setup"]
    require(setup["dataset"] == dataset["id"], "Unexpected workbook dataset")
    require(setup["experiments"] == list(range(1, 9)), "Expected eight steady experiments")
    require(tuple(setup["inflows_m3_s"]) == profiles.DISCHARGES, "Unexpected inflows")
    require(setup["cells_along"] == 996 and setup["rows_across"] == 27, "Unexpected grid shape")
    require(math.isclose(setup["cell_size_m"] * setup["rows_across"], setup["channel_width_m"]),
            "Grid width disagrees with flume width")
    with zipfile.ZipFile(io.BytesIO(workbook)) as sheets:
        runs = [experiment(sheets, run, setup, profiles, require) for run in setup["experiments"]]
    return {"workbook_sha256": workbook_digest, "experiments": runs}


def experiment(workbook, run, setup, profiles, require):
    rows = profiles.read_rows(workbook, run)
    require(len(rows) == profiles.COUNTS[run - 1], f"Experiment {run}: unexpected workbook row count")
    require(all(a[0] < b[0] and a[1]["M"] < b[1]["M"] for a, b in zip(rows, rows[1:])),
            f"Experiment {run}: workbook rows or coordinates out of order")
    require(all(r["N"] > r["O"] for _, r in rows), f"Experiment {run}: nonpositive measured depth")

    outlet_row, outlet = rows[-1]
    x_out, outlet_stage = outlet["M"], outlet["N"]
    dx, nx = setup["cell_size_m"], setup["cells_along"]
    x_in = x_out - nx * dx
    require(0 < x_in < dx / 2 and x_out < setup["channel_length_m"],
            f"Experiment {run}: unexpected computational faces")
    centers = [x_in + (j + 0.5) * dx for j in range(nx)]

    stations = [{"row": row, "x": values["M"], "stage": values["N"]}
                for row, values in rows if values["M"] < setup["window_upper_x_m"]]
    require([s["row"] for s in stations] == list(range(4, 25)) and stations[-1]["row"] < outlet_row,
            f"Experiment {run}: unexpected scored stations")
    require(centers[0] <= stations[0]["x"] < stations[-1]["x"] <= centers[-1],
            f"Experiment {run}: unbracketed scored station")
    for a, b in zip(stations, stations[1:]):
        slope = abs(b["stage"] - a["stage"]) / (b["x"] - a["x"])
        require(math.degrees(math.atan(slope)) < 10, f"Experiment {run}: unsupported secant slope")

    q = setup["inflows_m3_s"][run - 1] / setup["channel_width_m"]
    gravity = setup["gravity_m_s2"]
    critical = (q * q / gravity) ** (1 / 3)
    bed = [profiles.bed(x) for x in centers]
    base = max(outlet_stage, profiles.bed(setup["obstacle_crest_x_m"]) + 1.5 * critical)
    transition = setup["initial_transition_x_m"]
    require(x_in < transition < x_out, f"Experiment {run}: invalid initial transition")
    depth = [
        base + max(0, x - transition) * (outlet_stage - base) / (x_out - transition) - z
        for x, z in zip(centers, bed)
    ]
    dry = setup["dry_depth_threshold_m"]
    face_depth = outlet_stage - profiles.bed(x_out)
    require(min(depth) > dry and face_depth > dry, f"Experiment {run}: dry initial state")
    last = depth[-1]
    face_speed = q / last + 2 * math.sqrt(gravity) * (math.sqrt(last) - math.sqrt(face_depth))
    froude = max(abs(face_speed) / math.sqrt(gravity * face_depth),
                 *(q / math.sqrt(gravity * d**3) for d in (depth[0], last)))
    require(froude < 1, f"Experiment {run}: initial boundary trace outside subcritical regime")

    return {"id": run, "x_in": x_in, "q": q, "outlet_stage": outlet_stage,
            "bed": bed, "depth": depth, "stations": stations}


if __name__ == "__main__":
    try:
        inputs = frozen_inputs(Path(os.environ.get("DATA_CACHE", "data/cache")))
        print(json.dumps(inputs, separators=(",", ":"), allow_nan=False))
    except (OSError, KeyError, ValueError, zipfile.BadZipFile) as error:
        raise SystemExit(f"Córdoba inputs: {error}") from None

"""Generate D1 requests and verify the corresponding fixed horizontal zoom archives."""

import gzip
import hashlib
import json
from pathlib import Path
import sys

import numpy as np

import zoom_reference

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/software"))
import cuda_archive as archive

require = archive.require
TEMPLATE = ROOT / "crates/hydroflow-model/examples/hydraulic.json"
BASE = "e29862ff881845580ba32d213de70f2749bd61df"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def encode(value):
    return json.dumps(value, separators=(",", ":"), sort_keys=True, allow_nan=False).encode() + b"\n"


def write(path, value):
    with path.open("xb") as file:
        file.write(encode(value))
    return digest(path)


def read(path):
    return archive.examples.read_json(path.read_bytes())


def study(dx, origin=0, west=None, case="wave"):
    """Use local synthetic metric coordinates. The EPSG codes only exercise the D1 file contract."""
    require(case in ("wave", "wall", "plain", "stage"), "Unexpected experiment")
    require(dx in (1, 0.25) and origin in (0, 128, 160), "Unexpected grid")
    require((origin == 0) == (west is None), "Local inlet must come from the donor")
    east = 448 if case == "wave" else 208
    nx, ny = int((east - origin) / dx), int(8 / dx)
    data = read(TEMPLATE)
    data["name"] = f"Fictional zoom {case} from {origin} m at {dx} m"
    domain = data["domain"]
    domain["grid"].update(columns=nx, rows=ny, origin_easting_m=origin, origin_northing_m=8,
                          cell_width_m=dx, cell_height_m=dx)
    domain["terrain"]["elevation_m"] = [0.] * (nx * ny)
    del data["numerics"]["manning"]
    data["outputs"]["every_steps"] = 1
    conditions = data["conditions"]
    conditions["duration_s"] = 36
    stage = case == "stage"
    if case == "wave":
        h, q = zoom_reference.initial(origin, dx)
    else:
        h, q = [1.] * nx, [1. if stage else 5.] * nx
    require(len(h) == len(q) == nx, "Wrong projection length")
    conditions["initial"] = dict(depth_m=h * ny, qx_m2_s=q * ny, qy_m2_s=[0.] * (nx * ny))
    if west is None:
        if stage:
            west = {"discharge": {"inflow_m2_s": {"constant": 1.}}}
        else:
            west = {"supercritical_inflow": {
                "depth_m": {"constant": 1.}, "inflow_m2_s": {"constant": 5.},
            }}
    for boundary in conditions["boundaries"]:
        edge = boundary["edge"]
        boundary["end_index_exclusive"] = nx if edge in ("north", "south") else ny
        if edge == "west":
            boundary["condition"] = {"kind": "hydraulic", "value": west}
        if edge == "east" and case != "wall":
            if stage:
                boundary["condition"] = {"kind": "hydraulic", "value": {"level": {
                    "stage_m": {"constant": 1.1},
                }}}
            else:
                boundary["condition"] = {"kind": "hydraulic", "value": "outflow"}
    for boundary in conditions["boundaries"]:
        value = boundary["condition"].get("value")
        if isinstance(value, dict):
            next(iter(value.values())).setdefault("tangent_m_s", {"constant": 0.})
    return data


def frames(run, nx, ny, verify=False):
    for t in range(37):
        def load(name):
            path = run / f"fields/{name}/c/{t}/0/0"
            values = np.frombuffer(gzip.decompress(path.read_bytes()), dtype="<f8")
            require(values.size == nx * ny and np.isfinite(values).all(), "Bad archived field")
            return values
        h, u = load("depth"), load("velocity_east")
        if verify:
            require(h.min() >= 0 and not load("velocity_north").any(), "Negative or transverse flow")
        yield t, h, u


def grid(run, data, volumes):
    shape = data["domain"]["grid"]
    return dict(origin=shape["origin_easting_m"], dx=shape["cell_width_m"], volumes=volumes,
                frames=frames(run, shape["columns"], shape["rows"]))


def verify(folder, history=None, adverse=False):
    """Reuse the D5 archive verifier on CPU. Compare only physical and requested outputs across runs."""
    requested = read(folder / "study.json")
    manifest = read(folder / "response.json")
    require(archive.RUN_ID.fullmatch(manifest["run_id"]), "Invalid run identifier")
    run = folder / "store" / manifest["run_id"]
    metadata, _ = archive.check_archive(run, manifest, requested, "cpu")
    require(manifest["engine"]["commit"] == BASE, "Wrong engine baseline")
    require(not manifest["warnings"] or adverse, "Unexpected warning")
    require(metadata["workers"] == 1 and metadata["steps"] > 0, "Invalid step count or workers")
    if history is not None:
        require(history.run_id == run.name and history.study_sha256 == manifest["resolved_study_sha256"]
                and digest(folder / "history.bin") == history.sha256, "History identity mismatch")
        require(metadata["steps"] == len(history.steps), "Wrong history length")
        require((metadata["nx"], metadata["ny"], metadata["dx"]) ==
                (history.nx, history.ny, history.dx), "Wrong history grid")
    for _ in frames(run, metadata["nx"], metadata["ny"], verify=True):
        pass
    return dict(resolved=manifest["resolved_study_sha256"], diagnostics=manifest["diagnostics"],
                warnings=manifest["warnings"], files={a["path"]: a["sha256"]
                for a in manifest["artefacts"] if a["path"].startswith(("fields/", "diagnostics/"))
                or a["path"] == "series.csv"})

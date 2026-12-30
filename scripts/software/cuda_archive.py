"""Verify completed product archives and compare their fields with frozen D5 cases."""

from pathlib import Path
import re
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "research"))
import device_agreement as agreement
import oracle_examples as examples

require = agreement.require
RESOLVED = examples.RESOLVED
RUN_ID = re.compile(r"run-[0-9a-f]+-[0-9a-f]+-[0-9a-f]+")


def engine_identity(manifest, target):
    engine = manifest["engine"]
    require(engine["precision"] == "f64" and re.fullmatch(r"[a-f0-9]{40}", engine["commit"]),
            "Wrong arithmetic or missing engine commit")
    labels = ("version", "toolchain", "machine")
    require(all(isinstance(engine[key], str) and engine[key].strip() for key in labels),
            "Missing engine version, toolchain or machine")
    if target == "cpu":
        require("execution" not in engine, "CPU execution must retain the legacy manifest encoding")
    else:
        require(target == "cuda", "Unknown expected execution target")
        execution = engine["execution"]
        require(set(execution) == {"target", "device", "build"} and execution["target"] == "cuda",
                "Expected the CUDA target in the completed manifest")
        require(isinstance(execution["device"], str) and execution["device"].strip(),
                "Missing opened CUDA device label")
        build = execution["build"]
        require(set(build) == {"driver_api", "nvrtc", "architecture", "fmad", "ftz", "prec_div", "prec_sqrt"},
                "Missing or unexpected CUDA build metadata")
        require(type(build["driver_api"]) is int and build["driver_api"] > 0
                and re.fullmatch(r"12\.\d+", build["nvrtc"])
                and re.fullmatch(r"compute_\d+", build["architecture"]),
                "Invalid CUDA driver, compiler or architecture")
        require(build["fmad"] is False and build["ftz"] is False
                and build["prec_div"] is True and build["prec_sqrt"] is True,
                "Unexpected CUDA arithmetic flags")
    return engine


def field_inventory(run, manifest):
    actual = set()
    for path in run.rglob("*"):
        require(not path.is_symlink() and (path.is_dir() or path.is_file()),
                f"Non-regular archive entry: {path.name}")
        if path.is_file():
            actual.add(path.relative_to(run).as_posix())
    actual.discard("manifest.json")
    entries = {}
    fields = {}
    field_bytes = 0
    for entry in manifest["artefacts"]:
        path = entry["path"]
        require(path in actual and path not in entries, f"Unexpected or duplicate archive entry: {path}")
        file = run / path
        require(file.stat().st_size == entry["size_bytes"] and agreement.digest(file) == entry["sha256"],
                f"Archive size or digest differs: {path}")
        field = path.startswith("fields/")
        require(entry["kind"] == ("field" if field else "other"), f"Incorrect archive kind: {path}")
        entries[path] = entry["sha256"]
        if field:
            fields[path] = entry["sha256"]
            field_bytes += entry["size_bytes"]
    require(entries.keys() == actual == fields.keys() | examples.NON_FIELDS | {RESOLVED},
            "Incomplete or unexpected archive inventory")
    require(field_bytes == manifest["resources"]["field_bytes"], "Incorrect field byte total")
    require(entries[RESOLVED] == manifest["resolved_study_sha256"], "Resolved study digest differs")
    return fields


def check_archive(run, manifest, study, target):
    """Return observed comparison metadata and chunk paths of a verified archive."""
    require(RUN_ID.fullmatch(manifest["run_id"]) and manifest["run_id"] == run.name,
            "Invalid archive run identity")
    require(run.is_dir() and not run.is_symlink(), "Invalid run archive directory")
    archive_manifest = run / "manifest.json"
    require(archive_manifest.is_file() and not archive_manifest.is_symlink(), "Invalid manifest file")
    require(examples.read_json(archive_manifest.read_bytes()) == manifest, "Stored manifest differs")
    require(manifest["schema_version"] == 1 and manifest["model"] == "swe_2d"
            and manifest["state"] == "completed" and manifest["exit_code"] == 0,
            "Expected a completed v1 hydraulic run")
    timestamps = manifest["timestamps"]
    require(timestamps["queued_at"] <= timestamps["started_at"] <= timestamps["finished_at"],
            "Invalid run timestamps")
    engine = engine_identity(manifest, target)
    fields = field_inventory(run, manifest)
    require(manifest["inputs"] == [] and examples.read_json((run / RESOLVED).read_bytes()) == study,
            "Expected the request to resolve to the same embedded study")
    domain = study["domain"]
    require(manifest.get("terrain_metadata") == domain.get("terrain_metadata"),
            "Archived terrain metadata differs from the study")
    grid = domain["grid"]
    nx, ny = grid["columns"], grid["rows"]
    dx = grid["cell_width_m"]
    require(grid["row_order"] == "north_to_south" and grid["origin_corner"] == "north_west"
            and grid["axis_order"] == "easting_northing" and grid["pixel_registration"] == "cell_corner"
            and grid["missing_data"] == "reject" and dx == grid["cell_height_m"],
            "Expected a north-first, cell-corner metric grid with square cells")
    numerics = study["numerics"]
    workers, gravity, dry_depth = (numerics[key] for key in ("threads", "gravity", "dry_depth"))
    require(manifest["resources"]["cpu_threads"] == engine["threads"] == workers,
            "Archived worker count differs from the request")
    diagnostics = manifest["diagnostics"]
    warnings = manifest["warnings"]
    duration, period = study["conditions"]["duration_s"], study["outputs"]["every_steps"]
    frames = duration // period + 1
    times = examples._schedule(run, study, frames, diagnostics["elapsed_s"], warnings)
    examples._diagnostics(run, nx, ny, times, diagnostics)
    balance = examples._balance(diagnostics, warnings)
    paths = examples._field_paths(run, nx, ny, frames, fields)
    metadata = dict(nx=nx, ny=ny, dx=dx, gravity=gravity, dry_depth=dry_depth, times=times,
                    steps=diagnostics["step_count"], workers=workers, balance=balance)
    return metadata, paths


def iter_frames(run, paths, metadata):
    """Yield south-first h, qx and qy in SI units, preserving velocity signs."""
    ordered = [paths[name] for name in examples.FIELDS]
    for chunks in zip(*ordered, strict=True):
        yield examples._frame(run, chunks, metadata["nx"], metadata["ny"], metadata["dry_depth"])


def read_frames(run, paths, metadata):
    return np.stack(list(iter_frames(run, paths, metadata)))


def frozen_case(reference, key):
    """Verify the repository pins and return the frozen field array and metadata."""
    pins = agreement.read(agreement.PINS)
    require(agreement.freeze(reference) == pins, "CPU reference differs from independent pins")
    original = agreement.read(reference / "manifest.json")["cases"][key]
    return agreement.fields(reference, key, original), original


def compare_case(key, reference, values, metadata):
    """Apply the unchanged per-case D5 numerical limits to observed product fields."""
    original, meta = frozen_case(reference, key)
    trial = metadata
    if key in agreement.errors.CLOSED_CASES:
        expected = {field: 0.0 for field in examples.VOLUMES}
        expected.update({name: None for name in examples.WARNINGS})
        require(metadata["balance"] == expected, "Closed case recorded boundary flux or warnings")
        trial = {**metadata, "balance": None}
    with np.errstate(over="raise", divide="raise", invalid="raise"):
        return agreement.errors.compare(key, original, values, meta, trial, agreement.CONFIG["limits"])

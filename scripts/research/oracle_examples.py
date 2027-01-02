"""Import the four D5-1 plain CPU example archives without running HydroFlow.

Pass the raw directory containing protocol.json, report.json, the frozen requests
and runs/<case>-plain. Pass an existing output directory for the four .npy files.
The arrays use (time, h/qx/qy, y, x), binary64 SI units, south first and west
first. Discharge per unit width (m²/s) is reconstructed as depth (m) times
archived velocity (m/s), with the rounding of that conversion. Dry cells
(h <= dry_depth) have zero discharge. The exclusion mask applies to readings
and the exported fields include the entire computational grid.

The input SHA-256 identifies canonical.json as supplied to the CLI. Provenance
also records the resolved-study digest. Times are elapsed seconds since the
study start. The step count is the total number of accepted solver updates.
Balance volumes are the final cumulative manifest values. First event times
are the elapsed seconds recorded in D2-verified warnings, or None when absent.
"""

import csv
import gzip
from hashlib import sha256
from itertools import groupby
import math
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory

import numpy as np

if __package__:
    from . import check_scaling as scaling
else:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import check_scaling as scaling

TIMING = scaling.ROOT / "validation/reports/gates/d5/cpu-timing.json"
FIELDS = {"depth": "m", "velocity_east": "m/s", "velocity_north": "m/s"}
DIMENSIONS = {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}}
VOLUMES = ("inflow_m3", "outflow_m3", "backflow_m3")
WARNINGS = {
    "first_backflow_s": ("Free outflow admitted backflow",
                         "Review the outlet prescription and diagnostics.backflow_m3."),
    "first_approximate_outflow_s": ("Free outflow used approximate critical or subcritical extrapolation",
                                    "The result may depend on the initial water. Review it."),
}
NON_FIELDS = {"diagnostics/maxima.json", "events.jsonl", "series.csv"}
# Runs archived before 2027-01-02 end with this advice instead.
FORMER_ADVICE = "Review the outlet prescription."
RESOLVED = "study.resolved.json"

require = scaling.require
number = scaling.number
read_json = scaling.read_json


def _pinned(path, digest):
    data = path.read_bytes()
    require(sha256(data).hexdigest() == digest, f"Digest mismatch: {path.name}")
    return data


def _inputs(raw, name, case, workers, resolved):
    for count, pin in case["requests"].items():
        filename = "canonical.json" if int(count) == workers else f"{count}-workers.json"
        require(pin["path"] == filename, f"Unexpected request path for {count} workers")
        request = read_json(_pinned(raw / name / filename, pin["sha256"]))
        expected = {**resolved, "numerics": {**resolved["numerics"], "threads": int(count)}}
        require(request == expected, f"Request for {count} workers differs from the resolved study")


def _archive(run, manifest, reported, reference):
    entries = {}
    actual = set()
    for path in run.rglob("*"):
        require(not path.is_symlink() and (path.is_dir() or path.is_file()),
                f"Expected a regular archive entry: {path.name}")
        if path.is_file():
            actual.add(path.relative_to(run).as_posix())
    expected = {**reported["archive_payload"], RESOLVED: reported["resolved_sha256"]}
    fields = reference["field_hashes"]
    require(expected == {**fields, **{key: expected[key] for key in NON_FIELDS | {RESOLVED}}},
            "Unexpected archive entries in the timing report")
    require(actual == set(expected) | {"manifest.json"}, "Archive file inventory differs from the report")
    field_bytes = 0
    for entry in manifest["artefacts"]:
        path = entry["path"]
        require(path in expected and path not in entries and entry["sha256"] == expected[path],
                f"Unexpected, duplicate or unpinned manifest entry: {path}")
        field = path in fields
        require(entry["kind"] == ("field" if field else "other"), f"Incorrect archive entry kind: {path}")
        size = entry["size_bytes"]
        file = run / path
        require(scaling.integer(size) and file.stat().st_size == size,
                f"Incorrect archive entry size: {path}")
        entries[path] = file
        _pinned(file, entry["sha256"])
        if field:
            field_bytes += size
    require(entries.keys() == expected.keys(), "Incomplete manifest inventory")
    require(field_bytes == manifest["resources"]["field_bytes"] == reported["field_bytes"],
            "Field byte totals differ")


def _balance(diagnostics, warnings):
    balance = {key: diagnostics[key] for key in VOLUMES}
    require(all(map(number, balance.values())), "Invalid cumulative balance")
    require(balance["backflow_m3"] <= balance["inflow_m3"], "Backflow exceeds cumulative inflow")
    for key, (message, advice) in WARNINGS.items():
        ending = f"(?:{re.escape(advice)}|{re.escape(FORMER_ADVICE)})"
        pattern = rf"{re.escape(message)} from t=([0-9]+(?:\.[0-9]+)?e[+-]?[0-9]+) s\. {ending}"
        matches = [match[1] for warning in warnings if (match := re.fullmatch(pattern, warning))]
        require(len(matches) <= 1, f"Duplicate warning for {key}")
        time = float(matches[0]) if matches else None
        require(time is None or (number(time) and time <= diagnostics["elapsed_s"]),
                f"Invalid warning time for {key}")
        balance[key] = time
    require((balance["backflow_m3"] > 0) == (balance["first_backflow_s"] is not None),
            "Backflow budget and first warning disagree")
    return balance


def _geometry(study, nx, ny):
    domain = study["domain"]
    grid = domain["grid"]
    dx = grid["cell_width_m"]
    require(grid["columns"] == nx and grid["rows"] == ny, "Study dimensions differ from D5")
    require(number(dx) and dx > 0 and grid["cell_height_m"] == dx, "Expected square metric cells")
    require(grid["origin_corner"] == "north_west" and grid["row_order"] == "north_to_south"
            and grid["axis_order"] == "easting_northing" and grid["pixel_registration"] == "cell_corner"
            and grid["missing_data"] == "reject", "Unexpected study grid registration")
    mask = domain["exclusion_mask"]
    require(mask["registration"] == {"kind": "registered", "grid": grid,
                                      "projected_crs": domain["projected_crs"]},
            "Applicability mask was registered to a different grid")
    flags = mask["excluded"]
    require(len(flags) == nx * ny and all(type(flag) is bool for flag in flags),
            "Incorrect applicability mask")
    return float(dx), sum(flags)


def _schedule(run, study, frames, elapsed, warnings):
    outputs = study["outputs"]
    expected = [{"name": field, "unit": unit, "dimensions": DIMENSIONS} for field, unit in FIELDS.items()]
    require(outputs["fields"] == expected, "Unexpected study fields or units")
    conditions = study["conditions"]
    duration = conditions["duration_s"]
    period = outputs["every_steps"]
    require(scaling.integer(duration) and duration == elapsed and scaling.integer(period)
            and duration % period == 0 and frames == duration // period + 1,
            "Unexpected study output schedule")
    time = {"frame_count": frames, "period_s": period, "start_time_utc": conditions["start_time_utc"]}
    domain = study["domain"]
    group = {"zarr_format": 3, "node_type": "group", "attributes": {
        "grid": domain["grid"], "projected_crs": domain["projected_crs"],
        "vertical_datum": domain["vertical_datum"], "time": time}}
    require(read_json((run / "fields/zarr.json").read_bytes()) == group,
            "Field registration or output schedule differs from the study")
    times = list(range(0, duration + 1, period))
    events = [read_json(line) for line in (run / "events.jsonl").read_bytes().splitlines()]
    progress = [event for event in events if "warning" not in event]
    require(progress == [{"elapsed_s": time, "step": time, "total_steps": duration} for time in times],
            "Progress events differ from the field times")
    require([event["warning"] for event in events if "warning" in event] == warnings,
            "Warning events differ from the manifest")
    return list(map(float, times))


def _diagnostics(run, nx, ny, times, diagnostics):
    maxima = read_json((run / "diagnostics/maxima.json").read_bytes())
    require(maxima["nx"] == nx and maxima["ny"] == ny, "Diagnostic maxima dimensions differ")
    for key in ("max_bed_step_ratio", "max_froude"):
        values = maxima[key]
        require(len(values) == nx * ny and all(map(number, values)), f"Invalid maxima: {key}")
    previous = -1
    seen_times = []
    sample = {}
    with (run / "series.csv").open(newline="", encoding="utf-8") as source:
        reader = csv.reader(source)
        require(next(reader) == ["elapsed_s", "name", "value"], "Unexpected diagnostics series header")
        for time, rows in groupby(reader, lambda row: float(row[0])):
            seen_times.append(time)
            values = [(name, float(value)) for _, name, value in rows]
            sample = dict(values)
            expected = diagnostics.keys() - {"elapsed_s"}
            if time == 0:
                expected -= {"min_dt_s", "median_dt_s"}
            require(len(values) == len(sample) and sample.keys() == expected
                    and all(map(math.isfinite, sample.values())),
                    "Invalid diagnostics series sample")
            steps = sample["step_count"]
            require(steps.is_integer() and previous < steps <= diagnostics["step_count"],
                    "Diagnostic step counts must increase")
            previous = steps
    require(seen_times == times and {**sample, "elapsed_s": times[-1]} == diagnostics,
            "Diagnostics series differs from the manifest")


def _field_paths(run, nx, ny, frames, field_hashes):
    paths = {}
    inventory = {"fields/zarr.json"}
    for field, unit in FIELDS.items():
        base = f"fields/{field}"
        metadata = f"{base}/zarr.json"
        expected = {
            "zarr_format": 3, "node_type": "array", "data_type": "float64", "fill_value": "NaN",
            "shape": [frames, ny, nx], "dimension_names": ["time", "y", "x"],
            "chunk_grid": {"name": "regular", "configuration": {"chunk_shape": [1, ny, nx]}},
            "chunk_key_encoding": {"name": "default", "configuration": {"separator": "/"}},
            "codecs": [{"name": "bytes", "configuration": {"endian": "little"}},
                       {"name": "gzip", "configuration": {"level": 6}}],
            "attributes": {"units": unit, "field_dimensions": DIMENSIONS},
        }
        require(read_json((run / metadata).read_bytes()) == expected, f"Unexpected field layout: {field}")
        paths[field] = [f"{base}/c/{index}/0/0" for index in range(frames)]
        inventory.update([metadata, *paths[field]])
    require(inventory == field_hashes.keys(), "Field chunks do not cover the expected time and grid axes")
    return paths


def _frame(run, paths, nx, ny, dry_depth):
    data = []
    for path in paths:
        raw = gzip.decompress((run / path).read_bytes())
        require(len(raw) == nx * ny * 8, f"Incorrect decoded chunk size: {path}")
        values = np.frombuffer(raw, dtype="<f8").reshape(ny, nx)
        require(np.isfinite(values).all(), f"Unexpected missing or non-finite value: {path}")
        data.append(values)
    depth, east, north = data
    require((depth >= 0).all(), "Negative depth in field")
    dry = depth <= dry_depth
    require(not np.any(east[dry]) and not np.any(north[dry]), "Nonzero velocity in dry cells")
    qx, qy = depth * east, depth * north
    require(np.isfinite(qx).all() and np.isfinite(qy).all(), "Non-finite reconstructed discharge")
    return np.stack((depth, qx, qy))[:, ::-1]


def _export_case(raw, array, name, case, reported):
    pin = case["d2_reference"]
    reference = read_json(_pinned(scaling.ROOT / pin["path"], pin["sha256"]))["runs"][pin["label"]]
    workers = reported["requested_workers"]
    run_id = reported["run_id"]
    require(re.fullmatch(r"run-[0-9a-f]+-[0-9a-f]+-[0-9a-f]+", run_id), "Invalid published run ID")
    plain = raw / "runs" / f"{name}-plain"
    require(read_json((plain / "sample.json").read_bytes()) == reported, "Plain sample differs from report")
    run = plain / "runs" / run_id
    manifest_bytes = (run / "manifest.json").read_bytes()
    manifest = read_json(manifest_bytes)
    require(manifest == read_json((plain / "stdout.json").read_bytes()), "CLI and stored manifests differ")
    require(manifest["state"] == "completed" and manifest["exit_code"] == 0
            and manifest["model"] == "swe_2d" and manifest["schema_version"] == 1
            and manifest["run_id"] == run_id, "Expected the completed hydraulic manifest")
    require(manifest["engine"] == reported["engine"] and manifest["resources"]["cpu_threads"] == workers,
            "Manifest engine or worker count differs from the report")
    diagnostics = manifest["diagnostics"]
    require(diagnostics == reference["diagnostics"] and manifest["warnings"] == reference["warnings"],
            "Manifest diagnostics or warnings differ from D2")
    resolved = manifest["resolved_study_sha256"]
    require(resolved == reported["resolved_sha256"] == reference["study"], "Resolved study digest differs")
    study = read_json(_pinned(run / RESOLVED, resolved))
    require(manifest["inputs"] == [] and manifest["terrain_metadata"] == study["domain"]["terrain_metadata"],
            "Manifest inputs or terrain metadata differ from the embedded study")
    _inputs(raw, name, case, workers, study)
    _archive(run, manifest, reported, reference)

    nx, ny = case["dimensions"]["columns"], case["dimensions"]["rows"]
    dx, excluded = _geometry(study, nx, ny)
    gravity, dry_depth = (study["numerics"][key] for key in ("gravity", "dry_depth"))
    require(number(gravity) and gravity > 0 and number(dry_depth) and dry_depth > 0,
            "Invalid gravity or dry depth")
    require(study["numerics"]["threads"] == workers, "Resolved worker count differs from the manifest")
    frames = reported["frames"]
    times = _schedule(run, study, frames, diagnostics["elapsed_s"], manifest["warnings"])
    _diagnostics(run, nx, ny, times, diagnostics)
    balance = _balance(diagnostics, manifest["warnings"])
    paths = _field_paths(run, nx, ny, frames, reference["field_hashes"])
    output = np.lib.format.open_memmap(array, mode="w+", dtype=np.float64, shape=(frames, 3, ny, nx))
    for index, frame_paths in enumerate(zip(*paths.values(), strict=True)):
        output[index] = _frame(run, frame_paths, nx, ny, dry_depth)
    output.flush()
    initial_depth = study["conditions"]["initial"]["depth_m"]
    require(np.array_equal(output[0, 0, ::-1, :].ravel(), initial_depth),
            "Initial field does not match the stored study row order")
    return {
        "nx": nx, "ny": ny, "dx": dx, "gravity": float(gravity), "dry_depth": float(dry_depth),
        "times": times, "steps": diagnostics["step_count"], "balance": balance,
        "input_sha256": reported["request_sha256"], "workers": workers,
        "provenance": {
            "run_id": run_id, "commit": reported["engine"]["commit"], "resolved_study_sha256": resolved,
            "manifest_sha256": sha256(manifest_bytes).hexdigest(), "d2_reference": pin,
            "excluded_reading_cells": excluded,
        },
    }


def export(raw: Path, output: Path) -> dict:
    """Verify the pinned D5-1 evidence, save <case>.npy, and return metadata by case."""
    timing = read_json(TIMING.read_bytes())
    protocol_path = raw / "protocol.json"
    report_path = raw / "report.json"
    protocol = read_json(_pinned(protocol_path, timing["protocol_sha256"]))
    report = read_json(_pinned(report_path, timing["report_sha256"]))
    require(scaling.check_scaling(protocol_path, report_path, timing["protocol_sha256"]) == timing,
            "Raw scaling summary differs from the pinned CPU timing report")
    metadata = {}
    with TemporaryDirectory(dir=output) as temp:
        staging = Path(temp)
        for name in scaling.CASES:
            try:
                metadata[name] = _export_case(raw, staging / f"{name}.npy", name,
                                              protocol["cases"][name], report["controls"][name])
            except (OSError, ValueError, KeyError, TypeError) as error:
                raise ValueError(f"{name}: {error}") from error
        for array in staging.iterdir():
            array.replace(output / array.name)
    return metadata

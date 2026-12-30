#!/usr/bin/env python3
"""Check local SWE study capacity through the shipped CLI and CPU worker."""

import argparse
from dataclasses import dataclass
import gzip
import hashlib
import json
from pathlib import Path
import struct
import subprocess


ROOT = Path(__file__).resolve().parents[2]
REYRAN_PIN = Path("validation/reports/gates/r0/reyran-vallee-mer.json")
CELL_LIMIT = 240_000
CELL_INTERVAL_LIMIT = 24_000_000
INVALID_STUDY = 3
CELL_ERROR = f"model swe_2d permits at most {CELL_LIMIT} grid cells"
SCHEDULE_ERROR = f"model swe_2d permits at most {CELL_INTERVAL_LIMIT} grid cells times output intervals"
FETCH_ERROR = "extent falls outside registered IGN LiDAR HD coverage"


@dataclass(frozen=True)
class Case:
    name: str
    columns: int
    rows: int
    duration_s: int
    output_period_s: int
    refusal: str | None = None
    validate_only: bool = False

    @property
    def cells(self):
        return self.columns * self.rows


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def save_json(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n", encoding="utf-8")


def build_study(case):
    zero = [0] * case.cells
    boundaries = [
        {"edge": edge, "start_index": 0, "end_index_exclusive": count, "condition": {"kind": "wall"}}
        for edge, count in (("north", case.columns), ("east", case.rows),
                            ("south", case.columns), ("west", case.rows))
    ]
    numerics = {"gravity": 9.81, "cfl": 0.5, "dry_depth": 1e-6, "threads": 1}
    if case.refusal is not None:
        # Bound worker integration if a future CLI unexpectedly accepts the study.
        numerics["max_runtime_ms"] = 1000
    return {
        "schema_version": 1,
        "name": f"Synthetic CPU capacity probe {case.name}",
        "model": "swe_2d",
        "domain": {
            "projected_crs": {"epsg": 2154},
            "vertical_datum": {"kind": "unknown"},
            "grid": {
                "columns": case.columns, "rows": case.rows,
                "origin_easting_m": 700000, "origin_northing_m": 6600000,
                "origin_corner": "north_west", "pixel_registration": "cell_corner",
                "axis_order": "easting_northing", "row_order": "north_to_south",
                "cell_width_m": 10, "cell_height_m": 10, "missing_data": "reject",
            },
            "terrain": {"kind": "grid", "elevation_m": zero},
        },
        "conditions": {
            "start_time_utc": "2026-01-01T00:00:00Z",
            "duration_s": case.duration_s,
            "boundaries": boundaries,
            "initial": {"depth_m": [1] * case.cells, "qx_m2_s": zero, "qy_m2_s": zero},
        },
        "numerics": numerics,
        "outputs": {
            "every_steps": case.output_period_s,
            "fields": [
                {"name": field, "unit": unit,
                 "dimensions": {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}}}
                for field, unit in (("depth", "m"), ("velocity_east", "m/s"), ("velocity_north", "m/s"))
            ],
        },
    }


def invoke(cli, directory, label, arguments):
    stdout = directory / f"{label}.stdout"
    stderr = directory / f"{label}.stderr"
    with stdout.open("wb") as out, stderr.open("wb") as err:
        process = subprocess.run([cli, *arguments], cwd=directory, stdout=out, stderr=err, check=False)
    return {
        "arguments": arguments, "exit_code": process.returncode,
        "stdout_bytes": stdout.stat().st_size, "stderr": stderr.read_text(encoding="utf-8"),
    }


def verify_control(cli, directory, case, observed):
    manifest = json.loads((directory / "cli.stdout").read_bytes())
    run_id = manifest["run_id"]
    archive = directory / "runs" / run_id
    inspected = observed["inspect"] = invoke(cli, directory, "inspect", ["--root", "runs", "inspect", run_id])
    fields = archive / "fields"
    metadata = json.loads((fields / "zarr.json").read_bytes())["attributes"]
    events = [json.loads(line) for line in (archive / "events.jsonl").read_text().splitlines()]
    elapsed_s = max(event["elapsed_s"] for event in events)
    lake_at_rest = all(
        gzip.decompress((fields / field / f"c/{frame}/0/0").read_bytes())
        == struct.pack("<d", value) * case.cells
        for frame in (0, 1)
        for field, value in (("depth", 1), ("velocity_east", 0), ("velocity_north", 0))
    )
    observed.update(
        model=manifest["model"], state=manifest["state"], engine=manifest["engine"],
        cpu_threads=manifest["resources"]["cpu_threads"], elapsed_simulated_s=elapsed_s,
        frames=metadata["time"]["frame_count"], field_bytes=manifest["resources"]["field_bytes"],
        archived_columns=metadata["grid"]["columns"], archived_rows=metadata["grid"]["rows"],
        both_frames_lake_at_rest=lake_at_rest,
    )
    return (
        inspected["exit_code"] == 0 and manifest["state"] == "completed" and manifest["exit_code"] == 0
        and manifest["model"] == "swe_2d" and manifest["engine"]["precision"] == "f64"
        and observed["cpu_threads"] == 1 and observed["frames"] == 2
        and (observed["archived_columns"], observed["archived_rows"]) == (case.columns, case.rows)
        and elapsed_s == case.duration_s and lake_at_rest
    )


def check_case(cli, output, case):
    directory = output / case.name
    directory.mkdir()
    study = directory / "study.json"
    study.write_text(json.dumps(build_study(case), separators=(",", ":")) + "\n", encoding="utf-8")
    interval_count = case.duration_s // case.output_period_s
    expected_exit = INVALID_STUDY if case.refusal else 0
    expected = {"exit_code": expected_exit}
    if case.refusal:
        expected.update(validation_diagnostic=case.refusal, store_created=False)
    elif not case.validate_only:
        expected.update(state="completed", cpu_threads=1, frames=2, both_frames_lake_at_rest=True)
    report = {
        "name": case.name, "columns": case.columns, "rows": case.rows, "cells": case.cells,
        "duration_s": case.duration_s, "output_period_s": case.output_period_s,
        "cell_intervals": case.cells * interval_count,
        "study_bytes": study.stat().st_size, "study_sha256": sha256(study),
        "expected": expected,
        "passed": False,
    }
    arguments = ["validate", "study.json"] if case.validate_only else ["--root", "runs", "run", "study.json"]
    observed = report["observed"] = invoke(cli, directory, "cli", arguments)
    observed["store_created"] = (directory / "runs").exists()
    if case.refusal:
        report["passed"] = (
            observed["exit_code"] == expected_exit and observed["stdout_bytes"] == 0
            and observed["stderr"].strip() == f"hydroflow: study.json: Correct the study: {case.refusal}"
            and not observed["store_created"]
        )
    elif case.validate_only:
        report["passed"] = observed["exit_code"] == 0 and observed["stdout_bytes"] > 0
    elif observed["exit_code"] == 0:
        try:
            report["passed"] = verify_control(cli, directory, case, observed)
        except (OSError, ValueError, KeyError) as error:
            observed["archive_verification_error"] = str(error)
    return report


def check_valley_fetch(cli, output, pinned):
    directory = output / "valley-terrain-coverage"
    directory.mkdir()
    west, south, size = pinned["x0"], pinned["y0"], pinned["dx"]
    east, north = west + pinned["nx"] * size, south + pinned["ny"] * size
    arguments = ["fetch-terrain", "unused-cache", *map(str, (west, south, east, north, size))]
    observed = invoke(cli, directory, "cli", arguments)
    observed["cache_created"] = (directory / "unused-cache").exists()
    return {
        "name": directory.name,
        "expected": {"exit_code": 1, "terrain_diagnostic": FETCH_ERROR, "cache_created": False},
        "observed": observed, "passed": (
            observed["exit_code"] == 1 and observed["stdout_bytes"] == 0
            and observed["stderr"].strip() == f"hydroflow: {FETCH_ERROR}" and not observed["cache_created"]
        ),
    }


def size_bounds(cells, frame_count):
    # Each of four inline arrays requires at least N one-byte values and N-1 commas.
    # Each decoded array member is a binary64 sample. Three binary64 fields per frame.
    return {
        "cells": cells, "frame_count": frame_count, "minimum_inline_json_bytes": 8 * cells - 4,
        "decoded_array_sample_bytes": 32 * cells, "raw_field_frame_bytes": 24 * cells,
        "raw_field_bytes": 24 * cells * frame_count, "exceeds_product_cell_limit": cells > CELL_LIMIT,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__, epilog=(
        "Build first with cargo build --frozen --release -p hydroflow-cli -p hydroflow-app --bins. "
        "The report and subprocess transcripts are written to a new output directory."
    ))
    parser.add_argument("--cli", type=Path, required=True,
                        help="built hydroflow with hydroflow-runner alongside")
    parser.add_argument("--output", type=Path, required=True, help="new directory for diagnostic evidence")
    args = parser.parse_args()
    if subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT):
        parser.error("Use a clean checkout for measurements")
    cli, output = args.cli.resolve(), args.output.resolve()
    worker = cli.with_name("hydroflow-runner")
    if not cli.is_file() or not worker.is_file():
        parser.error("provide built hydroflow and hydroflow-runner binaries")
    output.mkdir(parents=True, exist_ok=False)
    pinned = json.loads((ROOT / REYRAN_PIN).read_bytes())["variantes"]["ref"]["cas_source"]
    valley_duration_s = int(pinned["t_fin"])
    valley_period_s, cap_period_s = 60, 900
    cap_day_s = 24 * 3600
    checks = [check_valley_fetch(cli, output, pinned)]
    cases = (
        Case("supported-cpu", 600, 400, 1, 1),
        Case("first-blocked-cell-count", 2243, 107, 1, 1, CELL_ERROR),
        Case("first-blocked-at-600-columns", 600, 401, 1, 1, CELL_ERROR),
        Case("valley-geometry", pinned["nx"], pinned["ny"], valley_duration_s, valley_period_s, CELL_ERROR),
        Case("cap-laptop-geometry", 1000, 1000, cap_day_s, cap_period_s, CELL_ERROR),
        Case("schedule-at-limit", 20, 20, 60_000, 1, validate_only=True),
        Case("schedule-over-limit", 20, 20, 60_001, 1, SCHEDULE_ERROR),
    )
    checks.extend(check_case(cli, output, case) for case in cases)
    report = {
        "scope": ("Offline synthetic CPU study capacity and registered terrain coverage"
                  "; no runtime comparison"),
        "product_limits": {"cells": CELL_LIMIT, "cell_intervals": CELL_INTERVAL_LIMIT},
        "source_commit": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
        ).strip(),
        "cli_sha256": sha256(cli), "worker_sha256": sha256(worker),
        "reyran_source": {"path": str(REYRAN_PIN), "sha256": sha256(ROOT / REYRAN_PIN)},
        "checks": checks,
        "bounds": {
            "reyran_valley_10m": size_bounds(
                pinned["nx"] * pinned["ny"], 1 + valley_duration_s // valley_period_s
            ),
            "cap_targets_illustrative_output_period_s": cap_period_s,
            "cap_targets_simulated_s": cap_day_s,
            "cap_laptop_1m": size_bounds(1_000_000, 1 + cap_day_s // cap_period_s),
            "cap_gpu_10m_static_only": size_bounds(10_000_000, 1 + cap_day_s // cap_period_s),
            "cap_single_node_100m_static_only": size_bounds(100_000_000, 1 + cap_day_s // cap_period_s),
        },
        "passed": all(check["passed"] for check in checks),
    }
    save_json(output / "report.json", report)
    print(output / "report.json")
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

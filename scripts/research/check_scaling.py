#!/usr/bin/env python3
"""Check a complete D5 CPU timing report against its externally preserved freeze digest.

Read the protocol, report and checked-in D2 references. Print a compact JSON
summary on success, including any missed ordinary CLI targets.
"""

import argparse
import hashlib
import json
import math
import re
import sys
from datetime import datetime
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[2]
D2 = Path("validation/reports/gates/d2/examples")
CASES = {
    "bridge": ("bridge", "original"),
    "reduced-inflow": ("bridge", "variant"),
    "gorge": ("gorge", "original"),
    "rougher": ("gorge", "variant"),
}
SITE_PROFILES = {"bridge": (60, 24, 1, None), "gorge": (400, 600, 22, 60)}
ORDER = [1, 22, 22, 1]
ACCOUNTED = ("hydraulic_preparation", "setup", "solver", "observer", "teardown",
             "final_diagnostics", "archive", "other_worker")
STAGES = (*ACCOUNTED, "archive_inside_observer", "worker", "cli_wall", "cli_and_worker_completion")
NS_PER_S = 1_000_000_000


def require(condition, message):
    if not condition:
        raise ValueError(message)


def json_object(pairs):
    value = dict(pairs)
    require(len(value) == len(pairs), "Duplicate JSON object key")
    return value


def read_json(data):
    value = json.loads(data, object_pairs_hook=json_object)
    require(isinstance(value, dict), "Expected a JSON object")
    return value


def matches_digest(value):
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value) is not None


def integer(value, minimum=1):
    return type(value) is int and value >= minimum


def number(value, minimum=0):
    return type(value) in (int, float) and math.isfinite(value) and value >= minimum


def same_metric(value, expected, key):
    require(number(value) and math.isclose(value, expected, rel_tol=1e-12, abs_tol=0),
            f"Incorrect {key}")


def timestamp(value):
    result = datetime.fromisoformat(value)
    require(result.utcoffset() is not None and result.utcoffset().total_seconds() == 0,
            "Expected a UTC timestamp")
    return result


def check_series(protocol, report, freeze):
    require(report["passed"] is True, "Incomplete measurement report")
    require(report["protocol_sha256"] == freeze, "Report protocol digest differs from the freeze")
    commit = protocol["commit"]
    require(re.fullmatch(r"[0-9a-f]{40}", commit) and report["commit"] == commit,
            "Report commit differs from an exact frozen commit")
    require(protocol["build_profile"] == "release", "Expected release builds")
    require(protocol["affinity"] == report["affinity"] == list(range(22))
            and all(type(cpu) is int for cpu in protocol["affinity"] + report["affinity"])
            and protocol["nice"] == report["nice"] == 10,
            "Incorrect reference affinity or niceness")
    require(protocol["case_order"] == list(CASES) and protocol["sample_order"] == ORDER
            and all(integer(workers) for workers in protocol["sample_order"]), "Incorrect frozen order")
    require(integer(protocol["timeout_s"]) and protocol["timeout_s"] <= 3600, "Incorrect CLI timeout")
    require(number(protocol["preflight_wall_s"]), "Invalid preflight wall time")
    require(timestamp(protocol["frozen_at_utc"]) <= timestamp(report["started_at_utc"])
            <= timestamp(report["finished_at_utc"]), "Incorrect freeze or measurement timestamps")
    require(isinstance(report["kernel"], str) and report["kernel"].strip(), "Missing kernel version")
    for key in ("controls", "runs", "speedups_one_to_n"):
        require(isinstance(report[key], dict) and set(report[key]) == set(CASES), f"Incorrect cases in {key}")
    require(isinstance(protocol["cases"], dict) and set(protocol["cases"]) == set(CASES),
            "Incorrect frozen cases")

    names = ("hydroflow", "hydroflow-runner")
    binaries = protocol["binaries"]
    require(set(binaries) == {"plain", "measured"}, "Incorrect binary build inventory")
    digests = {build: {name: pin["sha256"] for name, pin in pins.items()} for build, pins in binaries.items()}
    for build, hashes in digests.items():
        require(set(hashes) == set(names) and all(matches_digest(digest) for digest in hashes.values()),
                f"Invalid binary digests for {build}")
    require(all(digests["plain"][name] != digests["measured"][name] for name in names),
            "Expected distinct plain and instrumented binaries")
    return digests


def check_requests(case, reference, columns, rows, workers, target):
    dimensions = case["dimensions"]
    require(dimensions == {"columns": columns, "rows": rows}, "Incorrect delivered dimensions")
    require(case["canonical_requested_threads"] == reference["engine"]["threads"] == workers,
            "Incorrect delivered worker count")
    require(case["site_execution_target_s"] == target, "Incorrect frozen site target")
    duration = reference["diagnostics"]["elapsed_s"]
    require(number(case["simulated_duration_s"], 1) and case["simulated_duration_s"] == duration,
            "Incorrect simulated duration")
    canonical = case["canonical_request"]
    pins = case["requests"]
    require(set(pins) == {"1", "22"}, "Expected frozen requests for 1 and 22 workers")
    require(pins[str(workers)] == {"path": "canonical.json", **canonical}
            and canonical["estimate"]["resolved_study_sha256"] == reference["study"],
            "Canonical request differs from the D2 study")
    fields = reference["field_hashes"]
    chunks = [path for path in fields if "/c/" in path]
    frames = {path.split("/c/", 1)[1].split("/", 1)[0] for path in chunks}
    for count, pin in pins.items():
        require(matches_digest(pin["sha256"]) and matches_digest(pin["estimate"]["resolved_study_sha256"]),
                f"Invalid request digests for {count} workers")
        require(number(pin["validate_s"]) and number(pin["estimate_s"]),
                f"Invalid preflight for {count} workers")
        estimate = pin["estimate"]
        workload = {"cells": columns * rows, "requested_threads": int(count),
                    "frames": len(frames), "chunks": len(chunks)}
        for key, value in workload.items():
            require(integer(estimate[key]) and estimate[key] == value,
                    f"Incorrect estimate {key} for {count} workers")
    one, many = pins["1"], pins["22"]
    require(one["path"] != many["path"] and one["sha256"] != many["sha256"]
            and one["estimate"]["resolved_study_sha256"] != many["estimate"]["resolved_study_sha256"],
            "Worker counts must reference distinct requests")


def check_sample(row, case, reference, commit, name, label, workers, timeout):
    pin = case["requests"][str(workers)]
    estimate = pin["estimate"]
    require(row["passed"] is True and "error" not in row, "Failed observation")
    require(row["case"] == name and row["label"] == label
            and integer(row["requested_workers"]) and row["requested_workers"] == workers,
            "Incorrect case, label or worker count in sample order")
    require(row["request_sha256"] == pin["sha256"]
            and row["resolved_sha256"] == estimate["resolved_study_sha256"], "Sample request digest differs")
    engine = row["engine"]
    require(engine["commit"] == commit and engine["precision"] == "f64"
            and integer(engine["threads"]) and engine["threads"] == workers, "Incorrect sample engine")
    require(engine["machine"] == reference["engine"]["machine"], "Incorrect reference machine")
    require(isinstance(engine["toolchain"], str) and engine["toolchain"].strip(), "Missing toolchain")
    require(isinstance(row["run_id"], str) and row["run_id"].strip(), "Missing archive run ID")

    expected_steps = reference["diagnostics"]["step_count"]
    require(integer(row["steps"]) and row["steps"] == expected_steps == reference["observed"]["steps"],
            "Accepted steps differ from D2")
    steps_and_storage = {
        "nominal_cell_updates": estimate["cells"] * expected_steps,
        "frames": estimate["frames"], "field_chunks": estimate["chunks"],
        "field_bytes": reference["observed"]["output_bytes"],
    }
    for key, value in steps_and_storage.items():
        require(integer(row[key]) and row[key] == value, f"Incorrect {key}")
    fields = reference["field_hashes"]
    require(row["field_hashes"] == fields, "Field inventory or digests differ from D2")
    payload = row["archive_payload"]
    require("study.resolved.json" not in payload
            and all(matches_digest(digest) for digest in payload.values())
            and {path: digest for path, digest in payload.items() if path.startswith("fields/")} == fields,
            "Field inventory or digests differ within the reported archive payload")

    wall = row["cli_wall_s"]
    require(number(wall) and 0 < wall <= timeout, "Invalid CLI wall time")
    target = case["site_execution_target_s"]
    if target is None:
        require("cli_wall_within_site_target" not in row, "Unexpected target on the bridge control")
    else:
        require(row["cli_wall_within_site_target"] is (wall <= target), "Incorrect site target result")


def measured_metrics(row, cells, plain):
    stages = row["stages_ns"]
    require(set(stages) == set(STAGES) and all(integer(value, 0) for value in stages.values()),
            "Invalid timing stages")
    solver, archive, worker = (stages[key] for key in ("solver", "archive", "worker"))
    cli, completion = stages["cli_wall"], stages["cli_and_worker_completion"]
    require(solver > 0 and cli > 0 and 0 < stages["archive_inside_observer"] <= archive
            and sum(stages[key] for key in ACCOUNTED) == worker <= completion and cli <= completion,
            "Inconsistent timing accounting")
    same_metric(row["cli_wall_s"], cli / NS_PER_S, "cli_wall_s")
    require(row["effective_workers_source"] == "Solver pool", "Missing effective worker count verification")
    rss = row["worker_peak_rss_bytes"]
    require(integer(rss) and rss % 1024 == 0, "Invalid worker peak RSS from VmHWM")
    workers = row["requested_workers"]
    throughput = row["nominal_cell_updates"] * NS_PER_S / solver
    metrics = {
        "archive_share_of_cli_wall": archive / cli,
        "archive_share_of_worker_wall": archive / worker,
        "nominal_cell_updates_per_s_per_worker": throughput / workers,
        "worker_peak_rss_bytes_per_cell": rss / cells,
    }
    if workers == plain["requested_workers"]:
        metrics["cli_wall_ratio_to_plain"] = (cli / NS_PER_S) / plain["cli_wall_s"]
    else:
        require("cli_wall_ratio_to_plain" not in row, "Overhead comparison requires equal worker counts")
    for key, value in metrics.items():
        same_metric(row[key], value, key)
    return {**metrics, "cli_wall_s": cli / NS_PER_S, "nominal_cell_updates_per_s": throughput,
            "worker_peak_rss_bytes": rss, **{f"{key}_ns": stages[key] for key in STAGES}}


def distributions(samples):
    summary = {}
    for key in samples[0]:
        values = [row[key] for row in samples]
        summary[key] = {"samples": values, "median": median(values)}
    return summary


def case_summary(name, case, report, timeout):
    group, variant = CASES[name]
    columns, rows, delivered, target = SITE_PROFILES[group]
    path = D2 / f"{group}-replay.json"
    pin = case["d2_reference"]
    require(pin["path"] == path.as_posix() and pin["label"] == variant, "Incorrect D2 reference selection")
    data = (ROOT / path).read_bytes()
    require(hashlib.sha256(data).hexdigest() == pin["sha256"], "D2 reference digest differs")
    reference = read_json(data)["runs"][variant]
    check_requests(case, reference, columns, rows, delivered, target)
    plain = report["controls"][name]
    commit = report["commit"]
    check_sample(plain, case, reference, commit, name, "plain", delivered, timeout)
    require(not {"stages_ns", "worker_peak_rss_bytes", "cli_wall_ratio_to_plain"}.intersection(plain),
            "Unexpected instrumented measures in the plain control")
    samples = report["runs"][name]
    require(isinstance(samples, list) and len(samples) == len(ORDER), "Expected four instrumented samples")
    counts = {"1": [], "22": []}
    cells = columns * rows
    for index, (workers, row) in enumerate(zip(ORDER, samples, strict=True), 1):
        try:
            check_sample(row, case, reference, commit, name, str(index), workers, timeout)
            expected_engine = {**plain["engine"], "threads": workers}
            require(row["engine"] == expected_engine, "Engine provenance differs from the plain control")
            require(row["archive_payload"] == plain["archive_payload"],
                    "Archive differs from the plain control")
            counts[str(workers)].append(measured_metrics(row, cells, plain))
        except (ValueError, KeyError, TypeError) as error:
            raise ValueError(f"Sample {index}: {error}") from error

    pairs = []
    reported_pairs = report["speedups_one_to_n"][name]
    require(isinstance(reported_pairs, list) and len(reported_pairs) == 2, "Expected two paired speedups")
    for serial, parallel, stated in zip(counts["1"], counts["22"], reported_pairs, strict=True):
        pair = {"solver": serial["solver_ns"] / parallel["solver_ns"],
                "cli": serial["cli_wall_ns"] / parallel["cli_wall_ns"]}
        require(set(stated) == set(pair), "Incorrect paired speedup fields")
        for key, value in pair.items():
            same_metric(stated[key], value, f"paired {key} speedup")
        pairs.append(pair)
    ids = [row["run_id"] for row in (plain, *samples)]
    instrumented = {}
    for count, metrics in counts.items():
        observations = [row for row in samples if row["requested_workers"] == int(count)]
        instrumented[count] = {"sample_labels": [row["label"] for row in observations],
                               "run_ids": [row["run_id"] for row in observations],
                               "metrics": distributions(metrics)}
    return {
        "dimensions": case["dimensions"], "cells": cells, "steps": plain["steps"],
        "simulated_duration_s": case["simulated_duration_s"],
        "nominal_cell_updates": plain["nominal_cell_updates"],
        "frames": plain["frames"], "field_chunks": plain["field_chunks"], "field_bytes": plain["field_bytes"],
        "d2_reference": pin,
        "requests": {count: {"sha256": r["sha256"],
                             "resolved_sha256": r["estimate"]["resolved_study_sha256"]}
                     for count, r in case["requests"].items()},
        "plain": {"run_id": plain["run_id"], "workers": delivered, "cli_wall_s": plain["cli_wall_s"],
                  "site_target_s": target, "within_site_target": plain.get("cli_wall_within_site_target")},
        "instrumented": instrumented,
        "speedup_one_to_22": distributions(pairs),
    }, ids, plain["engine"]["toolchain"], plain["engine"]["machine"]


def check_scaling(protocol_path, report_path, expected_protocol_sha256):
    require(matches_digest(expected_protocol_sha256),
            "Expected an externally preserved SHA-256 freeze digest")
    frozen_bytes = protocol_path.read_bytes()
    require(hashlib.sha256(frozen_bytes).hexdigest() == expected_protocol_sha256,
            "Protocol freeze digest mismatch")
    report_bytes = report_path.read_bytes()
    protocol, report = read_json(frozen_bytes), read_json(report_bytes)
    binaries = check_series(protocol, report, expected_protocol_sha256)
    cases = {}
    run_ids = set()
    toolchains = set()
    machines = set()
    for name in CASES:
        try:
            case, ids, toolchain, machine = case_summary(
                name, protocol["cases"][name], report, protocol["timeout_s"])
            require(len(set(ids)) == len(ids) and run_ids.isdisjoint(ids), "Duplicate archive run ID")
            cases[name] = case
            run_ids.update(ids)
            toolchains.add(toolchain)
            machines.add(machine)
        except (ValueError, KeyError, TypeError) as error:
            raise ValueError(f"{name}: {error}") from error
    require(len(toolchains) == len(machines) == 1, "Machine or toolchain differs between cases")
    return {
        "protocol_sha256": expected_protocol_sha256,
        "report_sha256": hashlib.sha256(report_bytes).hexdigest(),
        "commit": protocol["commit"], "binaries_sha256": binaries, "build_profile": protocol["build_profile"],
        "machine": machines.pop(), "toolchain": toolchains.pop(), "kernel": report["kernel"],
        "affinity": protocol["affinity"], "nice": protocol["nice"], "timeout_s": protocol["timeout_s"],
        "frozen_at_utc": protocol["frozen_at_utc"], "started_at_utc": report["started_at_utc"],
        "finished_at_utc": report["finished_at_utc"], "preflight_wall_s": protocol["preflight_wall_s"],
        "sample_order": ORDER, "case_order": list(CASES), "cases": cases,
        "method": {
            "cli_wall": "Launch through CLI exit after publication. Target status uses the plain run.",
            "worker": "Worker wall sums disjoint stages and other_worker. Worker exit can follow CLI exit.",
            "archive": "Archive includes archive_inside_observer. Observer excludes that subtotal.",
            "speedup": "Ratios for samples 1 over 2 and 4 over 3, with their median.",
            "throughput": "Cells times accepted steps divided by solver time. Per-worker rates divide by "
                          "logical workers. Face skipping and physical-core sharing affect this comparison.",
            "rss": "Linux worker peak RSS includes fixed overhead. RSS per cell is an aggregate ratio.",
            "environment": "Local CPU, storage and scheduling. Uncontrolled thermal state. Terrain "
                           "preparation timing and CAP-1 have separate evidence.",
            "scope": "The launcher verifies archive completion, diagnostics, warnings and raw worker logs. "
                     "This check uses the resulting JSON records and pinned D2 references.",
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("protocol", type=Path, help="frozen protocol.json")
    parser.add_argument("report", type=Path, help="completed report.json")
    parser.add_argument("--expected-protocol-sha256", required=True, help="digest preserved before timing")
    args = parser.parse_args()
    try:
        summary = check_scaling(args.protocol, args.report, args.expected_protocol_sha256)
        print(json.dumps(summary, separators=(",", ":"), sort_keys=True, allow_nan=False))
    except (OSError, ValueError, KeyError, TypeError, AttributeError, OverflowError) as error:
        sys.exit(f"Scaling check failed: {error}")


if __name__ == "__main__":
    main()

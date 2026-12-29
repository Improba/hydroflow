#!/usr/bin/env python3
"""Emit one local D1 measurement row as JSON. Run outside CI after building the CLI and worker."""

import argparse
import hashlib
import json
import os
import platform
import re
import statistics
import subprocess
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / ".work/measure"
FIXTURE = ROOT / "crates/hydroflow-model/examples/dummy.json"
SIDE = 256
STEPS = 32


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def build_study(path):
    study = json.loads(FIXTURE.read_text())
    study["domain"]["grid"].update(columns=SIDE, rows=SIDE)
    for boundary in study["conditions"]["boundaries"]:
        boundary["end_index_exclusive"] = SIDE
    study["conditions"]["duration_s"] = STEPS * study["numerics"]["time_step_s"]
    study["outputs"]["every_steps"] = STEPS
    path.write_text(json.dumps(study) + "\n")


def timed(command, directory, env, *, cpu=None, expected_exit=0):
    """Measure elapsed wall time and, for the dummy CLI, its Linux maximum RSS."""
    directory.mkdir()
    with (directory / "stdout").open("w") as stdout, (directory / "stderr").open("w") as stderr:
        if cpu is not None:
            rss_file = directory / "rss-kib"
            command = ["taskset", "-c", str(cpu), "/usr/bin/time", "-f", "%M", "-o", rss_file, *command]
        start = time.perf_counter()
        # The worker may finish publishing before it emits its timing line. Reading
        # through pipe EOF collects the worker's stderr even if the CLI has exited.
        result = subprocess.run(
            command, cwd=ROOT, env=env, stdout=stdout,
            stderr=subprocess.PIPE if cpu is not None else stderr,
            text=True, check=False,
        )
        elapsed = time.perf_counter() - start
        if result.stderr is not None:
            stderr.write(result.stderr)
    if result.returncode != expected_exit:
        error = f"{command[0]} exited {result.returncode}, expected {expected_exit}"
        raise ValueError(f"{error}. See {directory}")
    sample = {"wall_s": elapsed}
    if cpu is not None:
        sample["peak_rss_bytes"] = int(rss_file.read_text()) * 1024
    return sample


def output_nanos(stderr, wall_s):
    records = [line for line in stderr.splitlines() if line.startswith("hydroflow-output-nanos=")]
    record = re.fullmatch(r"hydroflow-output-nanos=([1-9][0-9]*)", records[0]) if len(records) == 1 else None
    if not record:
        raise ValueError("Expected one positive worker output timing. "
                         "Build the CLI and worker with hydroflow-app/measure-output.")
    nanos = int(record[1])
    if nanos > wall_s * 1_000_000_000:
        raise ValueError("Worker output timing exceeds CLI wall time")
    return nanos


def run_dummy(cli, study, directory, env, cpu, commit):
    archives = directory / "runs"
    measurement_env = dict(env, HYDROFLOW_MEASURE_OUTPUT="1")
    sample = timed([cli, "--root", archives, "run", study], directory, measurement_env, cpu=cpu)
    manifest = json.loads((directory / "stdout").read_text())
    engine = manifest["engine"]
    if manifest["state"] != "completed" or manifest["resources"]["cpu_threads"] != 1:
        raise ValueError(f"Expected a completed single-threaded dummy run. See {directory}")
    if engine["commit"] != commit:
        raise ValueError("CLI manifest commit differs from git HEAD. Rebuild the binaries.")
    with (archives / manifest["run_id"] / "events.jsonl").open() as events:
        steps = [event["step"] for event in map(json.loads, events) if "warning" not in event]
    if steps != list(range(1, STEPS + 1)):
        raise ValueError(f"Expected {STEPS} contiguous completed dummy updates. See {directory}")
    cells = SIDE * SIDE
    nanos = output_nanos((directory / "stderr").read_text(), sample["wall_s"])
    sample.update(
        archive_output_ns=nanos,
        write_fraction=nanos / 1_000_000_000 / sample["wall_s"],
        cell_updates_s_per_core=cells * len(steps) / sample["wall_s"],
        peak_rss_bytes_per_cell=sample["peak_rss_bytes"] / cells,
    )
    return sample, engine


def median(samples):
    return {key: statistics.median(sample[key] for sample in samples) for key in samples[0]}


def smoke_sample(command, directory, env, report, *, expected_exit=0):
    sample = timed(command, directory, env, expected_exit=expected_exit)
    copy = directory / "report.json"
    copy.write_bytes(report.read_bytes())
    sample["report_sha256"] = sha256(copy)
    return sample


def run_smoke(binaries, cli, directory, env, count):
    wrapper = [ROOT / "scripts/validate.sh", "smoke"]
    xtask = binaries / "xtask"
    normal = [xtask, "run", "smoke", "--cli", cli]
    control = [xtask, "control-smoke", "--cli", cli]
    reports = ROOT / "validation/reports"
    smoke_report = reports / "smoke.json"
    control_report = reports / "control/smoke.json"

    # Let the public entry point build and validate the inputs before measuring a warm run.
    timed(wrapper, directory / "smoke-warmup", env)
    # Only the public wrapper verifies source fingerprints. Direct invocations
    # measure the executable alone and must not self-certify its provenance.
    direct_env = env.copy()
    direct_env.pop("HYDROFLOW_XTASK_VALIDATED_INPUTS_SHA256", None)

    timings = {"wrapper": [], "executable": [], "negative_control": []}
    for number in range(1, count + 1):
        timings["wrapper"].append(
            smoke_sample(wrapper, directory / f"smoke-{number}", env, smoke_report)
        )
        timings["executable"].append(
            smoke_sample(normal, directory / f"xtask-{number}", direct_env, smoke_report)
        )
        timings["negative_control"].append(
            smoke_sample(
                control, directory / f"control-{number}", direct_env, control_report, expected_exit=1
            )
        )
    return {
        label: {"samples": samples, "median_wall_s": statistics.median(s["wall_s"] for s in samples)}
        for label, samples in timings.items()
    }


def measure(args, cpu):
    commit = git("rev-parse", "HEAD")
    dirty = bool(git("status", "--porcelain"))
    profile_dir = {"dev": "debug", "test": "debug", "bench": "release"}.get(args.profile, args.profile)
    binaries = args.target_dir.resolve() / profile_dir
    cli = binaries / "hydroflow"
    worker = binaries / "hydroflow-runner"
    for binary in (cli, worker):
        if not os.access(binary, os.X_OK):
            raise ValueError(f"Missing executable {binary}. Build the CLI and worker with measure-output.")
    env = dict(
        os.environ, CARGO_PROFILE=args.profile, CARGO_TARGET_DIR=str(binaries.parent), LC_ALL="C"
    )
    WORK.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix=f"{commit[:12]}-", dir=WORK))
    smoke = None
    if not args.dummy_only:
        smoke_targets = args.smoke_target_dir.resolve()
        if smoke_targets == binaries.parent:
            raise ValueError("Use separate build directories for the instrumented run and regular smoke")
        smoke_binaries = smoke_targets / profile_dir
        smoke_env = dict(env, CARGO_TARGET_DIR=str(smoke_targets))
        smoke = run_smoke(smoke_binaries, smoke_binaries / "hydroflow", directory, smoke_env, args.samples)
    study = directory / "study.json"
    build_study(study)
    samples = []
    for index in range(args.samples):
        sample, engine = run_dummy(cli, study, directory / f"dummy-{index + 1}", env, cpu, commit)
        samples.append(sample)
    return {
        "commit": commit,
        "worktree_dirty": dirty,
        "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "machine": engine["machine"],
        "kernel": platform.release(),
        "toolchain": engine["toolchain"],
        "cargo_profile": args.profile,
        "cli_sha256": sha256(cli),
        "worker_sha256": sha256(worker),
        "cpu": cpu,
        "threads": 1,
        "smoke": smoke,
        "artifacts": str(directory.relative_to(ROOT)),
        "dummy": {
            "study_sha256": sha256(study),
            "cells": SIDE * SIDE,
            "steps": STEPS,
            "samples": samples,
            "median": median(samples),
        },
        "method": {
            "dummy": "Synthetic CLI launch through completion and archive publication on one logical CPU. "
            "One cell update per completed time step, excluding initialization. "
            "These durations and update rates characterize synthetic execution only.",
            "memory": "Linux maximum RSS reported by GNU time for the CLI and reaped descendants, "
            "divided by grid cells. A single-process high-water mark including fixed overhead. "
            "A worker still awaiting reaping at CLI exit can be absent from this measurement.",
            "smoke": "Warm shell wrapper including Cargo freshness checks, direct xtask normal profile, "
            "and direct xtask stub control (exit 1 for recorded threshold rejections). Smoke inherits "
            "the caller's CPU affinity. Read each saved report to distinguish skipped from executed cases.",
            "write_fraction": "Worker archive setup, output callbacks and final publication divided by "
            "CLI wall time through worker stderr closure. Includes serialization, compression, "
            "integrity checks and writes. Excludes input loading, engine updates, launcher writes "
            "and work outside the instrumented spans. Measured using the local measure-output feature.",
        },
    }


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=(
            "Build the instrumented binaries with:\n"
            "  cargo build --locked --profile ci --target-dir .work/measure/profile \\\n"
            "    -p hydroflow-cli -p hydroflow-app --features hydroflow-app/measure-output\n"
            "The smoke timings use regular binaries in the separate smoke target directory."
        ),
    )
    parser.add_argument("--target-dir", type=Path, default=WORK / "profile",
                        help="instrumented build directory (default: .work/measure/profile)")
    parser.add_argument("--smoke-target-dir", type=Path,
                        default=Path(os.environ.get("CARGO_TARGET_DIR", "target")),
                        help="regular smoke build directory (default: CARGO_TARGET_DIR or target)")
    parser.add_argument("--profile", default=os.environ.get("CARGO_PROFILE", "ci"))
    parser.add_argument("--dummy-only", action="store_true", help="skip the smoke wrapper and control")
    parser.add_argument("--samples", type=int, default=3)
    parser.add_argument("--cpu", type=int, help="logical CPU for the dummy run (default: first allowed CPU)")
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    if os.environ.get("GITHUB_ACTIONS") == "true":
        parser.error("run measurements locally")
    if platform.system() != "Linux":
        parser.error("the measurement requires Linux, taskset and GNU time")
    allowed = os.sched_getaffinity(0)
    cpu = min(allowed) if args.cpu is None else args.cpu
    if cpu not in allowed:
        parser.error(f"logical CPU {cpu} is outside the process affinity mask")
    try:
        row = measure(args, cpu)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"measurement failed: {error}\n")
    print(json.dumps(row, sort_keys=True))


if __name__ == "__main__":
    main()

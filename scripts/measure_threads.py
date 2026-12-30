#!/usr/bin/env python3
"""Measure local hydraulic solver scaling and emit one JSON row."""

import argparse
import hashlib
import json
import math
import os
import platform
import re
import statistics
import subprocess
from datetime import datetime, timezone
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / ".work/measure/threads"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def run_sample(binary, threads, steps, commit):
    result = subprocess.run(
        ["/usr/bin/time", "-f", "hydroflow-rss-kib=%M", binary, str(threads), str(steps)],
        capture_output=True, env=dict(os.environ, LC_ALL="C"), cwd=ROOT, check=False,
    )
    stderr = result.stderr.decode(errors="replace").strip()
    if result.returncode:
        raise ValueError(f"{threads} workers exited {result.returncode}: {stderr}")
    rss = re.fullmatch(r"hydroflow-rss-kib=([1-9][0-9]*)", stderr)
    if not rss:
        raise ValueError(f"Expected a positive peak RSS for {threads} workers, got {stderr!r}")

    header, _, state = result.stdout.partition(b"\n")
    sample = json.loads(header)
    if sample["commit"] != commit:
        raise ValueError("Build commit differs from git HEAD. Rebuild the release example.")
    if sample["requested_threads"] != threads or sample["effective_threads"] != threads:
        raise ValueError(f"Expected {threads} requested and effective workers, got {sample}")
    if sample["steps"] != steps:
        raise ValueError(f"Expected {steps} updates for {threads} workers, got {sample['steps']}")
    for key in ("integration_s", "simulated_s"):
        if not math.isfinite(sample[key]) or sample[key] <= 0:
            raise ValueError(f"Invalid {key} for {threads} workers: {sample[key]}")
    cells = sample["nx"] * sample["ny"]
    if cells <= 0 or len(state) != 24 * cells:
        raise ValueError(f"Invalid final state length for {threads} workers: {len(state)} bytes")
    sample.update(
        final_state_sha256=hashlib.sha256(state).hexdigest(),
        peak_rss_bytes=int(rss[1]) * 1024,
        cell_updates_s=cells * steps / sample["integration_s"],
    )
    return sample, state


def check_identity(baseline, sample, expected, actual):
    for key in ("nx", "ny", "simulated_s", "final_state_sha256"):
        if sample[key] != baseline[key]:
            raise ValueError(f"{key} differs for {sample['requested_threads']} workers: "
                             f"{sample[key]} vs {baseline[key]}")
    if actual != expected:
        raise ValueError(f"Final state bytes differ for {sample['requested_threads']} workers")


def measure(args, cpus):
    binary = args.target_dir.resolve() / "release/examples/measure_threads"
    if not os.access(binary, os.X_OK):
        raise ValueError(f"Missing executable {binary}. See --help for the build command.")
    commit = git("rev-parse", "HEAD")
    dirty = bool(git("status", "--porcelain"))
    with binary.open("rb") as stream:
        binary_sha256 = hashlib.file_digest(stream, "sha256").hexdigest()
    cpu_models = sorted(set(re.findall(r"^model name\s*:\s*(.+)$", Path("/proc/cpuinfo").read_text(), re.M)))
    machine_threads = len(cpus)
    counts = list(dict.fromkeys((1, 2, 8, machine_threads)))
    baseline = None
    baseline_state = None
    samples = {threads: [] for threads in counts}
    for index in range(args.samples):
        # Rotate the starting count so the same pool size does not always run first.
        offset = index % len(counts)
        for threads in counts[offset:] + counts[:offset]:
            sample, state = run_sample(binary, threads, args.steps, commit)
            if baseline is None:
                baseline, baseline_state = sample, state
            check_identity(baseline, sample, baseline_state, state)
            samples[threads].append(sample)

    baseline_s = statistics.median(sample["integration_s"] for sample in samples[1])
    results = {}
    for threads, runs in samples.items():
        median_s = statistics.median(sample["integration_s"] for sample in runs)
        results[threads] = {
            "samples": runs,
            "median_integration_s": median_s,
            "median_cell_updates_s": baseline["nx"] * baseline["ny"] * args.steps / median_s,
            "median_peak_rss_bytes": statistics.median(sample["peak_rss_bytes"] for sample in runs),
            "speedup_vs_one_thread": baseline_s / median_s,
        }
    return {
        "measurement": "hydraulic_solver_thread_scaling",
        "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "commit": commit,
        "worktree_dirty": dirty,
        "machine": {
            "architecture": platform.machine(),
            "kernel": platform.release(),
            "cpu_models": cpu_models,
        },
        "compiler": baseline["compiler"],
        "cargo_profile": "release",
        "benchmark_sha256": binary_sha256,
        "logical_cpu_affinity": sorted(cpus),
        "machine_threads": machine_threads,
        "machine_speedup_vs_one_thread": results[machine_threads]["speedup_vs_one_thread"],
        "study": {
            "generator": "dense_wall_grid_v1",
            "nx": baseline["nx"],
            "ny": baseline["ny"],
            "steps": args.steps,
            "simulated_s": baseline["simulated_s"],
        },
        "final_state_sha256": baseline["final_state_sha256"],
        "results": results,
        "method": {
            "integration": "Wall time between initial and final states in the engine observer, "
            "excluding setup, final state copy, serialization, hashing and file output. "
            "Fresh processes inherit the same affinity and run in rotated worker-count order.",
            "state": "Exact equality across all samples. SHA-256 of little-endian binary64 h, qx, qy "
            "interleaved by cell in row-major order, with finite values checked before output.",
            "memory": "GNU time maximum RSS for the example process over its entire lifetime, including "
            "setup, thread pools, touched stack pages and the final state buffer. RSS excludes reserved "
            "but untouched pages and the Python parent. It does not isolate solver allocations.",
            "scope": "Dense wet nonrepeating rectangular grid, closed walls and frictionless flow. "
            "Throughput counts one cell update per grid cell and step. Speedup is a ratio of medians. "
            "Logical CPU availability follows the affinity mask. Other workloads, CPU limits, SMT and "
            "frequency scaling can affect throughput.",
        },
    }


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=(
            "Build locally in the repository root before measuring:\n"
            "  cargo build --frozen --release --target-dir .work/measure/threads \\\n"
            "    -p hydroflow-app --example measure_threads"
        ),
    )
    parser.add_argument("--target-dir", type=Path, default=TARGET, help="directory of the release build")
    parser.add_argument("--steps", type=int, default=192, help="accepted updates per sample (default: 192)")
    parser.add_argument("--samples", type=int, default=3, help="samples per worker count (default: 3)")
    args = parser.parse_args()
    if args.samples < 3 or args.steps <= 0:
        parser.error("provide at least three samples and a positive step count")
    if os.environ.get("GITHUB_ACTIONS") == "true":
        parser.error("run measurements locally")
    if platform.system() != "Linux":
        parser.error("the measurement requires Linux and GNU time")
    cpus = os.sched_getaffinity(0)
    if len(cpus) > 64:
        parser.error("the engine supports up to 64 workers; set the benchmark CPU affinity first")
    try:
        row = measure(args, cpus)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"measurement failed: {error}\n")
    print(json.dumps(row, sort_keys=True, allow_nan=False))


if __name__ == "__main__":
    main()

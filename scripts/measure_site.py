#!/usr/bin/env python3
"""Measure the pinned Reyran coastal study locally and print one JSON record."""

import argparse
import hashlib
import itertools
import json
import math
import os
import platform
import re
import struct
import subprocess
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / ".work/measure/site"
PIN = "validation/reports/gates/r0/reyran-vallee-mer.json"
INPUT_NAMES = ("cas.json", "z.f32", "h0.f32", "hu0.f32", "hv0.f32")
NX, NY = 600, 1600
CELLS = NX * NY
FRAME_BYTES = 24 * CELLS
PERIOD_S = 60
MAIN_S = 3600
MEASUREMENT_ERRORS = (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError)


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def git(*args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", *args], cwd=ROOT, text=True,
    ).strip()


def stage_inputs(source, target, row):
    pin = json.loads((ROOT / PIN).read_text(encoding="utf-8"))["variantes"]["ref"]["entrees_sha256"]
    if set(pin) != set(INPUT_NAMES):
        raise ValueError(f"{PIN} does not pin the expected coastal reference files")
    row["expected_inputs_sha256"] = pin
    target.mkdir()
    for name in INPUT_NAMES:
        data = (source / name).read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        row["inputs_sha256"][name] = digest
        if digest != pin[name]:
            raise ValueError(f"{name} has SHA-256 {digest}, expected {pin[name]}")
        if name.endswith(".f32") and len(data) != 4 * CELLS:
            raise ValueError(f"{name} has {len(data)} bytes, expected {4 * CELLS}")
        (target / name).write_bytes(data)


def clock_data(path, sample):
    raw = path.read_bytes()
    steps = sample["accepted_updates"]
    if len(raw) != 8 * (steps + 1):
        raise ValueError("accepted clock file length disagrees with engine metadata")
    clocks = [value for (value,) in struct.iter_unpack("<d", raw)]
    if clocks[0] != 0 or clocks[-1] != sample["last_accepted_time_s"]:
        raise ValueError("accepted clock file disagrees with engine metadata")
    deltas = sorted(end - start for start, end in itertools.pairwise(clocks))
    if any(not math.isfinite(dt) or dt <= 0 for dt in deltas):
        raise ValueError("accepted clocks contain a nonfinite or nonpositive interval")
    sample["accepted_clock_sha256"] = hashlib.sha256(raw).hexdigest()
    sample["dt_s"] = None
    if deltas:
        sample["dt_s"] = {
            "min": deltas[0],
            "p05": deltas[math.ceil(0.05 * steps) - 1],
            "p50": deltas[math.ceil(0.50 * steps) - 1],
            "p95": deltas[math.ceil(0.95 * steps) - 1],
            "max": deltas[-1],
            "mean": math.fsum(deltas) / steps,
        }
    return raw


def run_trial(binary, inputs, work, mode, target, threads, row):
    sample = row["trials"][mode] = {"target_s": target}
    output = work / mode
    output.mkdir()
    started = time.monotonic()
    process = subprocess.run(
        ["/usr/bin/time", "-f", "hydroflow-rss-kib=%M", binary, inputs, output,
         str(threads), str(target), mode],
        capture_output=True, env=dict(os.environ, LC_ALL="C"), cwd=ROOT, check=False,
    )
    sample["process_wall_s"] = time.monotonic() - started
    sample["exit_code"] = process.returncode
    stderr = process.stderr.decode(errors="replace").strip()
    rss = re.findall(r"^hydroflow-rss-kib=([1-9][0-9]*)$", stderr, re.M)
    sample["peak_rss_bytes"] = int(rss[0]) * 1024 if len(rss) == 1 else None
    if stderr:
        sample["process_stderr"] = stderr
    try:
        engine = json.loads(process.stdout)
    except ValueError as why:
        sample["process_stdout"] = process.stdout.decode(errors="replace")
        raise ValueError(f"example returned no JSON metadata (exit {process.returncode})") from why
    sample.update(engine)
    if sample["commit"] != row["commit"]:
        raise ValueError("build commit differs from git HEAD. Rebuild the release example.")
    if (sample["nx"], sample["ny"]) != (NX, NY):
        raise ValueError("the example used an unexpected grid")
    if (sample.get("mode") != mode or sample.get("target_s") != target
            or sample.get("requested_threads") != threads):
        raise ValueError("the example reported unexpected run parameters")
    if sample.get("accepted_updates") is not None and sample.get("effective_threads") != threads:
        raise ValueError("the engine used an unexpected number of workers")

    archive = output / "frames.f64"
    if archive.is_file():
        sample["archive_bytes"] = archive.stat().st_size
    else:
        sample["archive_bytes"] = 0

    steps = sample.get("accepted_updates")
    clocks = b""
    if steps is not None:
        sample["cell_updates"] = CELLS * steps
        elapsed = sample["integration_s"]
        sample["cell_updates_s"] = CELLS * steps / elapsed if elapsed > 0 else None
        clock_path = output / "clock.f64"
        if clock_path.is_file():
            clocks = clock_data(clock_path, sample)
    states = sample.get("sampled_states", [])
    sample["initial_volume_m3"] = states[0]["volume_m3"] if states else None
    snapshot = output / "last_sample.f64"
    if states and snapshot.is_file() and snapshot.stat().st_size == FRAME_BYTES:
        sample["last_persisted_sample"] = states[-1]
        sample["last_persisted_sample_sha256"] = sha256(snapshot)
    else:
        sample["last_persisted_sample"] = None

    if sample["status"] == "completed":
        if (sample["last_accepted_time_s"] != target or not clocks
                or sample["last_persisted_sample"] != states[-1] or states[-1]["time_s"] != target):
            raise ValueError("the completed trial is missing its terminal observations")
        sample["final_volume_m3"] = states[-1]["volume_m3"]
        sample["final_state_sha256"] = sample["last_persisted_sample_sha256"]
        if mode == "clipped_write":
            expected = 1 + target // PERIOD_S
            if (sample["archive_frames_written"] != expected
                    or sample["archive_bytes"] != FRAME_BYTES * expected):
                raise ValueError(f"completed archive lacks the expected {expected} frames")
    if sample["status"] != "completed" or process.returncode != 0:
        row["errors"].append({"trial": mode, "error": sample.get("error")
                              or sample.get("artifact_errors") or f"exit {process.returncode}"})
    if sample["peak_rss_bytes"] is None:
        row["errors"].append({"trial": mode, "error": "GNU time did not report peak RSS"})
    return clocks


def compare(work, row, clocks):
    main = row["trials"]["clipped_write"]
    control = row["trials"]["clipped_no_write"]
    same = row["comparisons"]["same_clipping"] = {}
    common = min(len(clocks["clipped_write"]), len(clocks["clipped_no_write"]))
    if common:
        same["compared_clock_samples"] = common // 8
        same["accepted_clock_bytes_equal"] = (
            clocks["clipped_write"][:common] == clocks["clipped_no_write"][:common]
        )
        if not same["accepted_clock_bytes_equal"]:
            row["errors"].append({"comparison": "same_clipping", "error": "accepted clock bytes differ"})

    snapshot = control.get("last_persisted_sample")
    if snapshot:
        frame = int(snapshot["time_s"]) // PERIOD_S
        if frame < main.get("archive_frames_written", 0):
            with (work / "clipped_write/frames.f64").open("rb") as stream:
                stream.seek(frame * FRAME_BYTES)
                expected = stream.read(FRAME_BYTES)
            actual = (work / "clipped_no_write/last_sample.f64").read_bytes()
            same["compared_state_time_s"] = snapshot["time_s"]
            same["state_bytes_equal"] = actual == expected
            if not same["state_bytes_equal"]:
                row["errors"].append({"comparison": "same_clipping", "error": "sampled field bytes differ"})
    if control.get("status") == "completed":
        target = control["target_s"]
        prefix = next((state for state in main.get("sampled_states", []) if state["time_s"] == target), None)
        if prefix is not None:
            same["time_s"] = target
            same["clipped_write_prefix"] = prefix
            same["clipped_no_write_prefix"] = control["sampled_states"][-1]
            if not all(same.get(key) for key in ("accepted_clock_bytes_equal", "state_bytes_equal")):
                row["errors"].append({
                    "comparison": "same_clipping", "error": "matched prefix lacks identity",
                })

    unclipped = row["trials"]["unclipped_no_write"]
    row["comparisons"]["clipping"] = {
        "clipped_no_write": {key: control.get(key) for key in ("target_s", "accepted_updates", "dt_s")},
        "unclipped_no_write": {key: unclipped.get(key) for key in ("target_s", "accepted_updates", "dt_s")},
    }


def measure(args, row):
    if os.environ.get("GITHUB_ACTIONS") == "true" or platform.system() != "Linux":
        raise ValueError("run locally on Linux with GNU time")
    if not 1 <= args.threads <= 64:
        raise ValueError("provide a worker count between 1 and 64")
    if not PERIOD_S <= args.control_seconds <= MAIN_S or args.control_seconds % PERIOD_S:
        raise ValueError("control duration must be a positive multiple of 60 seconds, at most 3600")
    row["commit"] = git("rev-parse", "HEAD")
    row["worktree_dirty"] = bool(git("status", "--porcelain"))
    row["machine"] = {
        "architecture": platform.machine(),
        "kernel": platform.release(),
        "logical_cpu_affinity": sorted(os.sched_getaffinity(0)),
        "logical_cpus_online": os.cpu_count(),
        "cpu_models": sorted(set(re.findall(
            r"^model name\s*:\s*(.+)$", Path("/proc/cpuinfo").read_text(), re.M,
        ))),
        "memory_kib": int(Path("/proc/meminfo").read_text().splitlines()[0].split()[1]),
        "load_average_before": os.getloadavg(),
    }
    binary = args.target_dir.resolve() / "release/examples/measure_site"
    if not os.access(binary, os.X_OK):
        raise ValueError("missing release example. See --help for the build command.")
    row["benchmark_sha256"] = sha256(binary)
    TARGET.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="run-", dir=TARGET) as folder:
        work = Path(folder)
        inputs = work / "inputs"
        stage_inputs(args.input, inputs, row)
        storage = os.statvfs(work)
        row["machine"]["free_bytes_before"] = storage.f_bavail * storage.f_frsize
        clocks = {}
        for mode, seconds in (
            ("clipped_write", MAIN_S),
            ("clipped_no_write", args.control_seconds),
            ("unclipped_no_write", args.control_seconds),
        ):
            clocks[mode] = b""
            try:
                clocks[mode] = run_trial(binary, inputs, work, mode, seconds, args.threads, row)
            except MEASUREMENT_ERRORS as why:
                row["errors"].append({"trial": mode, "error": str(why)})
        compare(work, row, clocks)
    row["machine"]["load_average_after"] = os.getloadavg()


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=(
            "Build and run from the repository root with verified, local R0 inputs:\n"
            "  cargo build --frozen --release --target-dir .work/measure/site \\\n"
            "    -p hydroflow-app --example measure_site\n"
            "  scripts/measure_site.py --input INPUT_DIRECTORY --threads 4\n"
            "The complete timed archive writes 1,405,440,000 bytes. Reserve about 1.5 GB\n"
            "beneath .work/measure/site for temporary inputs and outputs."
        ),
    )
    parser.add_argument("--target-dir", type=Path, default=TARGET, help="directory of the release build")
    parser.add_argument("--input", type=Path, required=True, help="directory of the five pinned R0 files")
    parser.add_argument("--threads", type=int, required=True, help="engine worker count")
    parser.add_argument("--control-seconds", type=int, default=120, help="duration of each control")
    args = parser.parse_args()
    row = {
        "measurement": "reyran_coastal_grid_engine_timing",
        "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "cargo_profile": "release",
        "commit": None,
        "worktree_dirty": None,
        "benchmark_sha256": None,
        "machine": None,
        "input_reference": PIN,
        "inputs_sha256": {},
        "study": {
            "scenario": "Fictional breach on present-day Reyran terrain, with the coastal R0 reference setup",
            "nx": NX, "ny": NY, "dx_m": 10, "dy_m": 10,
            "gravity_m_s2": 9.81, "dry_depth_m": 1e-6, "cfl": 0.5, "manning_n": 0.035,
            "boundaries": {"west": "wall", "north": "wall", "east": "outflow", "south": "outflow"},
            "requested_threads": args.threads, "target_s": MAIN_S, "output_period_s": PERIOD_S,
            "control_target_s": args.control_seconds,
            "complete_archive_bytes": (1 + MAIN_S // PERIOD_S) * FRAME_BYTES,
        },
        "method": {
            "inputs": "Pinned R0 coastal reference files, copied after checksum verification. "
                      "Southwest first, x increases first. Binary32 little-endian inputs widen exactly.",
            "scope": "Direct threaded engine research run on the prepared grid. "
                     "The run does not measure import, product archive, UI or workflow timing.",
            "wall_time": "Integration time starts at the initial observer entry and ends at engine return, "
                         "including observation and file writes. Prefix timing ends at the "
                         "scheduled observer. Process time includes setup and final diagnostics.",
            "archive": "One real file, written sequentially at t=0 and every 60 s. Each frame has three "
                       "contiguous little-endian binary64 arrays in order h, qx, qy. Write time measures "
                       "write_all to the OS without fsync. Files are discarded after the trials.",
            "controls": "Fresh processes with the same worker count, inputs and final-time clipping. "
                        "Clipped control also serializes its scheduled samples, without archive writes. "
                        "Unclipped control samples initial and terminal states. Controls are separate "
                        "measurements at their stated end time. No runtime is extrapolated.",
            "timesteps": "Intervals between accepted clock samples. Quantiles use nearest rank. "
                         "Throughput uses the full grid cell count times accepted updates.",
            "failure": "The last accepted update and boundary balance come from the engine observer. "
                       "The last persisted field sample can precede that update. Failed engine time "
                       "includes any unsuccessful attempt before return. Each trial stops on error.",
            "memory": "GNU time maximum RSS over the example process lifetime, excluding the Python parent.",
        },
        "errors": [],
        "trials": {},
        "comparisons": {},
    }
    try:
        measure(args, row)
    except (KeyboardInterrupt, *MEASUREMENT_ERRORS) as why:
        row["errors"].append({"error": str(why) or type(why).__name__})
    row["status"] = "failed" if row["errors"] else "completed"
    print(json.dumps(row, sort_keys=True, allow_nan=False))
    return bool(row["errors"])


if __name__ == "__main__":
    raise SystemExit(main())

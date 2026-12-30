#!/usr/bin/env python3
"""Freeze and measure the four D2 examples on Linux using local release binaries.

Build the plain binaries with:
  cargo build --offline --locked --release -p hydroflow-cli -p hydroflow-app
Build the measured binaries in a separate target directory:
  cargo build --offline --locked --release -p hydroflow-cli -p hydroflow-app \\
    --features hydroflow-app/measure-output --target-dir .work/scaling-build
Supply baseline.json and rougher.json from the offline Reyran preparation guide.
Freeze with prepare, then start with nice -n 10 taskset -c 0-21 and the run command.
Use a new ignored or external output directory and retain the full run logs.
"""

import argparse
import hashlib
import json
import os
import platform
import select
import shutil
import signal
import subprocess
import sys
import time
from contextlib import ExitStack, suppress
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "data/examples"
REFERENCES = ROOT / "validation/reports/gates/d2/examples"
CASE_ORDER = ("bridge", "reduced-inflow", "gorge", "rougher")
STOP_GRACE_S = 60
WORKER_EXIT_GRACE_S = 10


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def save(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def request(path, study):
    path.write_text(json.dumps(study, separators=(",", ":"), ensure_ascii=False, allow_nan=False) + "\n")


def clean_commit():
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()

    require(not git("status", "--porcelain"),
            "Use a clean checkout and an ignored or external output directory")
    return git("rev-parse", "HEAD")


def binary_pins(directory):
    pins = {}
    directory = directory.resolve(strict=True)
    for name in ("hydroflow", "hydroflow-runner"):
        path = directory / name
        require(path.is_file() and not path.is_symlink() and os.access(path, os.X_OK),
                f"Expected a regular executable: {path}")
        pins[name] = {"path": str(path), "sha256": digest(path)}
    return pins


def verify_pins(pins):
    for pin in pins.values():
        path = Path(pin["path"])
        require(os.access(path, os.X_OK) and digest(path) == pin["sha256"], f"Binary pin drift: {path}")


def case_sources(reyran):
    bridge = EXAMPLES / "bridge"
    original = read(bridge / "study.json")
    west, = (item for item in original["conditions"]["boundaries"] if item["edge"] == "west")
    discharge = west["condition"]["value"]["discharge"]
    require(discharge["inflow_m2_s"] == read(bridge / "original-inflow.json"), "Original inflow differs")
    yield "bridge", bridge / "study.json", original, "bridge", "original"

    original["name"] = "Reduced"
    discharge["inflow_m2_s"] = read(bridge / "reduced-inflow.json")
    yield "reduced-inflow", None, original, "bridge", "variant"

    expected = read(EXAMPLES / "reyran/manifest.json")["inputs"]
    for case, source, label in [("gorge", "baseline", "original"), ("rougher", "rougher", "variant")]:
        path = reyran / f"{source}.json"
        require(digest(path) == expected[source]["input_sha256"], f"Prepared Reyran input drift: {path}")
        yield case, path, read(path), "gorge", label


def preflight(cli, path):
    started = time.monotonic()
    subprocess.run([cli, "validate", path], check=True, stdout=subprocess.DEVNULL, timeout=60)
    validation_s = time.monotonic() - started
    started = time.monotonic()
    estimate = json.loads(subprocess.check_output([cli, "estimate", path], timeout=60))
    return {"validate_s": validation_s, "estimate_s": time.monotonic() - started, "estimate": estimate}


def prepare(args):
    commit = clean_commit()
    affin = list(range(22))
    require(args.threads <= len(affin), "Requested workers exceed the frozen affinity")
    binaries = {"plain": binary_pins(args.plain_bin_dir), "measured": binary_pins(args.measured_bin_dir)}
    for binary in ("hydroflow", "hydroflow-runner"):
        require(binaries["plain"][binary]["sha256"] != binaries["measured"][binary]["sha256"],
                f"Expected distinct plain and instrumented builds of {binary}")
    output = args.output.resolve()
    output.mkdir()
    cli = binaries["plain"]["hydroflow"]["path"]
    cases = {}
    started = time.monotonic()
    for case, source, study, group, label in case_sources(args.prepared_reyran.resolve()):
        folder = output / case
        folder.mkdir()
        reference = REFERENCES / f"{group}-replay.json"
        expected = read(reference)["runs"][label]
        canonical = folder / "canonical.json"
        if source is not None:
            shutil.copyfile(source, canonical)
        else:
            request(canonical, study)
        original = preflight(cli, canonical)
        original_threads = original["estimate"]["requested_threads"]
        require(original_threads == expected["engine"]["threads"], f"{case}: D2 worker count differs")
        require(original["estimate"]["resolved_study_sha256"] == expected["study"],
                f"{case}: canonical request differs from the D2 resolved study")
        cases[case] = {
            "d2_reference": {"path": str(reference.relative_to(ROOT)), "sha256": digest(reference),
                             "label": label},
            "canonical_requested_threads": original_threads,
            "canonical_request": {"sha256": digest(canonical), **original},
            "simulated_duration_s": study["conditions"]["duration_s"],
            "site_execution_target_s": 60 if group == "gorge" else None,
            "dimensions": {key: study["domain"]["grid"][key] for key in ("columns", "rows")},
            "requests": {},
        }
        for workers in sorted({1, args.threads, original_threads}):
            if workers == original_threads:
                path, checked = canonical, original
            else:
                path = folder / f"{workers}-workers.json"
                changed = read(canonical)
                changed["numerics"]["threads"] = workers
                request(path, changed)
                checked = preflight(cli, path)
                require(checked["estimate"]["requested_threads"] == workers, f"{case}: threads changed")
            cases[case]["requests"][str(workers)] = {"path": path.name, "sha256": digest(path), **checked}
    protocol = {
        "commit": commit, "build_profile": "release", "binaries": binaries,
        "frozen_at_utc": datetime.now(timezone.utc).isoformat(),
        "affinity": affin, "nice": 10, "sample_order": [1, args.threads, args.threads, 1],
        "case_order": CASE_ORDER, "timeout_s": args.timeout_seconds,
        "preflight_wall_s": time.monotonic() - started,
        "terrain_preparation": "Prepared Reyran inputs supplied. Record regeneration wall time separately.",
        "cases": cases,
    }
    save(output / "protocol.json", protocol)
    print(output / "protocol.json")


def timing_record(stderr, prefix):
    records = [line.removeprefix(prefix) for line in stderr.splitlines() if line.startswith(prefix)]
    require(len(records) == 1, f"Expected one worker timing line starting with {prefix}")
    return json.loads(records[0])


def peak_rss_bytes(stderr):
    kib = timing_record(stderr, "hydroflow-worker-peak-rss-kib=")
    require(type(kib) is int and kib > 0, "Invalid worker peak RSS")
    return kib * 1024


def timing_breakdown(stderr, wall_ns, completion_ns, cells, steps, threads):
    integration = timing_record(stderr, "hydroflow-hydraulic-nanos=")
    archive = timing_record(stderr, "hydroflow-output-nanos=")
    worker = timing_record(stderr, "hydroflow-worker-nanos=")
    require(integration.pop("last_step") == steps, "Instrumented solver accepted-step count differs")
    require(integration.pop("observations") == steps + 1, "Expected one initial and one per-step observation")
    require(integration.pop("effective_workers") == threads, "Effective worker count differs")
    stages = {"hydraulic_preparation", "setup", "solver", "observer",
              "stream_output", "teardown", "final_diagnostics"}
    integration["hydraulic_preparation"] = integration.pop("preparation")
    require(set(integration) == stages, "Unexpected integration timing stages")
    timings = [*integration.values(), archive, worker]
    require(all(type(value) is int and value >= 0 for value in timings), "Invalid timing values")
    stream_output = integration.pop("stream_output")
    integration["observer"] -= stream_output
    accounted = sum(integration.values()) + archive
    require(integration["solver"] > 0 and integration["observer"] >= 0,
            "Absent solver interval or stream output exceeds observer")
    require(0 < stream_output <= archive and accounted <= worker <= completion_ns
            and wall_ns <= completion_ns,
            "Archive, worker and CLI timing bounds are inconsistent")
    return {
        "stages_ns": {
            **integration, "archive": archive, "archive_inside_observer": stream_output,
            "other_worker": worker - accounted, "worker": worker, "cli_wall": wall_ns,
            "cli_and_worker_completion": completion_ns,
        },
        "effective_workers_source": "Solver pool",
        "nominal_cell_updates_per_s_per_worker": cells * steps * 1e9 / (threads * integration["solver"]),
        "archive_share_of_cli_wall": archive / wall_ns, "archive_share_of_worker_wall": archive / worker,
    }


def wait_exit(fd, timeout):
    poll = select.poll()
    poll.register(fd, select.POLLIN)
    return bool(poll.poll(None if timeout is None else int(timeout * 1000)))


def send(fd, sig):
    with suppress(ProcessLookupError):
        signal.pidfd_send_signal(fd, sig)


def drain_workers(leader, grace):
    # Keep the CLI unreaped while scanning its private session. The real worker has its own
    # process group, so signalling the CLI group would miss it.
    with ExitStack() as cleanup:
        workers = []
        for path in Path("/proc").iterdir():
            if not path.name.isdecimal():
                continue
            pid = int(path.name)
            with suppress(ProcessLookupError):
                if pid != leader and os.getsid(pid) == leader:
                    fd = os.pidfd_open(pid)
                    cleanup.callback(os.close, fd)
                    if os.getsid(pid) == leader:
                        workers.append(fd)
        deadline = time.monotonic() + grace
        remaining = [fd for fd in workers if not wait_exit(fd, max(0, deadline - time.monotonic()))]
        for fd in remaining:
            send(fd, signal.SIGKILL)
        for fd in remaining:
            wait_exit(fd, None)
    return not remaining


def launch(cli, directory, request_path, instrumented, timeout, *, target=None):
    root = directory / "runs"
    env = dict(os.environ, LC_ALL="C")
    env.pop("HYDROFLOW_MEASURE_OUTPUT", None)
    if instrumented:
        env["HYDROFLOW_MEASURE_OUTPUT"] = "1"
    with (directory / "stdout.json").open("w") as stdout, (directory / "stderr.log").open("w") as stderr:
        started = time.monotonic_ns()
        command = [cli, "--root", root, "run", request_path]
        if target is not None:
            command.extend(["--target", target])
        with subprocess.Popen(command, stdout=stdout, stderr=stderr, env=env,
                              start_new_session=True) as process, ExitStack() as cleanup:
            leader = os.pidfd_open(process.pid)
            cleanup.callback(os.close, leader)
            try:
                if not wait_exit(leader, timeout):
                    raise subprocess.TimeoutExpired(process.args, timeout)
                wall_ns = time.monotonic_ns() - started
                # The CLI can exit after archive publication and before the worker's final logs.
                require(drain_workers(process.pid, WORKER_EXIT_GRACE_S),
                        f"Worker did not exit. See {directory}")
            except (KeyboardInterrupt, OSError, subprocess.TimeoutExpired):
                send(leader, signal.SIGTERM)
                if not wait_exit(leader, STOP_GRACE_S):
                    # Let a responsive supervisor reap a stuck worker and publish its failure.
                    drain_workers(process.pid, 0)
                    if not wait_exit(leader, WORKER_EXIT_GRACE_S):
                        send(leader, signal.SIGKILL)
                        wait_exit(leader, None)
                drain_workers(process.pid, WORKER_EXIT_GRACE_S)
                raise
            status = process.wait()
            require(status == 0, f"CLI exit {status}. See {directory}")
    return root, wall_ns, time.monotonic_ns() - started


def check_archive(root, manifest, expected, request_pin, study, commit, threads, seconds):
    require(manifest["state"] == "completed" and manifest["exit_code"] == 0, "Run incomplete")
    engine = manifest["engine"]
    require(engine["commit"] == commit and engine["precision"] == "f64",
            "Engine revision or precision differs")
    require(engine["threads"] == manifest["resources"]["cpu_threads"] == threads,
            "Worker count differs")
    run = root / manifest["run_id"]
    require(read(run / "manifest.json") == manifest, "CLI and stored manifests differ")
    resolved = manifest["resolved_study_sha256"]
    estimate = request_pin["estimate"]
    require(resolved == estimate["resolved_study_sha256"], "Resolved request digest drift")
    require(digest(run / "study.resolved.json") == resolved, "Resolved archive study digest drift")
    require(manifest["diagnostics"]["elapsed_s"] == seconds, "Incomplete simulated time")
    require(manifest["diagnostics"] == expected["diagnostics"], "D2 diagnostic parity failed")
    require(manifest["warnings"] == expected["warnings"], "D2 warning parity failed")
    steps = manifest["diagnostics"]["step_count"]
    require(steps == expected["observed"]["steps"] and steps > 0, "Unexpected number of solver updates")
    files = {}
    fields = {}
    field_bytes = 0
    for item in manifest["artefacts"]:
        path = run / item["path"]
        size = path.stat().st_size
        require(size == item["size_bytes"] and digest(path) == item["sha256"], f"Archive drift: {path}")
        if item["kind"] == "field":
            fields[item["path"]] = item["sha256"]
            field_bytes += size
        if item["path"] != "study.resolved.json":
            files[item["path"]] = item["sha256"]
    require(fields == expected["field_hashes"], "Exact D2 field inventory parity failed")
    chunks = sum("/c/" in path for path in fields)
    metadata_files = 1 + len(study["outputs"]["fields"])
    require(chunks == estimate["chunks"] and len(fields) == chunks + metadata_files, "Incorrect field count")
    require(field_bytes == manifest["resources"]["field_bytes"], "Incorrect field size")
    return {"engine": engine, "archive_payload": files, "field_hashes": fields, "field_bytes": field_bytes,
            "frames": estimate["frames"], "field_chunks": chunks, "steps": steps, "resolved_sha256": resolved}


def sample(output, protocol, name, threads, label, cli, control=None):
    counts = protocol["cases"][name]
    directory = output / "runs" / f"{name}-{label}"
    directory.mkdir()
    d2 = counts["d2_reference"]
    reference = ROOT / d2["path"]
    pin = counts["requests"][str(threads)]
    path = output / name / pin["path"]
    row = {"case": name, "label": label, "requested_workers": threads, "request_sha256": pin["sha256"]}
    print(f"{directory.name}: {threads} worker(s)", flush=True)
    try:
        require(digest(reference) == d2["sha256"], f"{name}: D2 reference drift")
        require(digest(path) == pin["sha256"], f"{name}: request pin drift")
        expected = read(reference)["runs"][d2["label"]]
        study = read(path)
        root, wall_ns, completion_ns = launch(cli, directory, path, control is not None,
                                             protocol["timeout_s"])
        row["cli_wall_s"] = wall_ns / 1e9
        target = counts["site_execution_target_s"]
        if target is not None:
            row["cli_wall_within_site_target"] = row["cli_wall_s"] <= target
        manifest = read(directory / "stdout.json")
        row["run_id"] = manifest["run_id"]
        row.update(check_archive(root, manifest, expected, pin, study, protocol["commit"],
                                 threads, counts["simulated_duration_s"]))
        row["nominal_cell_updates"] = pin["estimate"]["cells"] * row["steps"]
        stderr = (directory / "stderr.log").read_text()
        if control is not None:
            require(row["archive_payload"] == control["archive_payload"],
                    "Plain/measure archive parity failed")
            require(row["engine"]["toolchain"] == control["engine"]["toolchain"], "Toolchains differ")
            row.update(timing_breakdown(stderr, wall_ns, completion_ns,
                                        pin["estimate"]["cells"], row["steps"], threads))
            rss = peak_rss_bytes(stderr)
            row["worker_peak_rss_bytes"] = rss
            row["worker_peak_rss_bytes_per_cell"] = rss / pin["estimate"]["cells"]
            if threads == control["requested_workers"]:
                row["cli_wall_ratio_to_plain"] = row["cli_wall_s"] / control["cli_wall_s"]
        else:
            require("hydroflow-hydraulic-nanos=" not in stderr, "Unexpected instrumentation in the plain run")
        row["passed"] = True
        return row
    except (OSError, ValueError, KeyError, subprocess.SubprocessError, KeyboardInterrupt) as error:
        row.update(passed=False, error=str(error))
        raise
    finally:
        save(directory / "sample.json", row)


def speedups(rows):
    serial = [row for row in rows if row["requested_workers"] == 1]
    parallel = [row for row in rows if row["requested_workers"] > 1]
    return [{"solver": one["stages_ns"]["solver"] / many["stages_ns"]["solver"],
             "cli": one["cli_wall_s"] / many["cli_wall_s"]}
            for one, many in zip(serial, parallel, strict=True)]


def run(args):
    output = args.output.resolve()
    protocol_path = output / "protocol.json"
    protocol = read(protocol_path)
    require(clean_commit() == protocol["commit"], "Frozen source revision drift")
    affin = sorted(os.sched_getaffinity(0))
    require(affin == protocol["affinity"], f"Expected CPU affinity {protocol['affinity']}, observed {affin}")
    nice = os.getpriority(os.PRIO_PROCESS, 0)
    require(nice == protocol["nice"], f"Expected nice {protocol['nice']}, observed {nice}")
    for pins in protocol["binaries"].values():
        verify_pins(pins)
    require(tuple(protocol["case_order"]) == CASE_ORDER, "Frozen case order differs")
    (output / "runs").mkdir()
    plain = protocol["binaries"]["plain"]["hydroflow"]["path"]
    measured = protocol["binaries"]["measured"]["hydroflow"]["path"]
    controls = {}
    runs = {name: [] for name in CASE_ORDER}
    report = {
        "protocol_sha256": digest(protocol_path), "commit": protocol["commit"],
        "started_at_utc": datetime.now(timezone.utc).isoformat(),
        "kernel": platform.release(), "affinity": affin, "nice": nice, "controls": controls, "runs": runs,
        "method": {
            "cli_wall": "Process launch through CLI exit after publication, without parity checks.",
            "completion": "CLI and worker exit, including collection of the worker's final logs.",
            "solver": "Intervals between accepted state callbacks, excluding engine setup and teardown.",
            "observer": "Callback time excluding measured stream output, plus final diagnostics separately.",
            "archive": "Worker output pipeline with packing, metadata, compression and integrity checks. "
                       "Archive already includes the archive_inside_observer subtotal.",
            "rss": "Linux VmHWM read in the worker after publication, including fixed overhead.",
            "nominal_updates": "Grid cells times accepted time steps. The solver can reuse or skip faces, "
                               "and its parallel active path differs from the serial path. "
                               "Physical kernel visits are unmeasured.",
        },
        "passed": False,
    }
    try:
        for name in CASE_ORDER:
            workers = protocol["cases"][name]["canonical_requested_threads"]
            controls[name] = sample(output, protocol, name, workers, "plain", plain)
        for name in CASE_ORDER:
            for index, workers in enumerate(protocol["sample_order"], start=1):
                row = sample(output, protocol, name, workers, str(index), measured, controls[name])
                runs[name].append(row)
        report["speedups_one_to_n"] = {name: speedups(rows) for name, rows in runs.items()}
        for pins in protocol["binaries"].values():
            verify_pins(pins)
        report["passed"] = True
    finally:
        report["finished_at_utc"] = datetime.now(timezone.utc).isoformat()
        save(output / "report.json", report)
    print(output / "report.json")


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    freeze = sub.add_parser("prepare", help="validate D2 identity and freeze requests, binaries and order")
    measure = sub.add_parser("run", help="run the frozen protocol from a clean checkout")
    for action in (freeze, measure):
        action.add_argument("--output", type=Path, required=True)
    freeze.add_argument("--plain-bin-dir", type=Path, required=True)
    freeze.add_argument("--measured-bin-dir", type=Path, required=True)
    freeze.add_argument("--prepared-reyran", type=Path, required=True)
    freeze.add_argument("--threads", type=int, default=22)
    freeze.add_argument("--timeout-seconds", type=int, default=3600)
    args = parser.parse_args()
    require(sys.platform == "linux" and os.environ.get("GITHUB_ACTIONS") != "true",
            "This tool requires a local Linux execution environment")
    if args.command == "prepare":
        require(2 <= args.threads <= 22 and args.timeout_seconds > 0, "Invalid thread count or timeout")
        prepare(args)
    else:
        run(args)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"Measurement failed: {error}")

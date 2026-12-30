"""Verify SIGINT checkpoints and same-backend restart for the D5 CUDA product CLI."""

from copy import deepcopy
import gzip
import json
import os
from pathlib import Path
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time

import cuda_archive as archive

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from measure_examples import drain_workers, send, wait_exit, STOP_GRACE_S, WORKER_EXIT_GRACE_S

require = archive.require
agreement = archive.agreement
PERIOD_S = 60
DURATION_S = 180
TIMEOUT_S = 1800
COMPANION = "hydroflow-cuda-runner"
CHECKPOINT = "checkpoints/latest.bin"
MAXIMA = "diagnostics/maxima.json"
SERIES = "series.csv"
SIGNAL_WARNING = "Stop requested. Resume the run to continue from its latest checkpoint."


def interrupt_after_frame(leader, stderr, root, deadline):
    events_path = None
    while time.monotonic() < deadline and not wait_exit(leader, 0):
        if events_path is None:
            for line in stderr.read_bytes().split(b"\n")[:-1]:
                if line.startswith(b"run_id="):
                    run_id = line.removeprefix(b"run_id=").decode("ascii")
                    require(archive.RUN_ID.fullmatch(run_id), "Invalid CUDA foreground run ID")
                    events_path = root / ".active" / run_id / "events.jsonl"
                    break
        if events_path is not None:
            try:
                lines = events_path.read_bytes().split(b"\n")[:-1]
            except FileNotFoundError:
                lines = []
            for line in lines:
                event = json.loads(line)
                if event == {"elapsed_s": PERIOD_S, "step": PERIOD_S, "total_steps": DURATION_S}:
                    # The worker emits this progress event only after the frame and series write.
                    send(leader, signal.SIGINT)
                    return {"run_id": run_id, "signal": "SIGINT", "event": event}
        time.sleep(0.005)
    raise ValueError(f"Did not observe the first scheduled CUDA frame while the CLI was active: {stderr}")


def command(cli, root, folder, name, args, env, interrupt=False):
    stdout_path = folder / f"{name}.stdout"
    stderr_path = folder / f"{name}.stderr"
    argv = [cli, "--root", root, *args]
    with stdout_path.open("xb") as stdout, stderr_path.open("xb") as stderr:
        with subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                              env=env, start_new_session=True) as process:
            leader = os.pidfd_open(process.pid)
            try:
                deadline = time.monotonic() + TIMEOUT_S
                if interrupt:
                    trigger = interrupt_after_frame(leader, stderr_path, root, deadline)
                    agreement.write(folder / "interrupt-trigger.json", trigger)
                if not wait_exit(leader, max(0, deadline - time.monotonic())):
                    raise subprocess.TimeoutExpired(argv, TIMEOUT_S)
                require(drain_workers(process.pid, WORKER_EXIT_GRACE_S),
                        f"Runner did not exit after {name}")
            except (KeyboardInterrupt, OSError, ValueError, subprocess.SubprocessError):
                if not wait_exit(leader, 0):
                    send(leader, signal.SIGTERM)
                    if not wait_exit(leader, STOP_GRACE_S):
                        drain_workers(process.pid, 0)
                        if not wait_exit(leader, WORKER_EXIT_GRACE_S):
                            send(leader, signal.SIGKILL)
                            wait_exit(leader, None)
                drain_workers(process.pid, WORKER_EXIT_GRACE_S)
                raise
            finally:
                os.close(leader)
            code = process.wait()
    return code, stdout_path.read_bytes(), stderr_path.read_text(encoding="utf-8")


def manifest_at(root, report, expected_exit, expected_state, commit):
    code, stdout, stderr = report
    require(code == expected_exit, f"Expected exit {expected_exit}, got {code}: {stderr.strip()}")
    manifest = json.loads(stdout)
    run_id = manifest["run_id"]
    require(archive.RUN_ID.fullmatch(run_id), "Invalid archived run ID")
    run = root / run_id
    require(agreement.read(run / "manifest.json") == manifest, "Published manifest differs from CLI output")
    require(manifest["state"] == expected_state and manifest["model"] == "swe_2d",
            f"Expected a {expected_state} hydraulic archive")
    engine = archive.engine_identity(manifest, "cuda")
    require(engine["commit"] == commit and engine["threads"] == manifest["resources"]["cpu_threads"] == 6,
            "CUDA restore used unexpected source revision or worker count")
    return run, manifest


def artefacts(manifest):
    return {entry["path"]: entry["sha256"] for entry in manifest["artefacts"]}


def refuse(cli, root, folder, name, env, parent, diagnostic):
    code, stdout, stderr = command(cli, root, folder, name, ["resume", parent["run_id"]], env)
    require(code == 1 and not stdout and diagnostic in stderr,
            f"{name} resume did not reject the changed CUDA environment: {stderr.strip()}")
    list_code, listed, _ = command(cli, root, folder, f"{name}-list", ["list"], env)
    require(list_code == 0 and json.loads(listed) == [parent], "Resume refusal created or changed a run")
    require({path.name for path in root.glob("run-*")} == {parent["run_id"]}
            and not any((root / ".active").glob("run-*")), "Resume refusal left a queued or archived run")
    return {"exit_code": code, "diagnostic_fragment": diagnostic}


def mismatched_build(cli, root, folder, env, parent):
    altered = deepcopy(parent["engine"])
    altered["execution"]["build"]["driver_api"] += 1
    agreement.write(folder / "altered-probe.json", altered)
    with tempfile.TemporaryDirectory(prefix="altered-cuda-", dir=folder) as temp:
        bin_dir = Path(temp)
        isolated = bin_dir / cli.name
        for source in (cli, cli.with_name("hydroflow-runner")):
            destination = bin_dir / source.name
            try:
                os.link(source, destination)
            except OSError:
                shutil.copy2(source, destination)
        probe = bin_dir / COMPANION
        reply = shlex.quote(json.dumps(altered))
        probe.write_text(f"#!/bin/sh\n[ \"$1\" = --probe ] || exit 99\nprintf '%s\\n' {reply}\n")
        probe.chmod(0o700)
        return refuse(isolated, root, folder, "different-build", env, parent,
                      "resume requires the original engine build, machine and settings")


def restart(cli, output, study, commit):
    """Retain the three CUDA archives and restart refusal logs in a fresh evidence directory."""
    output = output.resolve()
    output.mkdir()
    study = deepcopy(study)
    require(study["conditions"]["duration_s"] >= DURATION_S and study["numerics"]["threads"] == 6,
            "Expected a six-thread gorge study covering the restart window")
    study["conditions"]["duration_s"] = DURATION_S
    study["outputs"]["every_steps"] = PERIOD_S
    source = output / "restart-study.json"
    agreement.write(source, study)

    env = {**os.environ, "LC_ALL": "C", "HYDROFLOW_LOT": "gpu-execution"}
    binaries = (cli, cli.with_name("hydroflow-runner"), cli.with_name(COMPANION))
    executable_digests = {path.name: agreement.digest(path) for path in binaries}
    launch = ["run", source, "--target", "cuda"]
    root = output / "restart-store"
    report = command(cli, root, output, "interrupt", launch, env, interrupt=True)
    parent_run, parent = manifest_at(root, report, 130, "interrupted", commit)
    parent_time = parent["diagnostics"]["elapsed_s"]
    trigger = agreement.read(output / "interrupt-trigger.json")
    require(trigger["run_id"] == parent["run_id"] and PERIOD_S <= parent_time < DURATION_S
            and parent["warnings"][-1] == SIGNAL_WARNING,
            "Run did not stop after the scheduled frame via SIGINT")
    parent_artefacts = artefacts(parent)
    require(agreement.digest(parent_run / CHECKPOINT) == parent_artefacts[CHECKPOINT],
            "Interrupted checkpoint differs from its manifest")

    hidden = refuse(cli, root, output, "hidden-device", {**env, "CUDA_VISIBLE_DEVICES": ""},
                    parent, "CUDA_ERROR_NO_DEVICE")
    stale = mismatched_build(cli, root, output, env, parent)
    report = command(cli, root, output, "resume", ["resume", parent["run_id"]], env)
    resumed_run, resumed = manifest_at(root, report, 0, "completed", commit)
    require(resumed["resumed_from"] == parent["run_id"] and resumed["run_id"] != parent["run_id"],
            "Completed resume does not identify the interrupted parent")
    require(agreement.read(parent_run / "manifest.json") == parent
            and agreement.digest(parent_run / CHECKPOINT) == parent_artefacts[CHECKPOINT],
            "Resume modified the parent manifest or checkpoint")

    baseline_root = output / "uninterrupted-store"
    report = command(cli, baseline_root, output, "uninterrupted", launch, env)
    baseline_run, baseline = manifest_at(baseline_root, report, 0, "completed", commit)
    metadata, paths = archive.check_archive(baseline_run, baseline, study, "cuda")
    require("resumed_from" not in baseline and baseline["engine"] == resumed["engine"] == parent["engine"],
            "Runs changed execution provenance")
    resolved = baseline["resolved_study_sha256"]
    require(resolved == parent["resolved_study_sha256"] == resumed["resolved_study_sha256"],
            "Resolved study digest differs between the CUDA runs")
    baseline_artefacts = artefacts(baseline)
    baseline_fields = {
        path: digest for path, digest in baseline_artefacts.items() if path.startswith("fields/")
    }
    require(archive.field_inventory(resumed_run, resumed) == baseline_fields,
            "Resumed field metadata or chunks differ from uninterrupted CUDA")
    for path in (MAXIMA, SERIES):
        require(artefacts(resumed)[path] == baseline_artefacts[path],
                f"Resumed archive differs from uninterrupted CUDA: {path}")
    require(resumed["diagnostics"] == baseline["diagnostics"] and resumed["warnings"] == baseline["warnings"]
            and resumed["exit_code"] == 0, "Resumed summary or warnings differ from uninterrupted CUDA")
    for chunks in paths.values():
        for index in range(int(parent_time // PERIOD_S) + 1):
            path = chunks[index]
            require(parent_artefacts[path] == agreement.digest(parent_run / path) == baseline_fields[path],
                    f"The interrupted field prefix differs: {path}")
    initial_depth, next_depth = (gzip.decompress((baseline_run / path).read_bytes())
                                 for path in paths["depth"][:2])
    require(initial_depth != next_depth, "Depth did not change at 60 s")
    require(executable_digests == {path.name: agreement.digest(path) for path in binaries},
            "Release binary changed during the restart check")

    return {
        "status": "pass",
        "request_sha256": agreement.digest(source),
        "resolved_study_sha256": resolved,
        "binaries_sha256": executable_digests,
        "engine": baseline["engine"],
        "trigger": trigger,
        "interrupted_at_s": parent_time,
        "checkpoint_sha256": parent_artefacts[CHECKPOINT],
        "resume_refusals": {"hidden_device": hidden, "different_build": stale},
        "resumed_run_id": resumed["run_id"],
        "uninterrupted_run_id": baseline["run_id"],
        "matching_field_artefacts": len(baseline_fields),
        "maxima_sha256": baseline_artefacts[MAXIMA],
        "series_sha256": baseline_artefacts[SERIES],
        "times_s": metadata["times"],
        "diagnostics": baseline["diagnostics"],
    }

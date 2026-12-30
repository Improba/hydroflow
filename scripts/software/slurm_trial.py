#!/usr/bin/env python3
"""Build and exercise HydroFlow on a single local Slurm node."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import tempfile
import time
import uuid


from slurm_support import (
    BINARIES, RECIPE, ROOT, RUST_IMAGE, TARGET, build_binaries, command, container_running, docker, json_file,
    node_command, record, require, sha256, slurm_image, wait_for_node, write_study,
)

from slurm_workflow import EXTENDED_TASKS, STAGING, collect_job_logs, run_workflow


REFERENCE_IMAGE = "sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7"
JOB_STATE = re.compile(r"(?:^| )JobState=(\S+)")
ACTIVE = {"PENDING", "RUNNING", "COMPLETING", "CONFIGURING"}


def stage(container, work, binaries, study, recipe):
    docker("exec", container, "install", "-d", "/probe/bin")
    docker("exec", container, "install", "-d", "-o", "hydroflow", "/probe/work")
    for name in BINARIES:
        docker("cp", binaries / name, f"{container}:/probe/bin/{name}")
    docker("cp", recipe / "probe.sh", f"{container}:/probe/probe.sh")
    docker("cp", study, f"{container}:/probe/study.json")
    invalid = json.loads(study.read_bytes())
    invalid["conditions"]["duration_s"] = 0
    json_file(work / "invalid.json", invalid)
    docker("cp", work / "invalid.json", f"{container}:/probe/invalid.json")


def wait_for_job(container, job, evidence, scheduler):
    deadline = time.monotonic() + 90
    with (evidence / "scheduler.log").open("w", encoding="utf-8") as log:
        while time.monotonic() < deadline:
            status = node_command(container, "scontrol", "--oneliner", "show", "job", job, timeout=5)
            log.write(status.stdout)
            state = JOB_STATE.search(status.stdout)
            require(state, "scheduler returned no job state")
            scheduler["state"] = state[1]
            if state[1] not in ACTIVE:
                require(state[1] == "COMPLETED" and " ExitCode=0:0 " in status.stdout,
                        f"Slurm job {job} ended in {state[1]}")
                return
            time.sleep(0.5)
    raise RuntimeError(f"Slurm job {job} did not complete")


def verify_archive(container, commit, evidence):
    docker("cp", f"{container}:/probe/work/run.json", evidence / "run.json")
    manifest = json.loads((evidence / "run.json").read_bytes())
    run_id = manifest["run_id"]
    require(re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]*", run_id), "invalid run ID returned by CLI")
    require(manifest["state"] == "completed" and manifest["model"] == "swe_2d"
            and manifest["engine"]["commit"] == commit and manifest["resources"]["cpu_threads"] == 1
            and manifest["diagnostics"] and manifest["artefacts"], "unexpected hydraulic run manifest")
    root = "/probe/work/runs"
    corrupted = "/probe/work/corrupted"
    archive = f"{root}/{run_id}"
    node_command(container, "mkdir", corrupted)
    node_command(container, "cp", "-a", archive, corrupted)
    node_command(container, "sh", "-c", 'printf x >>"$1"', "archive-control",
                 f"{corrupted}/{run_id}/events.jsonl")
    cli = "/probe/bin/hydroflow"
    rejected = node_command(container, cli, "--root", corrupted, "inspect", run_id, check=False)
    require(record(evidence / "archive-rejection.log", rejected) != 0
            and "integrity check failed" in rejected.stderr,
            "CLI did not detect the changed archive inventory")
    verified = node_command(container, cli, "--root", root, "inspect", run_id)
    require(json.loads(verified.stdout) == manifest, "verified archive manifest differs from the job result")
    archive_root = evidence / "archives"
    archive_root.mkdir()
    docker("cp", f"{container}:{archive}", archive_root / run_id)
    return {"run_id": run_id, "archive_inventory_verified": True, "changed_inventory_rejected": True}


def run_probe(container, work, binaries, study, commit, evidence, summary, recipe):
    scheduler = summary["scheduler"]
    packages = node_command(
        container, "dpkg-query", "-W", "-f=${Package} ${Version}\\n",
        "munge", "slurm-client", "slurmctld", "slurmd", "slurm-wlm-basic-plugins",
    )
    record(evidence / "packages.log", packages)
    stage(container, work, binaries, study, recipe)
    cli = "/probe/bin/hydroflow"
    invalid = node_command(container, cli, "validate", "/probe/invalid.json", check=False)
    require(record(evidence / "study-rejection.log", invalid) == 3,
            "CLI accepted the invalid hydraulic study")
    node_command(container, cli, "validate", "/probe/study.json")
    submission = node_command(
        container, "sbatch", "--parsable", "--nodes=1", "--ntasks=1", "--cpus-per-task=1", "--mem=128M",
        "--time=00:01:00", "--chdir=/probe/work", "--output=/probe/work/job.log", "/probe/probe.sh",
    )
    job = submission.stdout.strip()
    require(re.fullmatch(r"[1-9][0-9]*", job), "unexpected Slurm submission ID")
    scheduler["job_id"] = job
    wait_for_job(container, job, evidence, scheduler)
    require("uid=10001 interface=lo" in docker("exec", container, "cat", "/probe/work/job.log").stdout,
            "probe job did not confirm loopback-only networking and non-root identity")
    summary["probe"] = verify_archive(container, commit, evidence)


def phase_preview(scope, resources, foreign, evidence):
    # The isolated, unused network exists solely to exercise phase discovery.
    env = dict(os.environ, GIT_ALLOW_PROTOCOL="")
    phase = command(
        "scripts/clean.sh", "phase", "--keep-image", REFERENCE_IMAGE, timeout=120, env=env, cwd=scope,
    )
    rows = [line for line in phase.stdout.splitlines()
            if any(item in line for item in resources + (REFERENCE_IMAGE, foreign))]
    (evidence / "cleanup-phase.log").write_text("\n".join(rows) + "\n", encoding="utf-8")
    require(all(any(item in row and row.startswith("Candidat") for row in rows) for item in resources),
            "phase cleanup missed an owned Docker resource")
    require(foreign not in phase.stdout, "phase cleanup included the unrelated container")


def clean_lot(scope, lot, container, foreign, evidence):
    env = dict(os.environ, GIT_ALLOW_PROTOCOL="")
    preview = command("scripts/clean.sh", "lot", lot, env=env, cwd=scope)
    record(evidence / "cleanup-lot-preview.log", preview)
    require(not container or container in preview.stdout, "lot cleanup missed the Slurm container")
    require(not foreign or foreign not in preview.stdout, "lot cleanup included the unrelated container")
    applied = command("scripts/clean.sh", "lot", lot, "--apply", env=env, cwd=scope, check=False)
    require(record(evidence / "cleanup-lot.log", applied) == 0, "lot cleanup failed")
    if container:
        require(docker("container", "inspect", container, check=False).returncode != 0,
                "labelled scheduler container survived lot cleanup")
    if foreign:
        require(container_running(foreign), "unrelated container did not survive lot cleanup")


def trial(mode, evidence_dir):
    commit = command("git", "rev-parse", "HEAD").stdout.strip()
    workspace = ROOT / ".work"
    require(workspace.resolve() == workspace and not workspace.is_mount(), "trial scratch must be local")
    workspace.mkdir(exist_ok=True)
    evidence_root = evidence_dir or workspace / "evidence"
    if evidence_dir:
        require(evidence_root.is_dir() and not any(evidence_root.iterdir()),
                "the evidence parent must be an existing empty directory")
    require(evidence_root.absolute() == evidence_root.resolve()
            and evidence_root.resolve().is_relative_to(workspace), "trial evidence must be inside .work")
    lot = f"{'scheduler' if mode == 'probe' else 'dispatch'}-{uuid.uuid4().hex[:12]}"
    evidence = evidence_root.resolve() / lot
    evidence.mkdir(parents=True)
    print(f"Slurm {mode} evidence will be saved to {evidence}", flush=True)
    with tempfile.TemporaryDirectory(prefix=f"{lot}-", dir=workspace) as directory:
        scope = Path(directory)
        command("git", "init", "--quiet", "--template=", cwd=scope)
        (scope / "scripts").mkdir()
        for name in ("clean.sh", "cleanup.py", "cleanup_docker.py", "cleanup_git.py", "cleanup_github.py"):
            shutil.copy2(ROOT / "scripts" / name, scope / "scripts" / name)
        work = scope / ".work" / "lots" / lot
        work.mkdir(parents=True)
        run_trial(scope, work, lot, commit, evidence, mode)
    print(f"Slurm {mode} passed. Evidence at {evidence / 'report.json'}")


def local_docker_version():
    endpoint = os.environ.get("DOCKER_HOST")
    if os.environ.get("DOCKER_CONTEXT") or not endpoint:
        context = docker("context", "show").stdout.strip()
        endpoint = docker(
            "context", "inspect", "--format", '{{(index .Endpoints "docker").Host}}', context,
        ).stdout.strip()
    require(endpoint.startswith("unix://"), "the Slurm probe requires a local Unix Docker socket")
    return docker("version", "--format", "{{.Server.Version}}").stdout.strip()


def stop_trial_jobs(container, evidence):
    if not container_running(container):
        return []
    initial = node_command(container, "squeue", "--noheader", "--format", "%F")
    jobs = sorted(set(initial.stdout.split()))
    require(all(re.fullmatch(r"[1-9][0-9]*", job) for job in jobs), "unexpected Slurm cleanup job IDs")
    if jobs:
        # The Docker node is isolated from other schedulers and its jobs are private to this trial.
        cancelled = node_command(container, "scancel", *jobs, check=False)
        record(evidence / "cleanup-cancel.log", cancelled)
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            queued = node_command(container, "squeue", "--noheader", "--format", "%F")
            if not queued.stdout.strip():
                return jobs
            time.sleep(0.5)
        raise RuntimeError("outstanding trial jobs survived cancellation")
    return jobs


def remove_trial_volume(lot, volume, evidence):
    inspected = docker("volume", "inspect", "--format", "{{json .Labels}}", volume)
    labels = json.loads(inspected.stdout)
    require(labels == {"project": "hydroflow", "component": "local-slurm", "lot": lot},
            "scheduler volume ownership changed")
    result = docker("volume", "rm", "--", volume, check=False)
    require(record(evidence / "cleanup-volume.log", result) == 0, "trial scheduler volume removal failed")
    require(docker("volume", "inspect", volume, check=False).returncode != 0,
            "trial scheduler volume survived cleanup")


def record_scheduler(container, summary):
    scheduler = summary["scheduler"] = {"node": wait_for_node(container)}
    scheduler["version"] = node_command(container, "sbatch", "--version").stdout.strip()


def run_trial(scope, work, lot, commit, evidence, mode):
    summary = {"schema_version": 1, "commit": commit, "lot": lot, "passed": False, "mode": mode}
    container = foreign = image = volume = network = None
    offline = mode != "probe"
    try:
        # Check daemon access before copying the Cargo cache.
        summary["docker_version"] = local_docker_version()
        binaries, source = build_binaries(work, lot, evidence, commit, offline=offline)
        summary["build"] = {
            "image": RUST_IMAGE, "target": TARGET, "lock_sha256": sha256(source / "Cargo.lock"),
            "binaries_sha256": {name: sha256(binaries / name) for name in BINARIES},
            "static_elf_verified": True, "dynamic_elf_rejected": True,
        }
        study, frozen_digest = write_study(source, evidence)
        summary["fixture"] = {"study_sha256": sha256(study), "frozen_a03_export_sha256": frozen_digest}
        recipe = source / RECIPE
        summary["image"] = slurm_image(recipe, evidence, offline=offline)
        image = summary["image"]["id"]
        volume = docker(
            "volume", "create", "--label=project=hydroflow", "--label=component=local-slurm",
            f"--label=lot={lot}", f"hydroflow-{lot}",
        ).stdout.strip()
        container = docker(
            "run", "--detach", "--pull=never", "--network=none", "--security-opt=no-new-privileges",
            "--hostname=hydroflow-node", "--add-host=hydroflow-node:127.0.0.1", "--cpus=1", "--memory=768m",
            "--label=project=hydroflow", f"--label=lot={lot}", "-e", f"HYDROFLOW_LOT={lot}",
            "--mount", f"type=volume,src={volume},dst=/var/lib/hydroflow-slurm", image,
        ).stdout.strip()
        policy = json.loads(docker("container", "inspect", container).stdout)[0]["HostConfig"]
        require(policy["NetworkMode"] == "none" and not policy["Privileged"] and not policy["CapAdd"],
                "unexpected Docker isolation settings")
        summary["isolation"] = {
            "network": "none", "privileged": False, "added_capabilities": [],
            "cpus": policy["NanoCpus"] / 1e9, "memory_bytes": policy["Memory"],
        }
        record_scheduler(container, summary)
        if offline:
            count = EXTENDED_TASKS if mode == "extended" else 2
            run_workflow(container, binaries, study, commit, evidence, summary, count)
        else:
            run_probe(container, work, binaries, study, commit, evidence, summary, recipe)
            # Override the image's inherited project label for this unrelated control.
            foreign = docker(
                "run", "--detach", "--rm", "--pull=never", "--network=none", "--entrypoint=/bin/sleep",
                "--label=project=slurm-control", image, "180",
            ).stdout.strip()
            network = docker(
                "network", "create", "--internal", "--label=project=hydroflow",
                "--label=component=local-slurm",
                f"--label=lot={lot}", f"hydroflow-{lot}",
            ).stdout.strip()
            phase_preview(scope, (container, image, volume, network), foreign, evidence)
    except BaseException as error:
        summary["failure"] = str(error) or type(error).__name__
        raise
    finally:
        try:
            cleanup_trial(scope, work, lot, container, foreign, volume, network, image, evidence, summary)
            summary["passed"] = "failure" not in summary
        except BaseException as error:
            summary["cleanup_failure"] = str(error) or type(error).__name__
            raise
        finally:
            if foreign:
                docker("container", "rm", "--force", "--", foreign, check=False)
            json_file(evidence / "report.json", summary)
    require(summary["passed"], f"Slurm {mode} did not pass")


def cleanup_trial(scope, work, lot, container, foreign, volume, network, image, evidence, summary):
    cleanup = summary["cleanup"] = {}
    try:
        if container:
            record(evidence / "slurm.log", docker("logs", container, check=False))
            cleanup["jobs_cancelled"] = stop_trial_jobs(container, evidence)
            if summary["mode"] == "probe":
                docker("cp", f"{container}:/probe/work/job.log", evidence / "job.log", check=False)
            elif container_running(container):
                collect_job_logs(container, evidence, STAGING)
    finally:
        # The exported sources contain a validation tree that the cleaner protects.
        source = work / "source"
        if source.exists():
            shutil.rmtree(source)
        clean_lot(scope, lot, container, foreign, evidence)
        require(not work.exists(), "lot scratch directory survived cleanup")
        cleanup["container_removed"] = container
        cleanup["scratch_removed"] = True
        if volume and summary["mode"] != "probe":
            remove_trial_volume(lot, volume, evidence)
            cleanup["volume_removed"] = volume
        if network:
            cleanup.update(unrelated_container_preserved=foreign, phase_volume=volume,
                           phase_network=network, phase_image=image)
        if image:
            docker("image", "inspect", image)
            cleanup["image_retained"] = image


def interrupt(_signal, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--probe", dest="mode", action="store_const", const="probe",
                       help="run the offline portability probe")
    modes.add_argument("--workflow", dest="mode", action="store_const", const="workflow",
                       help="verify the two-task campaign and held cancellation on local Slurm")
    modes.add_argument("--extended", dest="mode", action="store_const", const="extended",
                       help=f"repeat the same verification with {EXTENDED_TASKS} completed tasks")
    parser.add_argument("--evidence-dir", type=Path, help="existing empty evidence parent inside .work")
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, interrupt)
    try:
        trial(args.mode, args.evidence_dir)
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError, KeyboardInterrupt) as error:
        parser.exit(1, f"Slurm {args.mode} failed: {str(error) or 'interrupted'}\n")


if __name__ == "__main__":
    main()

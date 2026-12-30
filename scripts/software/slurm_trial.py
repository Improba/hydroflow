#!/usr/bin/env python3
"""Build and run the offline single-node Slurm portability probe."""

import argparse
import hashlib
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


ROOT = Path(__file__).resolve().parents[2]
RECIPE = ROOT / "scripts/software/slurm"
RUST_IMAGE = "rust@sha256:4fec02de605563c297c78a31064c8335bc004fa2b0bf406b1b99441da64e2d2d"
REFERENCE_IMAGE = "sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7"
TARGET = "x86_64-unknown-linux-musl"
BINARIES = ("hydroflow", "hydroflow-runner")
JOB_STATE = re.compile(r"(?:^| )JobState=(\S+)")
ACTIVE = {"PENDING", "RUNNING", "COMPLETING", "CONFIGURING"}
ELF_MACHINE = "Advanced Micro Devices X86-64"


def command(*args, check=True, timeout=60, env=None, cwd=ROOT):
    result = subprocess.run(
        args, cwd=cwd, capture_output=True, text=True, timeout=timeout, env=env,
        stdin=subprocess.DEVNULL,
    )
    if check and result.returncode:
        display = " ".join(map(str, args))
        raise RuntimeError(f"{display} failed ({result.returncode}): {result.stderr.strip()}")
    return result


def docker(*args, **options):
    return command("docker", *args, **options)


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def json_file(path, data):
    path.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def record(path, result):
    path.write_text(result.stdout + result.stderr, encoding="utf-8")
    return result.returncode


def static_binary(path):
    output = command("readelf", "-hW", "-lW", "-dW", path).stdout
    return ELF_MACHINE in output and not re.search(r"^\s*INTERP\b|\(NEEDED\)", output, re.MULTILINE)


def build_binaries(work, lot, evidence, commit):
    source = work / "source"
    registry = work / "cargo/registry"
    (source / ".work").mkdir(parents=True)
    (work / "target").mkdir()
    registry.mkdir(parents=True)
    with (work / "source.tar").open("wb") as stream:
        subprocess.run(["git", "archive", commit], cwd=ROOT, stdout=stream, check=True, timeout=60)
    command("tar", "-xf", work / "source.tar", "-C", source)
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    for entry in ("cache", "index"):
        shutil.copytree(cargo_home / "registry" / entry, registry / entry)
    if docker("image", "inspect", RUST_IMAGE, check=False).returncode:
        docker("pull", "--platform=linux/amd64", RUST_IMAGE, timeout=300)
    # Use the toolchain already installed in the image. Rustup would try to
    # resolve the toolchain file's extra components even though Cargo is offline.
    build = (
        'toolchain_dir=$(echo /usr/local/rustup/toolchains/*-x86_64-unknown-linux-musl); '
        'export PATH="$toolchain_dir/bin:$PATH"; '
        'rustc -vV && '
        f'cargo build --frozen --release --target {TARGET} '
        '-p hydroflow-app --bin hydroflow-runner -p hydroflow-cli --bin hydroflow && '
        f'cargo test --frozen --release --target {TARGET} '
        '--config profile.release.package.xtask.opt-level=0 '
        '-p xtask --bin xtask export_water_column_for_diagnostics -- --ignored --nocapture'
    )
    result = docker(
        "run", "--rm", "--pull=never", "--network=none", "--platform=linux/amd64",
        "--label=project=hydroflow", f"--label=lot={lot}", "--user", f"{os.getuid()}:{os.getgid()}",
        "-e", "CARGO_HOME=/cargo", "-e", "CARGO_TARGET_DIR=/target", "-e", "CARGO_BUILD_JOBS=2",
        "-e", f"HYDROFLOW_BUILD_COMMIT={commit}", "-e", f"HYDROFLOW_LOT={lot}",
        "--mount", f"type=bind,src={work / 'cargo'},dst=/cargo",
        "--mount", f"type=bind,src={source},dst=/source",
        "--mount", f"type=bind,src={work / 'target'},dst=/target",
        "--workdir=/source", RUST_IMAGE, "sh", "-ec", build, timeout=600, check=False,
    )
    require(record(evidence / "build.log", result) == 0, "locked musl build failed")
    require(not static_binary(Path("/bin/sh")), "dynamic ELF control was accepted")
    binaries = work / "target" / TARGET / "release"
    for name in BINARIES:
        require(static_binary(binaries / name), f"{name} is not a static x86-64 ELF")
    return binaries, source


def write_study(source, evidence):
    frozen = source / ".work/a03.json"
    initial = json.loads(frozen.read_bytes())
    # Adapt the exact exported A03 fields to the production time-based form.
    # Retain the frozen geometry, state, walls and roughness, with four seconds
    # of simulated time to exercise two writes and a final frame.
    study = json.loads((source / "crates/hydroflow-model/examples/hydraulic.json").read_bytes())
    study["name"] = "A03 dry-front Slurm portability probe"
    domain = study["domain"]
    width = initial["nx"]
    domain["grid"].update(columns=width, rows=initial["ny"],
                          cell_width_m=initial["dx"], cell_height_m=initial["dy"])
    # The frozen solver fixture starts at the southwest corner. The public
    # SWE study stores its rows from north to south.
    for field in ("bed", "h", "qx", "qy"):
        values = initial[field]
        initial[field] = [
            value for row in reversed(range(initial["ny"])) for value in values[row * width:(row + 1) * width]
        ]
    domain["terrain"]["elevation_m"] = initial["bed"]
    conditions = study["conditions"]
    conditions["initial"] = {key: initial[field] for key, field in (
        ("depth_m", "h"), ("qx_m2_s", "qx"), ("qy_m2_s", "qy"),
    )}
    for boundary in conditions["boundaries"]:
        boundary["end_index_exclusive"] = domain["grid"][
            "columns" if boundary["edge"] in {"north", "south"} else "rows"
        ]
    study["numerics"].update({key: initial[key] for key in ("gravity", "cfl", "dry_depth", "manning")})
    path = evidence / "study.json"
    json_file(path, study)
    return path, sha256(frozen)


def build_image(evidence):
    recipe = {path.name: sha256(path) for path in sorted(RECIPE.iterdir()) if path.is_file()}
    recipe_id = hashlib.sha256(json.dumps(recipe, sort_keys=True).encode()).hexdigest()
    tag = f"hydroflow-slurm:{recipe_id}"
    existing = docker("image", "inspect", tag, check=False)
    if existing.returncode:
        result = docker(
            "build", "--platform=linux/amd64", "--label", f"recipe={recipe_id}", "--tag", tag,
            RECIPE, check=False, timeout=300,
        )
        require(record(evidence / "image-build.log", result) == 0, "Slurm image build failed")
        existing = docker("image", "inspect", tag)
    image = json.loads(existing.stdout)[0]
    labels = image["Config"]["Labels"]
    require(labels.get("project") == "hydroflow" and labels.get("recipe") == recipe_id
            and image["Architecture"] == "amd64", "local Slurm image identity differs from recipe")
    base = (RECIPE / "Dockerfile").read_text(encoding="utf-8").splitlines()[0].split()[1]
    return {"base": base, "id": image["Id"], "tag": tag, "recipe_sha256": recipe}


def container_running(container):
    status = docker("container", "inspect", "--format", "{{.State.Running}}", container, check=False)
    return status.returncode == 0 and status.stdout.strip() == "true"


def node_command(container, *args, **options):
    return docker("exec", "--user", "hydroflow", container, *args, **options)


def wait_for_node(container):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        require(container_running(container), "Slurm controller container exited")
        result = node_command(container, "sinfo", "--noheader", "--format", "%t %N", check=False, timeout=5)
        if result.returncode == 0 and result.stdout.strip() == "idle hydroflow-node":
            return result.stdout.strip()
        time.sleep(0.5)
    raise RuntimeError("local Slurm node did not become idle")


def stage(container, work, binaries, study):
    docker("exec", container, "install", "-d", "/probe/bin")
    docker("exec", container, "install", "-d", "-o", "hydroflow", "/probe/work")
    for name in BINARIES:
        docker("cp", binaries / name, f"{container}:/probe/bin/{name}")
    docker("cp", RECIPE / "probe.sh", f"{container}:/probe/probe.sh")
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


def run_probe(container, work, binaries, study, commit, evidence, summary):
    scheduler = summary["scheduler"] = {"node": wait_for_node(container)}
    scheduler["version"] = node_command(container, "sbatch", "--version").stdout.strip()
    packages = node_command(
        container, "dpkg-query", "-W", "-f=${Package} ${Version}\\n",
        "munge", "slurm-client", "slurmctld", "slurmd", "slurm-wlm-basic-plugins",
    )
    record(evidence / "packages.log", packages)
    stage(container, work, binaries, study)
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


def probe():
    commit = command("git", "rev-parse", "HEAD").stdout.strip()
    workspace = ROOT / ".work"
    require(workspace.resolve() == workspace, "probe scratch must be local to this worktree")
    lot = f"scheduler-{uuid.uuid4().hex[:12]}"
    evidence = workspace / "evidence" / lot
    evidence.mkdir(parents=True)
    print(f"Slurm probe evidence will be saved to {evidence}", flush=True)
    with tempfile.TemporaryDirectory(prefix=f"{lot}-", dir=workspace) as directory:
        scope = Path(directory)
        command("git", "init", "--quiet", "--template=", cwd=scope)
        (scope / "scripts").mkdir()
        for name in ("clean.sh", "cleanup.py", "cleanup_docker.py", "cleanup_git.py", "cleanup_github.py"):
            shutil.copy2(ROOT / "scripts" / name, scope / "scripts" / name)
        work = scope / ".work" / "lots" / lot
        work.mkdir(parents=True)
        run_trial(scope, work, lot, commit, evidence)
    print(f"Slurm probe passed. Evidence at {evidence / 'report.json'}")


def local_docker_version():
    endpoint = os.environ.get("DOCKER_HOST")
    if os.environ.get("DOCKER_CONTEXT") or not endpoint:
        context = docker("context", "show").stdout.strip()
        endpoint = docker(
            "context", "inspect", "--format", '{{(index .Endpoints "docker").Host}}', context,
        ).stdout.strip()
    require(endpoint.startswith("unix://"), "the Slurm probe requires a local Unix Docker socket")
    return docker("version", "--format", "{{.Server.Version}}").stdout.strip()


def run_trial(scope, work, lot, commit, evidence):
    summary = {"commit": commit, "lot": lot, "passed": False}
    container = foreign = image = volume = network = None
    try:
        # Check daemon access before copying the Cargo cache.
        summary["docker_version"] = local_docker_version()
        binaries, source = build_binaries(work, lot, evidence, commit)
        summary["build"] = {
            "image": RUST_IMAGE, "target": TARGET, "lock_sha256": sha256(source / "Cargo.lock"),
            "binaries_sha256": {name: sha256(binaries / name) for name in BINARIES},
            "static_elf_verified": True, "dynamic_elf_rejected": True,
        }
        study, frozen_digest = write_study(source, evidence)
        summary["fixture"] = {"study_sha256": sha256(study), "frozen_a03_export_sha256": frozen_digest}
        summary["image"] = build_image(evidence)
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
        summary["isolation"] = {"network": "none", "privileged": False, "added_capabilities": []}
        run_probe(container, work, binaries, study, commit, evidence, summary)
        # Docker inherits labels from its image. Override the project label
        # so this live control falls outside both lot and phase ownership.
        foreign = docker(
            "run", "--detach", "--rm", "--pull=never", "--network=none", "--entrypoint=/bin/sleep",
            "--label=project=slurm-control", image, "180",
        ).stdout.strip()
        network = docker(
            "network", "create", "--internal", "--label=project=hydroflow", "--label=component=local-slurm",
            f"--label=lot={lot}", f"hydroflow-{lot}",
        ).stdout.strip()
        phase_preview(scope, (container, image, volume, network), foreign, evidence)
    except BaseException as error:
        summary["failure"] = str(error) or type(error).__name__
        raise
    finally:
        try:
            if container:
                job = summary.get("scheduler", {}).get("job_id")
                if job and summary["scheduler"].get("state") in ACTIVE | {None}:
                    node_command(container, "scancel", job, check=False)
                docker("cp", f"{container}:/probe/work/job.log", evidence / "job.log", check=False)
                record(evidence / "slurm.log", docker("logs", container, check=False))
            # The exported sources contain a validation tree that the cleaner
            # protects. Remove this exact disposable snapshot before the preview.
            source_snapshot = work / "source"
            if source_snapshot.exists():
                shutil.rmtree(source_snapshot)
            clean_lot(scope, lot, container, foreign, evidence)
            require(not work.exists(), "lot scratch directory survived cleanup")
            if network:
                summary["cleanup"] = {
                    "container_removed": container, "unrelated_container_preserved": foreign,
                    "phase_volume": volume, "phase_network": network, "phase_image": image,
                }
            summary["passed"] = "failure" not in summary and "cleanup" in summary and "probe" in summary
        except BaseException as error:
            summary["cleanup_failure"] = str(error) or type(error).__name__
            raise
        finally:
            if foreign:
                docker("container", "rm", "--force", "--", foreign, check=False)
            json_file(evidence / "report.json", summary)
    require(summary["passed"], "Slurm probe did not pass")


def interrupt(_signal, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--probe", action="store_true", required=True, help="run the offline probe")
    parser.parse_args()
    signal.signal(signal.SIGTERM, interrupt)
    try:
        probe()
    except (OSError, RuntimeError, subprocess.SubprocessError, KeyboardInterrupt) as error:
        parser.exit(1, f"Slurm probe failed: {str(error) or 'interrupted'}\n")


if __name__ == "__main__":
    main()

"""Shared build and container utilities for the offline local Slurm trials."""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time


ROOT = Path(__file__).resolve().parents[2]
RECIPE = Path("scripts/software/slurm")
RUST_IMAGE = "rust@sha256:4fec02de605563c297c78a31064c8335bc004fa2b0bf406b1b99441da64e2d2d"
TARGET = "x86_64-unknown-linux-musl"
BINARIES = ("hydroflow", "hydroflow-runner")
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


def build_binaries(work, lot, evidence, commit, *, offline):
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
        require(not offline, f"the pinned musl build image must be available locally: {RUST_IMAGE}")
        docker("pull", "--platform=linux/amd64", RUST_IMAGE, timeout=300)
    # Use the toolchain already installed in the image. Rustup would try to
    # resolve the toolchain file's extra components even though Cargo is offline.
    build = (
        'toolchain_dir=$(echo /usr/local/rustup/toolchains/*-x86_64-unknown-linux-musl); '
        'export PATH="$toolchain_dir/bin:$PATH"; '
        'rustc -vV && '
        f'nice -n 10 cargo build --frozen --release --target {TARGET} '
        '-p hydroflow-app --bin hydroflow-runner -p hydroflow-cli --bin hydroflow && '
        f'nice -n 10 cargo test --frozen --release --target {TARGET} '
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


def slurm_image(recipe_path, evidence, *, offline):
    recipe = {path.name: sha256(path) for path in sorted(recipe_path.iterdir()) if path.is_file()}
    recipe_id = hashlib.sha256(json.dumps(recipe, sort_keys=True).encode()).hexdigest()
    tag = f"hydroflow-slurm:{recipe_id}"
    existing = docker("image", "inspect", tag, check=False)
    if existing.returncode:
        require(not offline, f"the pinned Slurm recipe image must be available locally: {tag}")
        result = docker(
            "build", "--platform=linux/amd64", "--label", f"recipe={recipe_id}", "--tag", tag,
            recipe_path, check=False, timeout=300,
        )
        require(record(evidence / "image-build.log", result) == 0, "Slurm image build failed")
        existing = docker("image", "inspect", tag)
    image = json.loads(existing.stdout)[0]
    labels = image["Config"]["Labels"]
    require(labels.get("project") == "hydroflow" and labels.get("recipe") == recipe_id
            and image["Architecture"] == "amd64", "local Slurm image identity differs from recipe")
    base = (recipe_path / "Dockerfile").read_text(encoding="utf-8").splitlines()[0].split()[1]
    require("@sha256:" in base, "Slurm recipe base image is not pinned")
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

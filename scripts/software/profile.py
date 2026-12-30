"""Run interface, archive and cleanup workflows outside pull request CI."""

from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
REPORT = ROOT / "validation/reports/logiciel.md"


def capture(command):
    return subprocess.check_output(command, cwd=ROOT, text=True, timeout=180)


def local_scheduler(work, env):
    parent = Path(tempfile.mkdtemp(prefix="slurm-", dir=work))
    revision = capture(["git", "rev-parse", "HEAD"]).strip()
    start = time.monotonic()
    subprocess.run([
        sys.executable, "-B", "scripts/software/slurm_trial.py", "--workflow",
        "--evidence-dir", str(parent),
    ], cwd=ROOT, check=True, env=env)
    reports = list(parent.glob("dispatch-*/report.json"))
    if len(reports) != 1:
        raise RuntimeError("expected one local scheduler workflow report")
    raw = reports[0].read_bytes()
    report = json.loads(raw)
    if (report.get("passed") is not True or report.get("commit") != revision
            or report.get("mode") != "workflow" or not report.get("workflow")):
        raise RuntimeError("incomplete or stale local scheduler evidence")
    print(f"Scheduler report at {reports[0].relative_to(ROOT)}")
    return (
        "## Local Slurm campaign\n\n"
        f"- Verified the local workflow on `{revision}` in {time.monotonic() - start:.3f} s.\n"
        f"- Scheduler image `{report['image']['id']}`.\n"
        f"- Machine report SHA-256 `{hashlib.sha256(raw).hexdigest()}`.\n"
        "- Real cluster trial was not run.\n"
    )


def examples(target, env):
    # The unoptimised test build is unsuitable for reference-machine timings.
    subprocess.run(["cargo", "build", "--frozen", "--release", "--workspace", "--bins"],
                   cwd=ROOT, check=True, env=env)
    result = subprocess.check_output([
        sys.executable, "-B", "crates/hydroflow-server/tests/example_parity.py",
        str(target.parent / "release"),
    ], cwd=ROOT, text=True, env=env, timeout=2400)
    if not result.startswith("## Studio example replay") or result.count("### ") != 2:
        raise RuntimeError("expected both example journeys and replays")
    return result


def cuda(target, env, work):
    python = env.get("HYDROFLOW_CUDA_PYTHON")
    reference = env.get("HYDROFLOW_CUDA_REFERENCE")
    title = "## Optional CUDA execution\n\n"
    if not python and not reference:
        return title + "Not run. The default software profile requires no GPU.\n"
    if not (python and reference and Path(python).is_absolute() and Path(reference).is_absolute()):
        raise RuntimeError("Set both HYDROFLOW_CUDA_PYTHON and HYDROFLOW_CUDA_REFERENCE to absolute paths")
    release = (target.parent / "release").resolve()
    # Keep the optional workspace independent. Install only into a private
    # temporary directory, never overwrite a local companion during validation.
    parent = Path(tempfile.mkdtemp(prefix="cuda-", dir=work))
    build = parent / "build"
    name = "hydroflow-cuda-runner"
    subprocess.run([
        "cargo", "build", "--frozen", "--release", "--manifest-path", "accelerators/cuda/Cargo.toml",
        "--features", "runner", "--bin", name, "--target-dir", str(build),
    ], cwd=ROOT, check=True, env=env)
    with tempfile.TemporaryDirectory(dir=parent) as isolated:
        for binary in ("hydroflow", "hydroflow-runner", "hydroflow-server", name):
            source = build / "release" if binary == name else release
            shutil.copy2(source / binary, Path(isolated) / binary)
        dest = parent / "controls"
        subprocess.run([
            python, "-IB", "scripts/software/cuda_execution.py", "--reference", reference,
            "--bin-dir", isolated, "--output", str(dest),
        ], cwd=ROOT, env=env, check=True)
    raw = (dest / "report.json").read_bytes()
    report = json.loads(raw)
    revision = capture(["git", "rev-parse", "HEAD"]).strip()
    if report["status"] != "pass" or report["cases"]["cli-cuda"]["engine"]["commit"] != revision:
        raise RuntimeError("incomplete or stale native device evidence")
    print(f"Native report at {dest.relative_to(ROOT)}")
    return (title + f"- {len(report['cases'])} CLI and HTTP controls passed on `{revision}`.\n"
            f"- R02-x through both targets, manifest checks and pre-queue refusals.\n"
            f"- Machine report SHA-256 `{hashlib.sha256(raw).hexdigest()}`.\n")


def main():
    start = time.monotonic()
    work = ROOT / ".work"
    work.mkdir(exist_ok=True)
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "ci"
    install = ["ci", "--offline", "--ignore-scripts", "--no-audit", "--no-fund"]
    commands = [
        ["cargo", "build", "--frozen", "--profile", "ci", "--workspace", "--bins"],
        [sys.executable, "-B", "-m", "unittest", "discover", "-s", "scripts/software", "-v"],
        ["scripts/software/docker.sh"],
        ["scripts/software/docker_phase.sh"],
        ["npm", "--prefix", "front", *install],
        ["npm", "--prefix", "scripts/software/studio", *install],
        ["npm", "--prefix", "front", "run", "build"],
        ["node", "scripts/software/studio/check.mjs", str(target)],
    ]
    failed = True
    steps = []
    with tempfile.NamedTemporaryFile(mode="w", dir=REPORT.parent, delete=False) as out:
        try:
            for cmd in commands:
                before = time.monotonic()
                subprocess.run(cmd, check=True, env=env, cwd=ROOT)
                steps.append(time.monotonic() - before)
            evidence = capture([sys.executable, "-B", "crates/hydroflow-server/tests/parity.py", str(target)])
            if not evidence.strip():
                raise RuntimeError("no parity report")
            subprocess.run(["scripts/software/interchange/build.sh"], check=True, env=env, cwd=ROOT)
            studies = capture([
                sys.executable, "-B", "crates/hydroflow-server/tests/study_parity.py", str(target),
            ])
            if not studies.strip():
                raise RuntimeError("no study report")
            evidence = evidence.rstrip() + "\n\n" + studies
            campaigns = capture([
                sys.executable, "-B", "crates/hydroflow-server/tests/campaign_parity.py", str(target),
            ])
            if not campaigns.startswith("## Campaign parity"):
                raise RuntimeError("no campaign evidence")
            evidence = evidence.rstrip() + "\n\n" + campaigns
            evidence = evidence.rstrip() + "\n\n" + local_scheduler(work, env)
            evidence = evidence.rstrip() + "\n\n" + examples(target, env)
            evidence = evidence.rstrip() + "\n\n" + cuda(target, env, work)
            out.write(evidence.rstrip() + "\n\n## Software profile\n\n")
            out.write("Run `scripts/validate.sh logiciel` with locked dependencies and local Docker.\n")
            out.write("The hydraulic runs check software reproducibility. "
                      "See the [validation matrix](../../docs/science/validation.md) for accuracy.\n\n")
            labels = (
                "Build", "Isolated Git cleanup", "Docker lot cleanup", "Docker phase cleanup",
                "Offline Studio install", "Offline browser harness install", "Studio build",
                "Studio journeys in Chrome with and without WebGL",
            )
            for label, elapsed in zip(labels, steps, strict=True):
                out.write(f"- {label} passed in {elapsed:.3f} s.\n")
            out.write(f"- Total time including parity was {time.monotonic() - start:.3f} s.\n")
            failed = False
        finally:
            if failed:
                Path(out.name).unlink(missing_ok=True)
    os.replace(out.name, REPORT)
    print("Software checks passed. See validation/reports/logiciel.md.")


if __name__ == "__main__":
    main()

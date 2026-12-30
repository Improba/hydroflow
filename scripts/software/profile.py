"""Run interface, archive and cleanup workflows outside pull request CI."""

from pathlib import Path
import os
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
REPORT = ROOT / "validation/reports/logiciel.md"


def capture(command):
    return subprocess.check_output(command, cwd=ROOT, text=True, timeout=180)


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

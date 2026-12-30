"""Reproduce the two-probe baseline and qualify untimed native trajectories before any cost test."""

import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
if __package__:
    from . import check_distant as check
else:
    sys.path.insert(0, str(HERE))
    import check_distant as check

PROTOCOL = "8062b70c1a82753521e6637d536ee8799fb0cae9"
CPU = 1
BUILD = ["rustc", "--edition", "2024", "-O", "-C", "codegen-units=1", "-Dwarnings",
         "scripts/research/cost/main.rs", "-o"]


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def revision(pin):
    if (command("git", "rev-parse", "HEAD") != pin or
            command("git", "status", "--porcelain", "--untracked-files=all")):
        raise ValueError("use the full pinned revision in a clean checkout")
    subprocess.run(["git", "merge-base", "--is-ancestor", PROTOCOL, pin], cwd=ROOT, check=True)


def save(path, data):
    tmp = path.with_suffix(".partial")
    tmp.write_text(json.dumps(data, sort_keys=True, indent=2, allow_nan=False) + "\n")
    tmp.replace(path)


def identify(folder, pin):
    exe = folder / "solver"
    compiler = command("rustc", "-V")
    check.require(compiler.startswith("rustc 1.93.1 "), compiler)
    subprocess.run([*BUILD, exe], cwd=ROOT, check=True)
    inputs = [*sorted((HERE / "cost").glob("*.rs")), *sorted(HERE.glob("*distant*.py")),
              *sorted(HERE.glob("*spacing*.py")), ROOT / "docs/science/distant-cost.md",
              ROOT / "docs/science/packet-spacing.md", check.ANALYTICAL,
              check.s.REFERENCE, check.s.REFERENCE.with_name("spacing-controls.json")]
    return {
        "pin": pin, "protocol": PROTOCOL, "build": [*BUILD, "ARCHIVE/solver"],
        "binary_sha256": check.digest(exe), "compiler": compiler, "python": platform.python_version(),
        "numpy": check.np.__version__, "kernel": platform.release(),
        "sources": {str(p.relative_to(ROOT)): check.digest(p) for p in inputs},
        "cpu": sorted(os.sched_getaffinity(0)), "precision": "binary64",
        "scope": "Untimed uniform numerical trajectories only. No transition or runtime result.",
        "started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    }


def environment():
    for key in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS", "MKL_NUM_THREADS"):
        check.require(os.environ.get(key) == "1", f"set {key}=1 before launch")
    os.sched_setaffinity(0, {CPU})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True)
    parser.add_argument("--archive", required=True, type=Path)
    args = parser.parse_args()
    environment()
    revision(args.pin)
    folder = args.archive.resolve()
    folder.mkdir(mode=0o700)
    record = identify(folder, args.pin)
    exe = folder / "solver"
    record["complete"] = False
    report = folder / "qualification.json"
    save(report, record)
    try:
        check.qualify(folder, exe, record)
        revision(args.pin)
        check.require(record["binary_sha256"] == check.digest(exe), "changed executable")
        record["complete"] = True
    except Exception as error:
        record["failure"] = str(error)
        record["decision"] = {"status": "abstain"}
        raise
    finally:
        save(report, record)
    print(record["decision"])


if __name__ == "__main__":
    main()

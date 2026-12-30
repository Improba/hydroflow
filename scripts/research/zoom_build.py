"""Build the frozen D1 twice in a disposable local clone and identify both executables."""

import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

import numpy as np

from zoom_study import BASE, ROOT, TEMPLATE, digest, read, require, write
from zoom_trace import instrument_clone, patch_bytes

PROTOCOL = ROOT / "validation/reports/gates/d3/zoom/protocol.md"
FREEZE = "eecb8c011f1d13649100e0246b4ceefe4344cd5e"
BUILD = ["cargo", "build", "--frozen", "--release", "-p", "hydroflow-cli", "-p", "hydroflow-app",
         "--bins"]
NAMES = ("hydroflow", "hydroflow-runner")


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def identity():
    require(not git("status", "--porcelain", "--untracked-files=all"), "Dirty trial sources")
    subprocess.run(["git", "merge-base", "--is-ancestor", FREEZE, "HEAD"], cwd=ROOT, check=True)
    approved = subprocess.check_output(["git", "show", f"{FREEZE}:{PROTOCOL.relative_to(ROOT)}"],
                                       cwd=ROOT)
    require(hashlib.sha256(approved).hexdigest() ==
            "f3b939d10d10226e2d67f022393236a3b7b47d53560ca9078bc7ccc2a8b29185",
            "Wrong preregistration")
    require(PROTOCOL.read_bytes().startswith(approved), "Changed protocol")
    names = git("ls-files", "scripts/research", "scripts/software/cuda_archive.py").splitlines()
    sources = [ROOT / path for path in names] + [TEMPLATE, PROTOCOL, ROOT / "Cargo.lock"]
    return dict(revision=git("rev-parse", "HEAD"), tree=git("rev-parse", "HEAD^{tree}"),
                base=BASE, protocol=FREEZE, files={str(p.relative_to(ROOT)): digest(p) for p in sources})


def binaries(work):
    return {f"{kind}/{name}": digest(work / kind / name)
            for name in NAMES for kind in ("stock", "observed")}


def prepare(work):
    lock = identity()
    work.mkdir(parents=True)
    clone = work / "d1"
    subprocess.run(["git", "clone", "--local", "--no-checkout", "--quiet", ROOT, clone], check=True)
    subprocess.run(["git", "checkout", "--detach", "--quiet", BASE], cwd=clone, check=True)
    require(digest(clone / "Cargo.lock") == digest(ROOT / "Cargo.lock"), "Different D1 lock")
    for kind in ("stock", "observed"):
        if kind == "observed":
            (work / "trace.diff").write_bytes(instrument_clone(clone))
        (work / kind).mkdir()
        env = dict(os.environ, CARGO_TARGET_DIR=str(work / "target"), CARGO_INCREMENTAL="0")
        with (work / f"{kind}.log").open("xb") as log:
            subprocess.run(BUILD, cwd=clone, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
        for name in NAMES:
            shutil.copy2(work / "target/release" / name, work / kind / name)
    require(digest(work / "observed/hydroflow-runner") != digest(work / "stock/hydroflow-runner"),
            "Instrumentation missing")
    write(work / "build.json", dict(**lock, build=BUILD, patch=digest(work / "trace.diff"),
                                    binaries=binaries(work), rust=subprocess.check_output(
                                        ["rustc", "-Vv"], cwd=clone, text=True)))


def freeze(work, core):
    build = read(work / "build.json")
    require(build["binaries"] == binaries(work), "Different binaries")
    require(build["patch"] == digest(work / "trace.diff") == hashlib.sha256(patch_bytes(ROOT)).hexdigest(),
            "Different patch")
    require(all(build[k] == v for k, v in identity().items()), "Trial inputs changed after build")
    require(os.getpriority(os.PRIO_PROCESS, 0) == 10, "Use niceness 10")
    require(core in os.sched_getaffinity(0) and core != 0, "Invalid physical core")
    os.sched_setaffinity(0, {0})
    environment = {k: os.environ.get(k) for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS")}
    require(set(environment.values()) == {"1"}, "Set both numerical thread counts to one")
    require("HYDROFLOW_ZOOM_TRACE" not in os.environ, "Unexpected instrumentation path")
    environment.update(kernel=platform.release(), cpu=platform.machine(),
                       model=next(s.split(":", 1)[1].strip() for s in Path("/proc/cpuinfo").read_text()
                                  .splitlines() if s.startswith("model name")),
                       nice=10, observer_core=0, measured_core=core, workers=1,
                       python=sys.version, numpy=np.__version__,
                       rss="summed process tree, sampled every 5 ms",
                       clock="monotonic_ns", build_sha256=digest(work / "build.json"))
    write(work / "environment.json", environment)

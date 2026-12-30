"""Reproduce the fixed Q12-N experiment in a clean checkout. No timing in this command."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

import numpy as np
import scipy
import check_distant as prior
import mixed_audit
import mixed_controls
import mixed_oracle
import mixed_score

PROTOCOL = "ea5c7a301959e9e314e20557536cd36a02d8eea6"
CUBIC = ROOT / "validation/reports/research/distant-qualification.json"
BUILD = ["rustc", "--edition", "2024", "-O", "-C", "codegen-units=1", "-Dwarnings"]
SMALL = {"small-a": 5, "small-b": 5, "small-one": 12, "small-cubic": 0, "constant": 5}
FULL = {"one": 8192, "cubic": 0, "mixed": 1535}
DEADLINE = 1798826760
require = prior.require


def run(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, timeout=120).strip()


def check_checkout(pin):
    require(run("git", "rev-parse", "HEAD") == pin, "use the full pinned revision")
    require(not run("git", "status", "--porcelain", "--untracked-files=all"), "dirty checkout")
    subprocess.run(["git", "merge-base", "--is-ancestor", PROTOCOL, pin], cwd=ROOT, check=True)


def check_threads():
    require(os.sched_getaffinity(0) == {12, 13, 14, 15}, "use the four reserved science cores")
    for name in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
        require(os.environ.get(name) == "1", f"set {name}=1")


def compute(*args):
    return ["taskset", "-c", "12,13", *args]


def verify(function, case, output, audit):
    os.sched_setaffinity(0, {14, 15})
    return function(case, output, audit)


def checksum(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write(path, data):
    tmp = path.with_suffix(".partial")
    tmp.write_text(json.dumps(data, sort_keys=True, indent=2, allow_nan=False) + "\n")
    tmp.replace(path)


def build(folder, name, result):
    exe = folder / (name + "-solver")
    src = f"scripts/research/{name}/main.rs"
    subprocess.run(compute(*BUILD, src, "-o", exe), cwd=ROOT, check=True, timeout=120)
    result[name] = dict(build=[*BUILD, src, "-o", exe.name], binary_sha256=checksum(exe))
    return exe


def ledger(case, saved, output, audit):
    n, steps = (12, 8) if case in SMALL else (8192, 7168)
    one = (SMALL | FULL)[case]
    cubic = n - one
    saves = steps // 4 + 1
    shapes = int(cubic > 0)
    size = 8 * saves * (1 + 3*n)
    sizes = {"time.bin": 8 * (steps + 1), "mask.bin": n, "eta.bin": 8*n*(steps+1),
             "psi.bin": 16*(n+1)*(steps+1), "pressure.bin": 24*n*steps}
    expected = dict(cells=n, steps=steps, saves=saves, coefficients=n+cubic, one_faces=one,
                    cubic_faces=cubic, factorizations=2+shapes, launch_factorizations=shapes,
                    launch_solves=shapes, midpoint_solves=steps, endpoint_solves=saves,
                    setup_rhs_solves=2+3*shapes, retries=0, iterations=0, estimates=0, transfers=0,
                    bytes=size, audit_bytes=sum(sizes.values()) if audit else 0)
    require(expected == saved and all(type(v) is int for v in saved.values()),
            f"{case} work ledger differs: {saved} expected {expected}")
    require(output.stat().st_size == size, f"{case} native length differs")
    if audit:
        require({p.name: p.stat().st_size for p in audit.iterdir()} == sizes, "wrong audit lengths")


def refuse_invalid(exe, folder):
    checked = []
    for field in (0, 1):
        for token in (None, "false", "unknown", "0j", "NaN", "inf", "0.5", "-0.1", "1e-999"):
            args = ["0", "0"]
            args[field:field+1] = [] if token is None else [token]
            output = folder / "invalid.bin"
            rejected = subprocess.run(compute(exe, "small-a", *args, output), capture_output=True, timeout=10)
            require(rejected.returncode != 0 and not output.exists() and not rejected.stdout,
                    "invalid shear or current produced a prediction")
            checked.append(["current" if field == 0 else "shear", token])
    return checked


def simulate(case, folder, exe, entry):
    dest = folder / case
    dest.mkdir()
    audit = dest / "audit"
    args = [exe, case, "0", "0"]
    for mode in ("native", "diagnostic"):
        output = dest / f"{mode}.bin"
        extra = [audit] if mode == "diagnostic" else []
        with (dest / f"{mode}.stderr").open("xb") as err:
            raw = subprocess.check_output(compute(*args, output, *extra), stderr=err, timeout=600)
        (dest / f"{mode}.json").write_bytes(raw)
        saved = json.loads(raw)
        ledger(case, saved, output, audit if extra else None)
        entry[mode] = dict(work=saved, sha256=checksum(output))
    require(entry["native"]["sha256"] == entry["diagnostic"]["sha256"], "diagnostic path changed solution")
    return output, audit


def verify_case(case, folder, exe, result):
    print(f"Checking {case}", flush=True)
    entry = result["cases"][case] = {}
    output, audit = simulate(case, folder, exe, entry)
    with ThreadPoolExecutor(max_workers=2) as pool:
        step = pool.submit(verify, mixed_audit.verify, case, output, audit)
        reference = pool.submit(verify, mixed_oracle.verify, case, output, audit)
        entry["audit"] = step.result()
        entry["independent"] = reference.result()
    if case in ("small-a", "small-b"):
        entry["mutations"] = mixed_controls.controls(case, output, audit)
        entry["reference_faults"] = mixed_oracle.controls(case, output, audit)
    if case in ("one", "cubic"):
        entry["uniform"] = mixed_score.verify_uniform(
            case, output, audit, history_path=output.parent / "histories.json")
        require(entry["uniform"]["eligible"] == (case == "cubic"), "uniform eligibility changed")
    return output


def prior_cases(folder, result):
    print("Reproducing the four original uniform controls", flush=True)
    dest = folder / "uniform"
    dest.mkdir()
    old = json.loads(CUBIC.read_bytes())
    require(old["complete"] is True, "incomplete uniform reference")
    replay = result["uniform_replay"] = {}
    # The unchanged Q12-E harness expects just a path, including for
    # adverse launches. Bind all invocations to the solver cores.
    binary = build(folder, "cost", result)
    launch = folder / "uniform-launch"
    with launch.open("x") as stream:
        stream.write(f'#!/bin/sh\nexec taskset -c 12,13 {shlex.quote(str(binary))} "$@"\n')
    launch.chmod(0o700)
    prior.qualify(dest, launch, replay)
    require(old["decision"] == replay["decision"], "original eligibility pattern changed")
    for case in prior.COLUMNS:
        for key in ("work", "trace_sha256", "faces_sha256"):
            require(replay["records"][case][key] == old["records"][case][key],
                    f"{case} prior {key} mismatch")
    result["uniform_reference_sha256"] = checksum(CUBIC)
    write(dest / "control.json", replay)


def qualify(args, result):
    folder = args.archive
    exe = build(folder, "mixed", result)
    result["invalid_inputs"] = refuse_invalid(exe, folder)
    for case in SMALL:
        verify_case(case, folder, exe, result)
        write(folder / "verification.json", result)
    if args.small_only:
        result["status"] = "small_controls_only"
        return
    prior_cases(folder, result)
    checks = result["signal_controls"] = mixed_score.controls()
    require(bool(checks) and all(v is True for v in checks.values()), "failed signal controls")
    for case in ("one", "cubic", "mixed"):
        require(time.time() < args.deadline, "trial expired")
        output = verify_case(case, folder, exe, result)
        write(folder / "verification.json", result)
    check_checkout(args.pin)
    require(time.time() < args.deadline, "trial expired")
    history = folder / "histories.json"
    score = result["score"] = mixed_score.score(output, history)
    require(type(score["eligible"]) is bool, "missing joint decision")
    result["history_sha256"] = checksum(history)
    check_checkout(args.pin)
    require(time.time() < args.deadline, "trial expired")
    result["status"] = "review_before_timing" if score["eligible"] else "signal_miss_skip_timing"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True)
    parser.add_argument("--archive", required=True, type=lambda s: Path(s).resolve())
    parser.add_argument("--small-only", action="store_true")
    parser.add_argument("--deadline", required=True, type=int, help="frozen UTC cutoff in Unix seconds")
    args = parser.parse_args()
    check_checkout(args.pin)
    check_threads()
    require(args.deadline == DEADLINE and time.time() < DEADLINE, "invalid deadline")
    args.archive.mkdir()
    result = dict(pin=args.pin, protocol=run("git", "rev-parse", PROTOCOL), started=int(time.time()),
                  deadline=args.deadline, precision="binary64", compiler=run("rustc", "--version"),
                  kernel=platform.release(), affinity=sorted(os.sched_getaffinity(0)),
                  python=platform.python_version(), numpy=np.__version__, scipy=scipy.__version__,
                  cases={}, status="inconclusive")
    os.sched_setaffinity(0, {14, 15})
    result["verification_affinity"] = sorted(os.sched_getaffinity(0))
    result["solver_affinity"] = json.loads(run(*compute(
        sys.executable, "-IBc", "import os;print(sorted(os.sched_getaffinity(0)))")))
    require(result["solver_affinity"] == [12, 13], "solver affinity mismatch")
    try:
        qualify(args, result)
    except Exception as error:
        result.update(error=str(error), details=getattr(error, "report", None))
        raise
    finally:
        result["finished"] = int(time.time())
        write(args.archive / "verification.json", result)
    print(result["status"])


if __name__ == "__main__":
    main()

"""Measure the uniform columns on a clean revision and audit each complete native history."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import resource
import statistics
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
REFERENCE = ROOT / "validation/reports/research/reduced-results.json"
EXPECTED = "17e592509719586e7c9ae3915705678874afe505501ff300cd6d4c33e738ea05"
PACKETS = ("lower", "higher", "crossing", "original")
GEOMETRIES = ("O", "W")
KINDS = ("cubic", "quintic", "reduced")
CPU = 1
sys.path.insert(0, str(HERE))


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def store(path, item):
    tmp = path.with_suffix(".partial")
    tmp.write_text(json.dumps(item, allow_nan=False, sort_keys=True, indent=2) + "\n")
    tmp.replace(path)


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def revision(pin):
    if (command("git", "rev-parse", "HEAD") != pin or digest(REFERENCE) != EXPECTED
            or command("git", "status", "--porcelain", "--untracked-files=all")):
        raise ValueError("Use the full pinned revision in a clean checkout with the Q12-R report")


def preflight(root, exe):
    prior = root / "replay.json"
    with prior.open("xb") as out:
        subprocess.run([sys.executable, "-I", "-B", HERE / "measure_reduced.py",
                        "--archive", root / "oracle"], stdout=out, check=True)
    if digest(prior) != EXPECTED:
        raise ValueError("The reviewed Q12-R measurements and adverse controls must reproduce")
    path = root / "refused.bin"
    refusals = []
    for value in (None, "unknown", "false", "0j", "NaN", "inf", "-0.5", "0.5", "1e-999"):
        args = [] if value is None else [value]
        run = subprocess.run([exe, "higher", "W", "reduced", *args, path], capture_output=True, text=True)
        if run.returncode != 1 or run.stdout or path.exists() or not run.stderr.strip():
            raise ValueError(f"Missing refusal for {value!r}")
        refusals.append({"shear": value, "exit": run.returncode, "reason": run.stderr.strip()})
    return refusals


def identify(root, pin, exe):
    topology = Path(f"/sys/devices/system/cpu/cpu{CPU}")
    model = next(row.split(":", 1)[1].strip() for row in Path("/proc/cpuinfo").read_text().splitlines()
                 if row.startswith("model name"))
    compiler = command("rustc", "-V")
    if not compiler.startswith("rustc 1.93.1 "):
        raise ValueError(compiler)
    build = ["rustc", "--edition", "2024", "-O", "-C", "codegen-units=1", "-Dwarnings",
             "scripts/research/cost/main.rs", "-o"]
    subprocess.run([*build, exe], cwd=ROOT, check=True)
    inputs = [HERE / "check_cost.py", HERE / "measure_cost.py", ROOT / "docs/science/cost-protocol.md",
              *sorted((HERE / "cost").rglob("*.rs"))]
    return {
        "pin": pin, "sources": {str(p.relative_to(ROOT)): digest(p) for p in inputs},
        "binary_sha256": digest(exe), "reference_sha256": EXPECTED,
        "build": [*build, "ARCHIVE/solver"], "compiler": compiler, "python": platform.python_version(),
        "processor": model, "kernel": platform.release(), "cpu": sorted(os.sched_getaffinity(0)),
        "siblings": (topology / "topology/thread_siblings_list").read_text().strip(),
        "governor": (topology / "cpufreq/scaling_governor").read_text().strip(),
        "filesystem": command("stat", "-fc", "%T", root),
        "clock": "perf_counter_ns through GNU time exit, including setup and closed page-cache writes",
        "invocation": "/usr/bin/time -f %M -o RSS ARCHIVE/solver PACKET GEOMETRY KIND 0 TRACE",
        "started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    }


def check_counts(work, key, size):
    kind = key[2]
    old = json.loads(REFERENCE.read_bytes())
    match, = [r for r in old["runs"] if (r["packet"], r["geometry"], r["kind"]) == key]
    saves, cells = match["native_shape"]
    steps = 4 * (saves - 1)
    expected = dict(cells=cells, steps=steps, saves=saves, coefficients=3 if kind == "quintic" else 2,
                    midpoint_solves=steps, endpoint_solves=saves, factorizations=2, launch_solves=0,
                    retries=0, iterations=0, estimates=0, transfers=0, bytes=(1 + 3 * cells) * saves * 8)
    if work != expected or any(type(v) is not int for v in work.values()) or size != expected["bytes"]:
        raise ValueError(f"Wrong work or output size for {key} {work} {size}")


def child_cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def invoke(root, key, index, warm=None):
    base = root / ("-".join(key) + f"-{index}")
    fields = base.with_suffix(".bin")
    rss = base.with_suffix(".rss")
    cmd = ["/usr/bin/time", "-f", "%M", "-o", rss, root / "solver", *key, "0", fields]
    if os.sched_getaffinity(0) != {CPU}:
        raise RuntimeError("CPU affinity changed")
    load = os.getloadavg()
    cpu = child_cpu()
    start = time.perf_counter_ns()
    run = subprocess.run(cmd, capture_output=True, text=True)
    elapsed = time.perf_counter_ns() - start
    cpu_used = child_cpu() - cpu
    item = {"elapsed_ns": elapsed, "cpu_s": cpu_used, "load": load, "exit": run.returncode}
    receipt = base.with_suffix(".json")
    store(receipt, {**item, "stdout": run.stdout, "stderr": run.stderr})
    if run.returncode or run.stderr:
        raise RuntimeError(f"Failed {base.name}, see receipt")
    item.update(peak_rss_kib=int(rss.read_text()), work=json.loads(run.stdout), sha256=digest(fields))
    store(receipt, item)
    check_counts(item["work"], key, fields.stat().st_size)
    if min(item["peak_rss_kib"], cpu_used, elapsed) <= 0:
        raise ValueError(f"Missing process evidence for {base.name}")
    if warm is not None:
        if item["sha256"] != warm["sha256"] or item["work"] != warm["work"]:
            raise ValueError(f"Changed native fields or work in {base.name}")
        fields.unlink()
    return item


def measure(root, packet, geometry):
    warm = {k: invoke(root, (packet, geometry, k), "warm") for k in KINDS}
    rounds = []
    for index in range(5):
        shift = index % len(KINDS)
        order = KINDS[shift:] + KINDS[:shift]
        row = {k: invoke(root, (packet, geometry, k), index, warm[k]) for k in order}
        rounds.append({"order": order, "runs": row})
        print(packet, geometry, index, "complete", flush=True)
    return {"warm": warm, "rounds": rounds}


def compare(rounds, control):
    if len(rounds) != 5:
        raise ValueError("Incomplete rounds")
    runs = [r["runs"] for r in rounds]
    ratios = [r["reduced"]["elapsed_ns"] / r[control]["elapsed_ns"] for r in runs]
    median = statistics.median(ratios)
    faster = sum(x < 1 for x in ratios)
    return {"ratios": ratios, "median": median, "faster": faster, "met": median <= 0.90 and faster >= 4}


def decide(pair):
    qualifies = {k: all(pair[g]["checks"][k]["passed"] for g in GEOMETRIES) for k in KINDS}
    required = [k for k in KINDS[:-1] if qualifies[k]]
    if not required or not qualifies["reduced"]:
        raise ValueError("Lost a required Q12-R control")
    comparisons = {g: {k: compare(pair[g]["rounds"], k) for k in KINDS[:-1]} for g in GEOMETRIES}
    met = all(comparisons[g][k]["met"] for g in GEOMETRIES for k in required)
    return {"qualifies": qualifies, "required": required, "paired": comparisons, "useful_saving": met}


def check_decision():
    def scenario(times, cubic):
        checks = {k: {"passed": k != "cubic" or cubic} for k in KINDS}
        rounds = [{"runs": {k: {"elapsed_ns": n} for k, n in zip(KINDS, (89, 100, t))}} for t in times]
        return {"checks": checks, "rounds": rounds}

    ok = scenario([90, 90, 90, 99, 100], False)
    for times, cubic, expected in (([90] * 5, False, True), ([90] * 5, True, False),
                                   ([90, 90, 90, 100, 100], False, False), ([91] * 5, False, False)):
        w = scenario(times, cubic)
        o = scenario([90, 90, 90, 99, 100], True) if cubic else ok
        if decide({"O": o, "W": w})["useful_saving"] != expected:
            raise ValueError("Paired decision control failed")


def audit(root, record):
    from check_cost import verify_trace

    for packet, pair in record["measurements"].items():
        for geometry, runs in pair.items():
            runs["checks"] = {}
            for kind, warm in runs["warm"].items():
                name = f"{packet}-{geometry}-{kind}"
                fields = root / f"{name}-warm.bin"
                if digest(fields) != warm["sha256"]:
                    raise ValueError(f"Changed archive {name}")
                check = verify_trace(fields, packet, geometry, kind)
                if check["trace_sha256"] != warm["sha256"]:
                    raise ValueError(f"Trace changed during verification {name}")
                store(root / f"{name}-audit.json", check)
                runs["checks"][kind] = check
                print(name, "verified", flush=True)
        record["decisions"][packet] = decide(pair)
    record["general_saving"] = all(record["decisions"][p]["useful_saving"] for p in PACKETS[:-1])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True)
    parser.add_argument("--archive", required=True, type=Path)
    args = parser.parse_args()
    revision(args.pin)
    check_decision()
    os.environ.update(OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="1", MKL_NUM_THREADS="1")
    root = args.archive.resolve()
    root.mkdir(mode=0o700)
    exe = root / "solver"
    os.sched_setaffinity(0, {CPU})
    record = identify(root, args.pin, exe)
    record.update(complete=False, measurements={}, decisions={})
    out = root / "results.json"
    try:
        record["refusals"] = preflight(root, exe)
        revision(args.pin)
        store(out, record)
        for packet in PACKETS:
            pair = record["measurements"][packet] = {}
            for geometry in GEOMETRIES:
                pair[geometry] = measure(root, packet, geometry)
                store(out, record)
        audit(root, record)
        revision(args.pin)
        if digest(exe) != record["binary_sha256"]:
            raise ValueError("Changed solver")
        record["complete"] = True
        print("General saving:", record["general_saving"])
    finally:
        store(out, record)


if __name__ == "__main__":
    main()

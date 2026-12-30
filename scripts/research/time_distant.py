"""Freeze and measure the qualified uniform far-request trajectories.

Run with Python -I -B and set OPENBLAS_NUM_THREADS, OMP_NUM_THREADS and
MKL_NUM_THREADS to 1. Pass the same pin, qualification folder and digest, and
timing archive to both phases. If the lot started before qualification, pass
the earlier --deadline to both phases. Supply the independently reviewed
freeze digest to --run after written approval. Keep other builds and campaigns
stopped. The run writes results.json beneath the archive's runs directory.
Abstain if time outside child CPU execution exceeds half of any invocation's
wall time. Load, CPU accounting and context switches stay in the receipts.
"""

import argparse
from datetime import datetime, timedelta, timezone
from fractions import Fraction
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
import resource
import signal
import statistics
import subprocess
import sys
import time

if __package__:
    from . import measure_distant as measurement
else:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import measure_distant as measurement

check = measurement.check
require = check.require
ROOT = measurement.ROOT
CPU = measurement.CPU
SPACES = check.s.SPACES
QUALIFICATION = check.ANALYTICAL.with_name("distant-qualification.json")
GNU_TIME = Path("/usr/bin/time")
GNU_FORMAT = "%M %c %w"
ENV = dict(LC_ALL="C", OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="1", MKL_NUM_THREADS="1")
CLOCK = "perf_counter_ns from GNU time launch through exit after closed page-cache writes"
INTERFERENCE = "Abstain if time outside child CPU execution exceeds half of any invocation's wall time."
ROUNDS = [list(SPACES[i % len(SPACES):] + SPACES[:i % len(SPACES)]) for i in range(5)]


def read_json(path, expected=None):
    raw = path.read_bytes()
    if expected is not None:
        require(sha256(raw).hexdigest() == expected, f"changed digest for {path}")
    return json.loads(raw)


def digest_arg(value):
    if not re.fullmatch(r"[a-f0-9]{64}", value):
        raise argparse.ArgumentTypeError("expected a full SHA-256 digest in lowercase hexadecimal")
    return value


def utc(value):
    return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)


def utc_now():
    return datetime.now(timezone.utc)


def seconds_left(deadline):
    remaining = (deadline - utc_now()).total_seconds()
    require(remaining > 0, "two-day trial deadline expired")
    return remaining


def match_file(path, expected):
    require(path.is_file() and not path.is_symlink(), f"missing regular file {path}")
    require(check.digest(path) == expected, f"changed digest for {path}")
    return expected


def eligible(passes):
    return {space: {"near": row["near"], "far": row["far"], "joint": all(row.values())}
            for space, row in passes.items()}


def qualify(pin, folder, expected):
    """Check the persisted qualification and every proof file without executing the solver."""
    match_file(QUALIFICATION, expected)
    qualified = read_json(folder / "qualification.json", expected)
    origin = qualified["pin"]
    require(re.fullmatch(r"[a-f0-9]{40}", origin), "missing full qualification revision")
    subprocess.run(["git", "merge-base", "--is-ancestor", origin, pin], cwd=ROOT, check=True)
    require(qualified["protocol"] == measurement.PROTOCOL and qualified["complete"] is True
            and "failure" not in qualified, "incomplete qualification")
    require(qualified["build"] == [*measurement.BUILD, "ARCHIVE/solver"]
            and qualified["cpu"] == [CPU] and qualified["precision"] == "binary64",
            "wrong qualified build or experiment")
    controls = qualified["controls"]
    require(controls and all(result is True for result in controls.values()), "missing or failed controls")
    require(qualified["maximum_allowed_scaled_error"] == check.LIMIT, "wrong qualification limit")
    records = qualified["records"]
    require(set(records) == set(SPACES), "qualification must have exactly four records")
    decision = check.s.decide({k: records[k]["scores"] for k in SPACES},
                              replay_errors={k: records[k]["replay_errors"] for k in SPACES})
    require(decision == qualified["decision"] and decision["status"] == "cost_test_warranted",
            "qualification does not warrant timing")
    exe = folder / "solver"
    require(os.access(exe, os.X_OK), "qualified solver is not executable")
    files = {"solver": match_file(exe, qualified["binary_sha256"])}
    require(qualified["analytical_sha256"] == check.PIN, "wrong analytical baseline")
    files["analytical.json"] = match_file(folder / "analytical.json", check.PIN)
    for space in SPACES:
        row = records[space]
        for field, names in (("cell_errors", set(check.obs.FIELDS)), ("spectral_residuals", {
            f"{end}_{field}" for end in ("mean", "nyquist") for field in check.obs.FIELDS
        })):
            require(set(row[field]) == names, f"{space}: incomplete {field}")
            require(all(check.s.real_number(error) and 0 <= error <= check.LIMIT
                        for error in row[field].values()), f"{space}: invalid {field}")
        require(check.s.real_number(row["face_error"]) and 0 <= row["face_error"] <= check.LIMIT,
                f"{space}: invalid face error")
        trace, faces = folder / f"{space}.bin", folder / f"{space}.faces"
        check.work(row["work"], space, trace)
        require(faces.stat().st_size == (check.CELLS + 1) * check.COLUMNS[space] * 8,
                f"{space}: wrong face diagnostic length")
        files[trace.name] = match_file(trace, row["trace_sha256"])
        files[faces.name] = match_file(faces, row["faces_sha256"])
    return qualified, files, eligible(decision["probe_passes"])


def sources(qualified):
    paths = dict(qualified["sources"])
    for filename, expected in paths.items():
        match_file(ROOT / filename, expected)
    for path in (Path(__file__).resolve(), ROOT / "docs/science/cost-protocol.md",
                 ROOT / "docs/plans/adaptive-physics.md"):
        paths[str(path.relative_to(ROOT))] = check.digest(path)
    return paths


def affinity():
    require(os.sched_getaffinity(0) == {CPU}, f"expected affinity on logical CPU {CPU}")


def host(archive, qualified):
    affinity()
    topology = Path(f"/sys/devices/system/cpu/cpu{CPU}")
    cpuinfo = Path("/proc/cpuinfo").read_text().split("\n\n")
    cpu_row = next(row for row in cpuinfo if re.search(rf"^processor\s*:\s*{CPU}$", row, re.M))
    cpu = dict((name.strip(), value.strip()) for name, value in
               (line.split(":", 1) for line in cpu_row.splitlines() if ":" in line))
    require("Core(TM) Ultra 7 155H" in cpu["model name"], "expected the reference Core Ultra 7 155H")
    mount = measurement.command("findmnt", "-nJ", "-o", "SOURCE,FSTYPE,TARGET", "-T", archive)
    filesystems = json.loads(mount)["filesystems"]
    require(len(filesystems) == 1, "cannot identify the timing filesystem")
    filesystem, = filesystems
    require(not filesystem["source"].startswith("//") and ":" not in filesystem["source"]
            and not filesystem["fstype"].startswith(("nfs", "cifs", "smb", "fuse.", "9p", "ceph")),
            "use a local filesystem for timing")
    version = measurement.command(GNU_TIME, "--version").splitlines()[0]
    require(version.startswith("time (GNU Time)"), "GNU time is required")
    compiler = measurement.command("rustc", "-V")
    actual = {"compiler": compiler, "python": platform.python_version(),
              "numpy": check.np.__version__, "kernel": platform.release()}
    require(compiler.startswith("rustc 1.93.1 ") and all(v == qualified[k] for k, v in actual.items()),
            "compiler, Python, NumPy or kernel differs from qualification")
    return {
        **actual, "hostname": platform.node(), "machine": platform.machine(), "cpu": [CPU],
        "model": cpu["model name"], "microcode": cpu.get("microcode"),
        "boot_id": Path("/proc/sys/kernel/random/boot_id").read_text().strip(),
        "siblings": (topology / "topology/thread_siblings_list").read_text().strip(),
        "governor": (topology / "cpufreq/scaling_governor").read_text().strip(),
        "scaling_driver": (topology / "cpufreq/scaling_driver").read_text().strip(),
        "filesystem": filesystem, "filesystem_device": archive.stat().st_dev,
        "gnu_time": version, "gnu_time_sha256": check.digest(GNU_TIME),
        "compiler_verbose": measurement.command("rustc", "-Vv"),
    }


def snapshot(args, archive, qualification):
    measurement.environment()
    measurement.revision(args.pin)
    require(qualification.stat().st_dev == archive.stat().st_dev,
            "use the same local filesystem as the qualification")
    qualified, files, eligibility = qualify(args.pin, qualification, args.qualification_sha256)
    deadline = utc(qualified["started_utc"]) + timedelta(days=2)
    if args.deadline:
        earlier = utc(args.deadline)
        require(earlier <= deadline, "cannot extend the two-day trial deadline")
        deadline = earlier
    state = {
        "pin": args.pin, "protocol": measurement.PROTOCOL, "archive": str(archive),
        "qualification": str(qualification), "qualification_sha256": args.qualification_sha256,
        "qualification_pin": qualified["pin"], "verification_sha256": files,
        "sources": sources(qualified), "build": qualified["build"],
        "host": host(archive, qualified), "environment": ENV,
        "solver": [str(qualification / "solver"), "spacing", "O", "SPACE", "0", "TRACE"],
        "clock": CLOCK, "gnu_time_prefix": [str(GNU_TIME), "-q", "-f", GNU_FORMAT, "-o", "METRICS"],
        "deadline_utc": deadline.strftime("%Y-%m-%dT%H:%M:%SZ"), "interference_rule": INTERFERENCE,
        "warmup_order": list(SPACES), "scored_orders": ROUNDS, "eligibility": eligibility,
    }
    seconds_left(deadline)
    return state, qualified


def cpu_time_ns():
    use = resource.getrusage(resource.RUSAGE_CHILDREN)
    return round((use.ru_utime + use.ru_stime) * 1_000_000_000)


def load():
    cpu = next(row.split()[1:] for row in Path("/proc/stat").read_text().splitlines()
               if row.startswith(f"cpu{CPU} "))
    return dict(load_average=os.getloadavg(), cpu_ticks=dict(zip(
        ("user", "nice", "system", "idle", "iowait", "irq", "softirq", "steal", "guest", "guest_nice"),
        map(int, cpu), strict=True)))


def execute(cmd, stdout, stderr, item, deadline):
    def expired(_signal, _frame):
        raise TimeoutError("two-day trial deadline expired")

    with stdout.open("xb") as out, stderr.open("xb") as err:
        timeout = seconds_left(deadline)
        previous = signal.signal(signal.SIGALRM, expired)
        cpu = cpu_time_ns()
        start = time.perf_counter_ns()
        try:
            process = subprocess.Popen(cmd, cwd=ROOT, env=ENV, stdout=out, stderr=err, start_new_session=True)
            try:
                signal.setitimer(signal.ITIMER_REAL, timeout)
                item["exit"] = process.wait()
            except (TimeoutError, KeyboardInterrupt):
                if process.poll() is None:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                item["exit"] = process.wait()
                raise
        finally:
            item["elapsed_ns"] = time.perf_counter_ns() - start
            item["child_cpu_ns"] = cpu_time_ns() - cpu
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, previous)


def invoke(folder, space, exe, qualified, deadline, *, warmup):
    folder.mkdir(mode=0o700)
    trace, metrics = folder / "fields.bin", folder / "gnu-time.txt"
    stdout, stderr, receipt = folder / "stdout.json", folder / "stderr.log", folder / "receipt.json"
    cmd = [str(GNU_TIME), "-q", "-f", GNU_FORMAT, "-o", str(metrics),
           str(exe), "spacing", "O", space, "0", str(trace)]
    item = dict(space=space, warmup=warmup, command=cmd, verified=False,
                started_utc=utc_now().isoformat(), trace=str(trace))
    measurement.save(receipt, item)
    try:
        affinity()
        item["load_before"] = load()
        try:
            execute(cmd, stdout, stderr, item, deadline)
        finally:
            item["load_after"] = load()
            if trace.is_file():
                item["payload_bytes"] = trace.stat().st_size
                item["trace_sha256"] = check.digest(trace)
        if metrics.is_file():
            rss, involuntary, voluntary = map(int, metrics.read_text().split())
            item.update(peak_rss_kib=rss, involuntary_context_switches=involuntary,
                        voluntary_context_switches=voluntary)
        require(item["exit"] == 0 and stderr.stat().st_size == 0, f"{folder.name}: invocation failed")
        require(item.get("peak_rss_kib", 0) > 0 and min(item["elapsed_ns"], item["child_cpu_ns"]) > 0
                and min(involuntary, voluntary) >= 0, f"{folder.name}: missing process evidence")
        item["outside_child_cpu_ns"] = max(0, item["elapsed_ns"] - item["child_cpu_ns"])
        item["dominant_interference"] = 2 * item["outside_child_cpu_ns"] > item["elapsed_ns"]
        item["work"] = read_json(stdout)
        check.work(item["work"], space, trace)
        require(item["work"] == qualified["work"], f"{space}: changed work")
        require(item.get("trace_sha256") == qualified["trace_sha256"], f"{space}: changed trace digest")
        seconds_left(deadline)
        item["verified"] = True
        measurement.save(receipt, item)
        if not warmup:
            trace.unlink()
        item["trace_retained"] = warmup
    except (Exception, KeyboardInterrupt) as error:
        item["failure"] = f"{type(error).__name__}: {error}"
        raise
    finally:
        measurement.save(receipt, item)
    return item


def compare(rounds, eligibility, interference):
    decision = dict(status="abstain", far_comparators=[], comparisons={})
    required = [name for name in SPACES[1:] if eligibility[name]["far"]]
    decision["far_comparators"] = required
    if not eligibility["one"]["far"] or not required or len(rounds) != len(ROUNDS):
        return {**decision, "reason": "missing eligible paired comparison"}
    for index, row in enumerate(rounds):
        if row["order"] != ROUNDS[index] or any(
            row["runs"].get(k, {}).get("verified") is not True
            or type(row["runs"][k].get("elapsed_ns")) is not int or row["runs"][k]["elapsed_ns"] <= 0
            for k in SPACES
        ):
            return {**decision, "reason": "missing or invalid paired invocation"}
    for name in required:
        ratios = [Fraction(row["runs"]["one"]["elapsed_ns"], row["runs"][name]["elapsed_ns"])
                  for row in rounds]
        median = statistics.median(ratios)
        wins = sum(ratio < 1 for ratio in ratios)
        decision["comparisons"][name] = {
            "ratios": list(map(float, ratios)), "median": float(median), "strict_wins": wins,
            "met": median <= Fraction(9, 10) and wins >= 4,
        }
    if interference:
        return {**decision, "reason": "dominant interference", "invocations": interference}
    passed = all(row["met"] for row in decision["comparisons"].values())
    return {**decision, "status": "far_saving" if passed else "threshold_missed"}


def decision_controls():
    def scenario(one_times, *, cubic_time=100):
        return [{"order": order, "runs": {
            name: dict(elapsed_ns=elapsed, verified=True)
            for name, elapsed in zip(SPACES, (one, 100, cubic_time, 120), strict=True)
        }} for order, one in zip(ROUNDS, one_times, strict=True)]

    eligibility = eligible({
        name: {"far": True, "near": name != "one"} for name in SPACES
    })
    boundary = scenario([90, 90, 90, 99, 100])
    weak = scenario([90] * 5, cubic_time=99)
    examples = [
        (boundary, eligibility, [], "far_saving"),
        (scenario([90, 90, 90, 100, 100]), eligibility, [], "threshold_missed"),
        (scenario([91] * 5), eligibility, [], "threshold_missed"),
        (weak, eligibility, [], "threshold_missed"),
        (weak, {**eligibility, "cubic": dict(far=False, near=True, joint=False)}, [], "far_saving"),
        (boundary[:-1], eligibility, [], "abstain"),
        (boundary, eligibility, ["round-2-one"], "abstain"),
    ]
    broken = scenario([80] * 5)
    del broken[2]["runs"]["cubic"]
    examples.append((broken, eligibility, [], "abstain"))
    for rounds, tested_eligibility, interference, status in examples:
        actual = compare(rounds, tested_eligibility, interference)["status"]
        require(actual == status, f"paired decision control expected {status}, got {actual}")


def measure(args, archive, qualification):
    manifest = archive / "freeze.json"
    frozen = read_json(manifest, args.freeze_sha256)
    runs = archive / "runs"
    runs.mkdir(mode=0o700)
    result = dict(complete=False, freeze_sha256=args.freeze_sha256, warmup={}, rounds=[],
                  decision=dict(status="abstain", reason="incomplete campaign"))
    report = runs / "results.json"
    measurement.save(report, result)
    try:
        decision_controls()
        state, qualified = snapshot(args, archive, qualification)
        require(state == frozen, "current inputs or environment differ from the reviewed freeze")
        result["eligibility"] = state["eligibility"]
        result["started_utc"] = utc_now().isoformat()
        deadline = utc(state["deadline_utc"])
        exe = qualification / "solver"
        flagged = []
        for number, order in enumerate([SPACES, *ROUNDS]):
            warmup = number == 0
            row = result["warmup"]
            if not warmup:
                row = {}
                result["rounds"].append(dict(order=order, runs=row))
            for space in order:
                prefix = "warmup" if warmup else f"round-{number}"
                name = f"{prefix}-{space}"
                result["attempt"] = name
                measurement.save(report, result)
                row[space] = invoke(runs / name, space, exe, qualified["records"][space],
                                    deadline, warmup=warmup)
                if row[space]["dominant_interference"]:
                    flagged.append(name)
                measurement.save(report, result)
        result["decision"] = compare(result["rounds"], state["eligibility"], flagged)
        measurement.revision(args.pin)
        affinity()
        require(sources(qualified) == state["sources"], "changed sources")
        match_file(exe, state["verification_sha256"]["solver"])
        match_file(qualification / "qualification.json", args.qualification_sha256)
        require(host(archive, qualified) == state["host"], "changed host conditions")
        for space, row in result["warmup"].items():
            match_file(Path(row["trace"]), qualified["records"][space]["trace_sha256"])
        seconds_left(deadline)
        result["complete"] = True
    except (Exception, KeyboardInterrupt) as error:
        failure = f"{type(error).__name__}: {error}"
        result["decision"].update(status="abstain", reason=failure)
        raise
    finally:
        result["finished_utc"] = utc_now().isoformat()
        measurement.save(report, result)
    print(json.dumps(result["decision"], sort_keys=True))
    return {"far_saving": 0, "threshold_missed": 1, "abstain": 2}[result["decision"]["status"]]


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--prepare", action="store_true", help="verify qualification and write freeze.json")
    modes.add_argument("--run", action="store_true", help="take the single batch from the reviewed freeze")
    modes.add_argument("--self-check", action="store_true",
                       help="check the decision rule with synthetic timings")
    parser.add_argument("--pin", help="full clean timing revision")
    parser.add_argument("--qualification", type=Path, help="existing untimed verification archive")
    parser.add_argument("--qualification-sha256", type=digest_arg, help="reviewed qualification.json digest")
    parser.add_argument("--archive", type=Path,
                        help="new directory on the qualification filesystem")
    parser.add_argument("--deadline", help="earlier UTC cutoff, formatted YYYY-MM-DDTHH:MM:SSZ")
    parser.add_argument("--freeze-sha256", type=digest_arg, help="independently recorded freeze.json digest")
    args = parser.parse_args()
    if args.self_check:
        decision_controls()
        print("Synthetic paired decision controls passed")
        return 0
    if not all((args.pin, args.qualification, args.qualification_sha256, args.archive)):
        parser.error("--pin, --archive, --qualification and --qualification-sha256 are required")
    if args.run != bool(args.freeze_sha256):
        parser.error("--freeze-sha256 is required with --run and disallowed with --prepare")
    archive, qualification = args.archive.resolve(), args.qualification.resolve()
    try:
        if args.run:
            return measure(args, archive, qualification)
        archive.mkdir(mode=0o700)
        state, _ = snapshot(args, archive, qualification)
        decision_controls()
        manifest = archive / "freeze.json"
        measurement.save(manifest, state)
        print(check.digest(manifest))
    except (OSError, ValueError, KeyError, TypeError, RuntimeError,
            subprocess.SubprocessError, KeyboardInterrupt) as error:
        print(f"Abstain: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())

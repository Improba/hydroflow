"""Measure the fixed Q12-N pair using its original verification binaries.

Run with Python -IB pinned to CPU 12. Stop all other science work,
compilation and campaigns for the whole timing session.

Use --prepare with --pin, --verification, --verification-sha256,
--eligibility-review and a fresh --archive on the verification filesystem.
After independent approval of freeze.json, use --run with the same
arguments plus --timing-review. Neither phase builds executables.

The eligibility review starts with four lines (replace placeholders):
    Q12-N numerical and signal eligibility approved
    verification-pin <full verification revision>
    verification-sha256 <verification.json SHA-256>
    reviewer <reviewer identity and model>
The separate timing review starts with:
    Q12-N timing freeze approved
    timing-pin <full harness revision>
    freeze-sha256 <freeze.json SHA-256>
    reviewer <reviewer identity and model>
Optional written notes may follow. Keep both reviews outside Git.
"""

import argparse
from contextlib import suppress
from fractions import Fraction
import fcntl
import hashlib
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
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
VERIFICATION_PIN = "e4bf78c6bb42475a7c4dd6183c2aa8b1d4eddd73"
PROTOCOL = "ea5c7a301959e9e314e20557536cd36a02d8eea6"
DEADLINE = 1798826760
CPU = 12
SIZE = 352532488
SPACES = ("mixed", "cubic")
ROUNDS = [SPACES[i % 2:] + SPACES[:i % 2] for i in range(5)]
ENV = dict(LC_ALL="C", OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1", MKL_NUM_THREADS="1")
GNU_TIME = Path("/usr/bin/time")
GNU_FORMAT = "%M %c %w"
BUILD = ["rustc", "--edition", "2024", "-O", "-C", "codegen-units=1", "-Dwarnings"]
GATES = {"amplitude", "depth", "elevation_history", "lag", "left", "pressure_history", "pressure_rms"}
CASES = {"small-a", "small-b", "small-one", "small-cubic", "constant", "one", "cubic", "mixed"}
CUBIC_WORK = dict(cells=8192, steps=7168, saves=1793, coefficients=2, midpoint_solves=7168,
                  endpoint_solves=1793, factorizations=2, launch_solves=0, retries=0,
                  iterations=0, estimates=0, transfers=0, bytes=SIZE)
MIXED_WORK = dict(cells=8192, steps=7168, saves=1793, coefficients=14849, one_faces=1535,
                  cubic_faces=6657, factorizations=3, launch_factorizations=1, launch_solves=1,
                  midpoint_solves=7168, endpoint_solves=1793, setup_rhs_solves=5, retries=0,
                  iterations=0, estimates=0, transfers=0, bytes=SIZE, audit_bytes=0)
PROTOCOL_FILES = ("docs/science/mixed-response.md", "docs/science/distant-cost.md",
                  "docs/science/cost-protocol.md", "validation/reports/research/distant-qualification.json")


def require(ok, message):
    if not ok:
        raise ValueError(message)

def remaining():
    left = DEADLINE - time.time()
    if left <= 0:
        raise TimeoutError("two-day trial deadline expired")
    return left


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, timeout=min(20, remaining())).strip()


def checkout(pin):
    require(re.fullmatch(r"[a-f0-9]{40}", pin) and command("git", "rev-parse", "HEAD") == pin,
            "use the full pinned timing revision")
    require(not command("git", "status", "--porcelain", "--untracked-files=all"), "dirty timing checkout")
    command("git", "merge-base", "--is-ancestor", VERIFICATION_PIN, pin)
    require(not command("git", "diff", "--name-only", VERIFICATION_PIN, pin, "--",
                        "scripts/research", *PROTOCOL_FILES, ":(exclude)scripts/research/time_mixed.py"),
            "verified sources or protocols changed")

def regular(path):
    require(path.is_file() and not path.is_symlink(), f"expected regular file {path}")
    return path

def digest(path):
    with regular(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def match(path, sha, *, size=None):
    if size is not None:
        require(regular(path).stat().st_size == size, f"wrong byte count for {path}")
    require(digest(path) == sha, f"changed digest for {path}")
    remaining()
    return sha

def read_checked(path, sha):
    raw = regular(path).read_bytes()
    require(hashlib.sha256(raw).hexdigest() == sha, f"changed digest for {path}")
    return json.loads(raw)

def write(path, data):
    temporary = path.with_suffix(".partial")
    with temporary.open("x", encoding="utf-8") as file:
        json.dump(data, file, sort_keys=True, indent=2, allow_nan=False)
        file.write("\n")
    temporary.replace(path)

def review(path, header, pin_line, digest_line):
    raw = regular(path).read_bytes()
    lines = raw.decode("utf-8").splitlines()
    require(lines[:3] == [header, pin_line, digest_line] and len(lines) >= 4
            and lines[3].startswith("reviewer ") and bool(lines[3][9:].strip()),
            f"missing written approval bound to the exact evidence in {path}")
    return dict(path=str(path), sha256=hashlib.sha256(raw).hexdigest(), reviewer=lines[3][9:].strip())


def all_true(values):
    return bool(values) and all(value is True for value in values)


def probes_pass(probes):
    return set(probes) == {"near", "far"} and all(
        row["passed"] is True and set(row["gates"]) == GATES and all_true(row["gates"].values())
        for row in probes.values())

def ledger_bytes(work):
    return (json.dumps(work, separators=(",", ":"), allow_nan=False) + "\n").encode()

def same_work(actual, expected):
    return actual == expected and all(type(value) is int for value in actual.values())


def qualification(args):
    folder = args.verification
    approval = review(args.eligibility_review, "Q12-N numerical and signal eligibility approved",
                      f"verification-pin {VERIFICATION_PIN}",
                      f"verification-sha256 {args.verification_sha256}")
    proof = read_checked(folder / "verification.json", args.verification_sha256)
    require(proof["pin"] == VERIFICATION_PIN and proof["protocol"] == PROTOCOL
            and proof["deadline"] == DEADLINE and proof["started"] < proof["finished"] < DEADLINE
            and "error" not in proof and proof["status"] == "review_before_timing"
            and proof["precision"] == "binary64" and proof["solver_affinity"] == [12, 13]
            and proof["verification_affinity"] == [14, 15], "invalid numerical receipt")
    cases, score, uniform = proof["cases"], proof["score"], proof["uniform_replay"]
    candidate, control = cases["mixed"]["native"], uniform["records"]["cubic"]
    require(set(cases) == CASES and all(row["audit"]["passed"] is True for row in cases.values())
            and all_true(proof["signal_controls"].values()) and all_true(uniform["controls"].values()),
            "missing or failed verification controls")
    passed = uniform["decision"]["probe_passes"]
    require(passed == {name: {"near": name != "one", "far": True}
                       for name in ("one", "cubic", "quintic", "reduced")}
            and uniform["decision"]["status"] == "cost_test_warranted", "wrong uniform eligibility pattern")
    require(score["eligible"] is True and probes_pass(score["probes"]) and probes_pass(score["replay_probes"])
            and probes_pass(control["scores"]["probes"]), "joint signal eligibility required")
    require(candidate["sha256"] == cases["mixed"]["diagnostic"]["sha256"] == score["native_sha256"]
            and score["history_sha256"] == proof["history_sha256"], "mixed evidence is inconsistent")
    require(same_work(candidate["work"], MIXED_WORK) and same_work(control["work"], CUBIC_WORK),
            "wrong verified work ledger")
    match(folder / "histories.json", proof["history_sha256"])
    match(folder / "uniform/analytical.json", uniform["analytical_sha256"])
    match(ROOT / PROTOCOL_FILES[-1], proof["uniform_reference_sha256"])

    # The mixed replay kept stdout. The uniform replay kept parsed counts.
    # This serializes those counts in the original cost solver's output format.
    raw = regular(folder / "mixed/native.json").read_bytes()
    require(raw == ledger_bytes(MIXED_WORK), "changed verified mixed stdout")
    records = {}
    for space, build, row, trace, work, options, count in (
        ("mixed", "mixed", candidate, "mixed/native.bin", MIXED_WORK, ["mixed", "0", "0"], 14849),
        ("cubic", "cost", control, "uniform/cubic.bin", CUBIC_WORK, ["spacing", "O", "cubic", "0"], 16384),
    ):
        executable = folder / f"{build}-solver"
        expected = proof[build]
        require(expected["build"] == [*BUILD, f"scripts/research/{build}/main.rs", "-o", executable.name]
                and os.access(executable, os.X_OK), f"wrong verified {space} build")
        payload = folder / trace
        sha = row["sha256"] if space == "mixed" else row["trace_sha256"]
        command_prefix = [str(GNU_TIME), "-q", "-f", GNU_FORMAT, "-o", "METRICS", str(executable), *options]
        records[space] = dict(build=expected["build"],
                              executable_sha256=match(executable, expected["binary_sha256"]),
                              payload=str(payload), payload_sha256=match(payload, sha, size=SIZE), work=work,
                              stdout_sha256=hashlib.sha256(ledger_bytes(work)).hexdigest(),
                              native_face_coefficients=count, command=[*command_prefix, "PAYLOAD"])
    return proof, approval, records


def affinity():
    require(os.sched_getaffinity(0) == {CPU}, f"run the harness via taskset -c {CPU}")


def host(archive, compiler, kernel):
    affinity()
    topology = Path(f"/sys/devices/system/cpu/cpu{CPU}")
    row = next(info for info in Path("/proc/cpuinfo").read_text().split("\n\n")
               if re.search(rf"^processor\s*:\s*{CPU}$", info, re.M))
    info = dict((k.strip(), v.strip()) for k, v in
                (line.split(":", 1) for line in row.splitlines() if ":" in line))
    require("Core(TM) Ultra 7 155H" in info["model name"], "wrong reference CPU")
    filesystem, = json.loads(command("findmnt", "-nJ", "-o", "SOURCE,FSTYPE,TARGET",
                                     "-T", archive))["filesystems"]
    require(filesystem["source"].startswith("/dev/"), "use a local block-device filesystem")
    rustc = command("rustc", "-Vv")
    require(compiler.startswith("rustc 1.93.1 ") and rustc.splitlines()[0] == compiler
            and platform.release() == kernel, "compiler or kernel differs from verification")
    timer = command(GNU_TIME, "--version").splitlines()[0]
    require(timer.startswith("time (GNU Time)"), "GNU time is required")
    return dict(hostname=platform.node(), kernel=kernel, machine=platform.machine(),
                boot_id=Path("/proc/sys/kernel/random/boot_id").read_text().strip(),
                cpu=CPU, cpu_model=info["model name"], microcode=info["microcode"],
                siblings=(topology / "topology/thread_siblings_list").read_text().strip(),
                governor=(topology / "cpufreq/scaling_governor").read_text().strip(),
                filesystem=filesystem, filesystem_device=archive.stat().st_dev, compiler=rustc,
                python=platform.python_version(), timer=timer, timer_sha256=digest(GNU_TIME))


def snapshot(args):
    remaining()
    affinity()
    checkout(args.pin)
    require(args.archive.stat().st_dev == args.verification.stat().st_dev,
            "keep verification and timing on the same filesystem")
    proof, approval, records = qualification(args)
    return dict(pin=args.pin, protocol=PROTOCOL, verification_pin=VERIFICATION_PIN,
                qualification=str(args.verification), verification_sha256=args.verification_sha256,
                eligibility_review=approval, archive=str(args.archive), experiments=records,
                host=host(args.archive, proof["compiler"], proof["kernel"]), environment=ENV,
                deadline=DEADLINE, warmup=list(SPACES), rounds=list(map(list, ROUNDS)),
                factorization={"mixed": "variable-block cyclic direct with constrained mixed launch",
                               "cubic": "original uniform Q12-E reflected-block direct"},
                output="Little-endian binary64, 1793 rows: time, 8192 eta, 8192 q, 8192 endpoint p",
                output_bytes=SIZE, native_input="Fixed Q12-E joint spacing launch, zero current and shear",
                reference_sha256={"airy": proof["score"]["reference_sha256"],
                                  "uniform": proof["uniform_reference_sha256"]},
                clock="perf_counter_ns from GNU time launch through exit after "
                      "flushed and closed page-cache writes",
                interference="Abstain if time outside child CPU execution exceeds half of any invocation",
                source_sha256={name: digest(ROOT / name) for name in (*PROTOCOL_FILES,
                                                                      "scripts/research/time_mixed.py")})


def sampled_load():
    ticks = next(line.split()[1:] for line in Path("/proc/stat").read_text().splitlines()
                 if line.startswith(f"cpu{CPU} "))
    return dict(load_average=os.getloadavg(), cpu_ticks=dict(zip(
        ("user", "nice", "system", "idle", "iowait", "irq", "softirq", "steal", "guest", "guest_nice"),
        map(int, ticks), strict=True)))


def child_cpu_ns():
    use = resource.getrusage(resource.RUSAGE_CHILDREN)
    return round((use.ru_utime + use.ru_stime) * 1_000_000_000)


def execute(cmd, stdout, stderr, item):
    with stdout.open("xb") as out, stderr.open("xb") as err:
        def expired(_signal, _frame):
            raise TimeoutError("two-day trial deadline expired")
        timeout = remaining()
        previous = signal.signal(signal.SIGALRM, expired)
        cpu, start = child_cpu_ns(), time.perf_counter_ns()
        try:
            process = subprocess.Popen(cmd, cwd=ROOT, env=ENV, stdout=out, stderr=err, start_new_session=True)
            try:
                signal.setitimer(signal.ITIMER_REAL, timeout)
                item["exit"] = process.wait()
            except (TimeoutError, KeyboardInterrupt):
                with suppress(ProcessLookupError):
                    os.killpg(process.pid, signal.SIGKILL)
                item["exit"] = process.wait()
                raise
        finally:
            item["elapsed_ns"] = time.perf_counter_ns() - start
            item["child_cpu_ns"] = child_cpu_ns() - cpu
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, previous)


def verify_payload(trace, original, expected, size=SIZE):
    require(regular(trace).stat().st_size == size, "wrong timed payload length")
    digestor = hashlib.sha256()
    different = False
    with trace.open("rb") as left, regular(original).open("rb") as right:
        for chunk in iter(lambda: left.read(2**20), b""):
            different |= chunk != right.read(len(chunk))
            digestor.update(chunk)
        different |= bool(right.read(1))
    sha = digestor.hexdigest()
    return sha, different or sha != expected

def file_identity(path):
    info = regular(path).stat()
    return [info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns]


def invoke(folder, space, record, warmup):
    folder.mkdir(mode=0o700)
    trace, metrics = folder / "fields.bin", folder / "gnu-time.txt"
    stdout, stderr, receipt = folder / "stdout.json", folder / "stderr.log", folder / "receipt.json"
    frozen = record["command"]
    cmd = [*frozen[:5], str(metrics), *frozen[6:-1], str(trace)]
    item = dict(space=space, warmup=warmup, command=cmd, verified=False,
                started_ns=time.time_ns(), trace=str(trace))
    write(receipt, item)
    try:
        affinity()
        item["load_before"] = sampled_load()
        try:
            execute(cmd, stdout, stderr, item)
        finally:
            item["load_after"] = sampled_load()
            if trace.exists():
                item["payload_bytes"] = trace.stat().st_size
                item["payload_retained"] = True
        require(item["exit"] == 0 and stderr.stat().st_size == 0, f"{folder.name}: invocation failed")
        rss, involuntary, voluntary = map(int, regular(metrics).read_text().split())
        item.update(peak_rss_kib=rss, involuntary_context_switches=involuntary,
                    voluntary_context_switches=voluntary)
        require(rss > 0 and min(item["elapsed_ns"], item["child_cpu_ns"]) > 0
                and min(involuntary, voluntary) >= 0, "missing process evidence")
        outside = max(0, item["elapsed_ns"] - item["child_cpu_ns"])
        item.update(outside_child_cpu_ns=outside, dominant_interference=2*outside > item["elapsed_ns"])
        raw = regular(stdout).read_bytes()
        item["stdout_sha256"] = hashlib.sha256(raw).hexdigest()
        identity = file_identity(trace)
        remaining()
        item["payload_sha256"], different = verify_payload(
            trace, Path(record["payload"]), record["payload_sha256"])
        require(not different and file_identity(trace) == identity, f"{space}: changed payload bytes")
        expected = MIXED_WORK if space == "mixed" else CUBIC_WORK
        require(item["stdout_sha256"] == record["stdout_sha256"] and raw == ledger_bytes(expected),
                f"{space}: changed work ledger bytes")
        item["work"] = json.loads(raw)
        item["native_face_coefficients"] = record["native_face_coefficients"]
        remaining()
        item.update(verified=True, payload_identity=identity)
    except (Exception, KeyboardInterrupt) as error:
        item["failure"] = f"{type(error).__name__}: {error}"
        raise
    finally:
        write(receipt, item)
    return item


def decide(rounds, interference):
    ratios = [Fraction(row["runs"]["mixed"]["elapsed_ns"], row["runs"]["cubic"]["elapsed_ns"])
              for row in rounds if all(row["runs"].get(space, {}).get("verified") is True
                                       for space in SPACES)]
    if len(ratios) != len(ROUNDS) or [row["order"] for row in rounds] != list(map(list, ROUNDS)):
        return dict(status="abstain", reason="missing or invalid paired invocation")
    median = statistics.median(ratios)
    wins = sum(ratio < 1 for ratio in ratios)
    decision = dict(ratios=list(map(float, ratios)), median=float(median), strict_wins=wins)
    if interference:
        return dict(decision, status="abstain", reason="dominant interference", invocations=interference)
    return dict(decision, status="joint_saving"
                                 if median <= Fraction(9, 10) and wins >= 4 else "threshold_missed")


def campaign(args):
    manifest = args.archive / "freeze.json"
    freeze_sha = digest(manifest)
    approval = review(args.timing_review, "Q12-N timing freeze approved", f"timing-pin {args.pin}",
                      f"freeze-sha256 {freeze_sha}")
    runs = args.archive / "runs"
    runs.mkdir(mode=0o700)
    report = runs / "results.json"
    result = dict(complete=False, freeze_sha256=freeze_sha, timing_review=approval, warmups={},
                  rounds=[], decision=dict(status="abstain", reason="incomplete campaign"))
    write(report, result)
    try:
        frozen = read_checked(manifest, freeze_sha)
        require(frozen == snapshot(args), "inputs or host differ from approved freeze")
        interference, repeats = [], []
        result["eligibility"] = {space: {"near": True, "far": True} for space in SPACES}
        for number, order in enumerate([SPACES, *ROUNDS]):
            warmup = number == 0
            receipts = result["warmups"] if warmup else {}
            if not warmup:
                result["rounds"].append(dict(order=list(order), runs=receipts))
            for space in order:
                name = f"warmup-{space}" if warmup else f"round-{number}-{space}"
                result["attempt"] = name
                write(report, result)
                receipt = receipts[space] = invoke(runs / name, space, frozen["experiments"][space], warmup)
                if receipt["dominant_interference"]:
                    interference.append(name)
                if not warmup:
                    repeats.append(receipt)
                write(report, result)
        require(frozen == snapshot(args), "inputs or host changed during timing")
        require(digest(manifest) == freeze_sha and digest(args.timing_review) == approval["sha256"],
                "freeze or timing approval changed during timing")
        for receipt in [*result["warmups"].values(), *repeats]:
            require(file_identity(Path(receipt["trace"])) == receipt["payload_identity"],
                    "verified timed output changed after comparison")
        result["decision"] = decide(result["rounds"], interference)
        remaining()
        if result["decision"]["status"] != "abstain":
            for receipt in repeats:
                trace = Path(receipt["trace"])
                trace.unlink()
                receipt["payload_retained"] = False
                write(trace.parent / "receipt.json", receipt)
        result["complete"] = True
    except (Exception, KeyboardInterrupt) as error:
        result["decision"].update(status="abstain", reason=f"{type(error).__name__}: {error}")
        raise
    finally:
        result["finished_ns"] = time.time_ns()
        write(report, result)
    print(json.dumps(result["decision"], sort_keys=True))
    return {"joint_saving": 0, "threshold_missed": 1, "abstain": 2}[result["decision"]["status"]]


def self_check():
    def rounds(times, cubic=100):
        return [dict(order=list(order), runs={space: dict(elapsed_ns=elapsed, verified=True)
                                            for space, elapsed in zip(SPACES, (mixed, cubic), strict=True)})
                for order, mixed in zip(ROUNDS, times, strict=True)]

    good = rounds([90, 90, 90, 99, 100])
    for trial, interference, expected in (
        (good, [], "joint_saving"), (good, ["warmup-mixed"], "abstain"),
        (good[:4], [], "abstain"), (rounds([90, 90, 90, 100, 100]), [], "threshold_missed"),
        (rounds([91] * 5), [], "threshold_missed"), (rounds([90] * 5, cubic=99), [], "threshold_missed"),
    ):
        require(decide(trial, interference)["status"] == expected, "synthetic decision differs")
    with tempfile.TemporaryDirectory() as directory:
        original, output = (Path(directory) / name for name in ("orig", "output"))
        original.write_bytes(b"identical")
        output.write_bytes(b"identical")
        require(verify_payload(output, original, digest(original), 9)[1] is False,
                "repeated payload rejected")
        output.write_bytes(b"different")
        require(verify_payload(output, original, digest(original), 9)[1] is True, "changed payload accepted")
    print("Synthetic paired decision and payload checks passed")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--prepare", action="store_true")
    modes.add_argument("--run", action="store_true")
    modes.add_argument("--self-check", action="store_true")
    parser.add_argument("--pin")
    parser.add_argument("--verification", type=Path)
    parser.add_argument("--verification-sha256")
    parser.add_argument("--eligibility-review", type=Path)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--timing-review", type=Path)
    args = parser.parse_args()
    if args.self_check:
        return self_check()
    if not all((args.pin, args.verification, args.eligibility_review, args.archive,
                re.fullmatch(r"[a-f0-9]{64}", args.verification_sha256 or ""))):
        parser.error("--pin, --verification, --verification-sha256, --eligibility-review "
                     "and --archive are required")
    if args.run != bool(args.timing_review):
        parser.error("--timing-review is required with --run and disallowed with --prepare")
    for field in ("verification", "eligibility_review", "archive", "timing_review"):
        path = getattr(args, field)
        if path is not None:
            setattr(args, field, path.resolve())
    try:
        remaining()
        affinity()
        if args.run:
            lock = os.open(args.verification, os.O_RDONLY | os.O_DIRECTORY)
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                return campaign(args)
            finally:
                os.close(lock)
        args.archive.mkdir(mode=0o700)
        manifest = args.archive / "freeze.json"
        write(manifest, snapshot(args))
        print(f"{digest(manifest)}  {manifest}")
        return 0
    except (Exception, KeyboardInterrupt) as error:
        print(f"Q12-N abstain: {type(error).__name__}: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())

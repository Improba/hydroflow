"""Measure D5 coastal capacity in disposable, isolated CPU checkouts on Linux."""

import argparse
import gzip
import hashlib
import os
import platform
import resource
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from scripts import measure_examples as bench
from scripts.measure_examples import require, digest, read, save
from scripts.research import check_capacity as controls

BASE = "62425688802dc74ebae3ddbfe11c47614c36cac4"
VALIDATOR = "crates/hydroflow-model/src/study/validation.rs"
PROGRAMS = ("hydroflow", "hydroflow-runner")
AFFINITY = [0, 1, 3, 6, 8, 10]
GIB = 1024 ** 3
ORDER = [
    ("production", "valley", controls.CELL_ERROR),
    ("production", "control", None),
    ("trial", "control", None),
    ("trial", "row", "model swe_2d permits at most 960000 grid cells"),
    ("trial", "interval", "model swe_2d permits at most 57600000 grid cells times output intervals"),
    ("trial", "lake", None),
    ("trial", "wet", None),
    ("trial", "minute-1", None),
    ("trial", "minute-6", None),
    ("trial", "valley", None),
    ("trial", "valley", None),
]


def git(folder, *args):
    return subprocess.check_output(["git", *args], cwd=folder, text=True).strip()


def resources(folder):
    memory = next(int(line.split()[1]) * 1024 for line in Path("/proc/meminfo").read_text().splitlines()
                  if line.startswith("MemAvailable:"))
    free = shutil.disk_usage(folder).free
    require(memory >= 12 * GIB and free >= 20 * GIB, "insufficient memory or disk space")
    return {"available_memory_bytes": memory, "free_bytes": free}


def candidate(text):
    for name, old, new in (("MAX_HYDRAULIC_CELLS", "240_000", "960_000"),
                           ("MAX_CELL_INTERVALS", "24_000_000", "57_600_000")):
        token = f"const {name}: u64 = {old};"
        require(text.count(token) == 1, "unexpected hydraulic safeguard")
        text = text.replace(token, f"const {name}: u64 = {new};")
    return text


def build(root, mode):
    folder = root / mode
    git(ROOT, "clone", "--quiet", "--local", "--no-hardlinks", "--no-checkout", ".", str(folder))
    git(folder, "checkout", "--quiet", "--detach", BASE)
    original = git(folder, "show", f"{BASE}:{VALIDATOR}") + "\n"
    if mode == "trial":
        (folder / VALIDATOR).write_text(candidate(original))
        git(folder, "commit", "-qm", "Disposable coastal trial limits only", "--", VALIDATOR)
        require(git(folder, "diff", "--name-only", BASE) == VALIDATOR, "unexpected scratch diff")
    start = time.monotonic()
    with (root / f"{mode}.log").open("xb") as log:
        subprocess.run(["cargo", "build", "--frozen", "--release", "-j6", "--bins",
                        "-p", "hydroflow-cli", "-p", "hydroflow-app",
                        "--features", "hydroflow-app/measure-output"],
                       cwd=folder, stdout=log, stderr=subprocess.STDOUT, check=True,
                       env={**os.environ, "CARGO_TARGET_DIR": str(folder / "target")})
    elapsed = time.monotonic() - start
    require(not git(folder, "status", "--porcelain", "-uall"), "dirty trial build")
    return dict(commit=git(folder, "rev-parse", "HEAD"), tree=git(folder, "rev-parse", "HEAD^{tree}"),
                build_s=elapsed, validation_sha256=digest(folder / VALIDATOR),
                binaries={name: digest(folder / "target/release" / name) for name in PROGRAMS})


def prepare(root, source, pin):
    from scripts.research.coastal_input import write_valley
    root.mkdir()
    cpu = next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
               if line.startswith("model name"))
    flags = {k: os.environ[k] for k in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS",
             "CARGO_BUILD_TARGET", "CARGO_PROFILE_RELEASE_OPT_LEVEL") if os.environ.get(k)}
    require(not flags, "clear local build overrides before the comparison")
    info = dict(commit=pin, application=BASE, affinity=AFFINITY, nice=10,
                cpu=cpu, kernel=platform.release(), build_overrides=flags,
                compiler=subprocess.check_output(["rustc", "-V"], text=True).strip(),
                resources=resources(root), order=ORDER, inputs={}, builds={})
    for mode in ("production", "trial"):
        info["builds"][mode] = build(root, mode)
    start = time.monotonic()
    for key, duration, threads in (("valley", 3600, 6), ("minute-1", 60, 1), ("minute-6", 60, 6)):
        path = root / f"{key}.json"
        data = write_valley(source, path, duration, threads)
        info["inputs"][key] = dict(data, rows=1600, columns=600, period_s=60)
    for key, rows, duration in (("control", 400, 1), ("row", 1601, 1), ("interval", 1600, 61),
                                ("lake", 1600, 60), ("wet", 1600, 1)):
        cells = 600 * rows
        study = controls.build_study(controls.Case(key, 600, rows, duration, 1))
        threads = 1 if key == "control" else 6
        study["numerics"]["threads"] = threads
        if key in {"row", "interval"}:
            study["numerics"]["max_runtime_ms"] = 1000
        if key == "wet":
            # Two nontrivial maxima per cell can be much larger than a sparse flood.
            study["domain"]["terrain"]["elevation_m"] = [0.0, 0.12345678912345678] * (cells // 2)
            study["conditions"]["initial"]["qx_m2_s"] = [0.37] * cells
        path = root / f"{key}.json"
        bench.request(path, study)
        info["inputs"][key] = dict(sha256=digest(path), bytes=path.stat().st_size,
            initial_depth_sha256=hashlib.sha256(struct.pack("<d", 1) * cells).hexdigest(),
            rows=rows, columns=600, duration_s=duration, period_s=1, threads=threads)
    info["preparation_s"] = time.monotonic() - start
    save(root / "protocol.json", info)
    print("Protocol SHA-256", digest(root / "protocol.json"), flush=True)


def check_fields(archive, request, lake):
    fields = archive / "fields"
    metadata = read(fields / "zarr.json")["attributes"]
    nx, ny = request["columns"], request["rows"]
    frames = 1 + request["duration_s"] // request["period_s"]
    require(metadata["time"]["frame_count"] == frames and
            metadata["time"]["period_s"] == request["period_s"], "wrong field schedule")
    grid = metadata["grid"]
    require((grid["columns"], grid["rows"], grid["row_order"]) == (nx, ny, "north_to_south"),
            "wrong grid layout")
    payload = hashlib.sha256()
    compressed = 0
    for name in ("depth", "velocity_east", "velocity_north"):
        array = fields / name
        spec = read(array / "zarr.json")
        require(spec["shape"] == [frames, ny, nx] and spec["data_type"] == "float64"
                and spec["chunk_grid"]["configuration"]["chunk_shape"] == [1, ny, nx],
                "unexpected frame shape or dtype")
        expected = struct.pack("<d", float(name == "depth")) * (nx * ny) if lake else None
        for index in range(frames):
            path = array / f"c/{index}/0/0"
            compressed += path.stat().st_size
            with gzip.open(path) as stream:
                raw = stream.read(nx * ny * 8 + 1)
            require(len(raw) == nx * ny * 8, "wrong decoded field size")
            if name == "depth" and not index:
                require(hashlib.sha256(raw).hexdigest() == request["initial_depth_sha256"],
                        "initial depth differs")
            if lake:
                require(raw == expected, "nonstationary lake")
            payload.update(raw)
    return dict(fields_sha256=payload.hexdigest(), frames=frames, compressed_bytes=compressed,
                raw_bytes=24 * nx * ny * frames)


def inspect(cli, directory, request, commit, record):
    manifest = read(directory / "stdout.json")
    archive = directory / "runs" / manifest["run_id"]
    engine = manifest["engine"]
    require(manifest["state"] == "completed" and manifest["exit_code"] == 0
            and engine["precision"] == "f64" and engine["commit"] == commit
            and engine["threads"] == manifest["resources"]["cpu_threads"] == request["threads"]
            and manifest["diagnostics"]["elapsed_s"] == request["duration_s"], "incomplete run")
    require(manifest == read(archive / "manifest.json"), "manifest mismatch")
    with (directory / "inspect.log").open("xb") as out:
        subprocess.run([cli, "--root", "runs", "inspect", manifest["run_id"]], cwd=directory,
                       stdout=out, stderr=subprocess.STDOUT, timeout=120, check=True)
    for file in manifest["artefacts"]:
        path = archive / file["path"]
        require(path.stat().st_size == file["size_bytes"] and digest(path) == file["sha256"],
                "corrupt archive artefact")
    record.update(check_fields(archive, request, record["case"] in {"control", "lake"}))
    record.update(maxima_bytes=(archive / "diagnostics/maxima.json").stat().st_size,
                  maxima_sha256=digest(archive / "diagnostics/maxima.json"),
                  archive_bytes=sum(p.stat().st_size for p in archive.rglob("*") if p.is_file()),
                  resolved_bytes=(archive / "study.resolved.json").stat().st_size,
                  diagnostics=manifest["diagnostics"], engine=engine)


def launch(cli, directory, study, record):
    # Collect Linux child RSS in a fresh parent so builds and previous trials
    # never contribute. Keep the existing timeout and worker reaping logic.
    pid = os.fork()
    if pid == 0:
        try:
            _, wall, completion = bench.launch(cli, directory, study, True, 1800)
            payload = dict(wall=wall, completion=completion)
        except Exception as exc:
            payload = dict(error=str(exc))
        try:
            payload["child_peak_bytes"] = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss * 1024
            save(directory / "process.json", payload)
        finally:
            os._exit(0)
    _, status = os.waitpid(pid, 0)
    require(status == 0, "measurement process did not finish")
    info = read(directory / "process.json")
    record["child_peak_bytes"] = info["child_peak_bytes"]
    if "error" in info:
        raise ValueError(info["error"])
    return info["wall"], info["completion"]


def failed_run(directory, record):
    stderr = (directory / "stderr.log").read_text()
    reason = "diagnostics/maxima.json exceeds 33554432 bytes"
    maxima = reason in stderr
    record.update(failure_stage="maxima publication" if maxima else "CLI or worker",
                  refusal_reason=reason if maxima else None,
                  remaining_store_bytes=sum(p.stat().st_size for p in (directory / "runs").rglob("*")
                                            if p.is_file()),
                  stderr_sha256=digest(directory / "stderr.log"))
    for name, prefix in (("integration_ns", "hydroflow-hydraulic-nanos="),
                         ("output_ns", "hydroflow-output-nanos="),
                         ("worker_ns", "hydroflow-worker-nanos="),
                         ("worker_peak_rss_kib", "hydroflow-worker-peak-rss-kib=")):
        record[name] = bench.timing_record(stderr, prefix) if prefix in stderr else None
    output = directory / "stdout.json"
    if output.stat().st_size:
        failure = read(output)
        record.update(state=failure["state"], warnings=failure["warnings"])


def run_one(directory, protocol, record):
    mode, key = record["build"], record["case"]
    root = directory.parent
    build_pin = protocol["builds"][mode]
    binaries = root / mode / "target/release"
    cli = binaries / "hydroflow"
    for name in PROGRAMS:
        require(digest(binaries / name) == build_pin["binaries"][name], "changed executable")
    study = root / f"{key}.json"
    request = protocol["inputs"][key]
    require(digest(study) == request["sha256"], "changed study")
    record.update(resources(directory), start_unix=time.time())
    refusal = record["expected_refusal"]
    if refusal is not None:
        try:
            launch(cli, directory, study, record)
        except ValueError as exc:
            require(str(exc).startswith("CLI exit 3."), "unexpected refusal status")
        else:
            raise ValueError("unexpected admission of oversized study")
        require((directory / "stderr.log").read_text().strip().endswith("Correct the study: " + refusal)
                and (directory / "stdout.json").stat().st_size == 0
                and not (directory / "runs").exists(), "unexpected refusal diagnostic")
        record.update(outcome="refused", exit_code=3)
        return
    start = time.monotonic()
    try:
        wall, completion = launch(cli, directory, study, record)
    except ValueError as exc:
        # A nonzero process exit is an experimental finding. An invalid
        # measurement (missing logs, timeout, etc.) invalidates the run.
        if not str(exc).startswith("CLI exit ") or mode != "trial" or key == "control":
            raise
        record.update(outcome="failed", exit_code=int(str(exc).split()[2].strip(".")),
                      failure_wall_s=time.monotonic() - start)
        failed_run(directory, record)
        return
    record.update(wall_s=wall / 1e9, exit_code=0, outcome="archive or instrumentation error")
    inspect(cli, directory, request, build_pin["commit"], record)
    stderr = (directory / "stderr.log").read_text()
    record.update(bench.timing_breakdown(
        stderr, wall, completion, request["rows"] * request["columns"],
        record["diagnostics"]["step_count"], request["threads"]))
    record.update(worker_peak_rss_bytes=bench.peak_rss_bytes(stderr), outcome="complete")


def parity(first, second):
    require(first["outcome"] == second["outcome"] == "complete", "missing completed comparison")
    for field in ("fields_sha256", "maxima_sha256", "diagnostics"):
        require(first[field] == second[field], f"{field} differs")


def run(root, pin, freeze):
    require(digest(root / "protocol.json") == freeze, "changed protocol")
    protocol = read(root / "protocol.json")
    require(protocol["commit"] == pin and protocol["order"] == [list(item) for item in ORDER],
            "protocol revision or order differs")
    rows = []
    report = dict(protocol_sha256=freeze, protocol=protocol, attempts=rows, complete=False)
    path = root / "report.json"
    require(not path.exists(), "use a fresh trial directory")
    try:
        for index, (mode, key, refusal) in enumerate(ORDER):
            directory = root / f"{index:02}-{mode}-{key}"
            directory.mkdir()
            record = dict(build=mode, case=key, expected_refusal=refusal)
            rows.append(record)
            print("Starting", directory.name, flush=True)
            run_one(directory, protocol, record)
            print(record["outcome"], record.get("wall_s"), flush=True)
            if index == 2:
                parity(rows[1], rows[2])
            if index == 8:
                if any(rows[i]["outcome"] != "complete" for i in (5, 7, 8)):
                    report["stopped"] = "missing schedule or moving prefix"
                    return
                parity(rows[7], rows[8])
            save(path, report)
        if all(r["outcome"] == "complete" for r in rows[-2:]):
            parity(*rows[-2:])
            report["baseline_within_180s"] = all(r["wall_s"] <= 180 for r in rows[-2:])
        report.update(complete=True, limits_alone_sufficient=all(
            row["outcome"] != "failed" for row in rows))
    except Exception as exc:
        if rows:
            rows[-1].setdefault("outcome", "invalid measurement")
        report["error"] = str(exc).replace(str(root), "<trial>")
        raise
    finally:
        save(path, report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin", required=True)
    parser.add_argument("--output", type=Path, required=True)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--prepare-from", type=Path)
    group.add_argument("--run-frozen")
    args = parser.parse_args()
    require(git(ROOT, "rev-parse", "HEAD") == args.pin and not git(ROOT, "status", "--porcelain", "-uall"),
            "use a clean trial checkout at the pinned commit")
    require(sorted(os.sched_getaffinity(0)) == AFFINITY and os.nice(0) == 10,
            "wrong CPU affinity or priority")
    if args.prepare_from:
        prepare(args.output.resolve(), args.prepare_from, args.pin)
    else:
        run(args.output.resolve(), args.pin, args.run_frozen)


if __name__ == "__main__":
    main()

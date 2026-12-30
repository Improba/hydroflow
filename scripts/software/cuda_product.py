"""Measure explicit product execution through publication on the D5 reference machine."""

import argparse
import os
from pathlib import Path
import platform
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import cuda_archive as archive
import measure_examples as bench

require = bench.require
ORDER = ["qualification-cpu", "qualification-cuda", "first-cpu", "first-cuda", "second-cuda", "second-cpu"]
CORES = [0, 1, 3, 6, 8, 10]


def machine():
    affinity = sorted(os.sched_getaffinity(0))
    require(affinity == CORES and os.nice(0) == 10, "Use taskset -c 0,1,3,6,8,10 nice -n 10")
    return dict(kernel=platform.release(), arch=platform.machine(), affinity=affinity, nice=10)


def executables(folder):
    pins = bench.binary_pins(folder)
    name = "hydroflow-cuda-runner"
    runner = folder / name
    require(runner.is_file() and not runner.is_symlink() and os.access(runner, os.X_OK),
            "Missing CUDA companion")
    pins[name] = dict(path=str(runner), sha256=bench.digest(runner))
    return pins


def prepare(args):
    commit = bench.clean_commit()
    host = machine()
    pins = executables(args.bin_dir)
    cli = pins["hydroflow"]["path"]
    _, meta = archive.frozen_case(args.reference, "gorge")
    require(bench.digest(args.baseline) == meta["input_sha256"], "Unexpected gorge source")
    study = bench.read(args.baseline)
    study["numerics"]["threads"] = 6
    args.output.mkdir()
    path = args.output / "gorge.json"
    bench.request(path, study)
    estimate = bench.preflight(cli, path)["estimate"]
    require(estimate["requested_threads"] == 6 and estimate["cells"] == 240000,
            "Unexpected study grid or threads")
    protocol = dict(commit=commit, host=host, binaries=pins, source=meta["input_sha256"],
                    request=bench.digest(path), resolved=estimate["resolved_study_sha256"],
                    reference=bench.digest(args.reference / "manifest.json"),
                    order=ORDER, timeout_s=1800, budget_s=60, prepared_ns=time.time_ns())
    bench.save(args.output / "protocol.json", protocol)


def sample(args, plan, path, study, label):
    target = label.split("-")[1]
    folder = args.output / label
    folder.mkdir()
    print(label, flush=True)
    require(machine() == plan["host"] and bench.digest(path) == plan["request"], "Conditions changed")
    bench.verify_pins(plan["binaries"])
    cli = plan["binaries"]["hydroflow"]["path"]
    root, wall, drained = bench.launch(cli, folder, path, False, plan["timeout_s"], target=target)
    row = dict(label=label, target=target, wall_s=wall / 1e9, drained_s=drained / 1e9,
               within_budget=wall <= plan["budget_s"] * 1e9)
    bench.save(folder / "timing.json", row)
    manifest = bench.read(folder / "stdout.json")
    require(manifest["resolved_study_sha256"] == plan["resolved"], "Resolved input drift")
    require(manifest["engine"]["commit"] == plan["commit"], "Wrong source revision")
    run = root / manifest["run_id"]
    metadata, chunks = archive.check_archive(run, manifest, study, target)
    fields = archive.read_frames(run, chunks, metadata)
    score = archive.compare_case("gorge", args.reference, fields, metadata)
    row.update(engine=manifest["engine"], metadata=metadata, agreement=score,
               warnings=manifest["warnings"], manifest_sha256=bench.digest(run / "manifest.json"),
               resolved=manifest["resolved_study_sha256"], resources=manifest["resources"])
    bench.save(folder / "result.json", row)
    require(score["passed"], f"Agreement failed for {label}")
    print(f"{label} passed in {row['wall_s']:.3f} s", flush=True)
    return row


def run(args):
    protocol = args.output / "protocol.json"
    plan = bench.read(protocol)
    path = args.output / "gorge.json"
    require(plan["order"] == ORDER and plan["timeout_s"] == 1800 and plan["budget_s"] == 60,
            "Timing plan changed")
    require(bench.digest(args.reference / "manifest.json") == plan["reference"], "Reference changed")
    require(bench.clean_commit() == plan["commit"], "Source revision changed")
    require(plan["binaries"] == executables(args.bin_dir), "Installation changed")
    study = bench.read(path)
    report = dict(protocol_sha256=bench.digest(protocol), passed=False, samples={})
    dest = args.output / "report.json"
    with dest.open("x"):
        pass
    rows = report["samples"]
    identities = {}
    try:
        for label in ORDER:
            row = sample(args, plan, path, study, label)
            rows[label] = row
            require(identities.setdefault(row["target"], row["engine"]) == row["engine"],
                    "Changed device or engine during timing")
            bench.save(dest, report)
        bench.verify_pins(plan["binaries"])
        require(bench.clean_commit() == plan["commit"], "Source changed during timing")
        report["paired_cpu_over_cuda"] = [
            rows[pair + "-cpu"]["wall_s"] / rows[pair + "-cuda"]["wall_s"]
            for pair in ("first", "second")
        ]
        report["passed"] = True
    finally:
        bench.save(dest, report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("prepare", "run", "restart"))
    for name in ("bin-dir", "reference", "output", "baseline"):
        parser.add_argument("--" + name, type=lambda s: Path(s).resolve(), required=name != "baseline")
    args = parser.parse_args()
    if args.action == "prepare":
        if args.baseline is None:
            parser.error("prepare requires --baseline")
        prepare(args)
    elif args.action == "restart":
        from cuda_restart import restart
        plan = bench.read(args.output / "protocol.json")
        path = args.output / "gorge.json"
        require(bench.digest(path) == plan["request"] and bench.clean_commit() == plan["commit"],
                "Study or revision changed")
        require(plan["binaries"] == executables(args.bin_dir), "Installation changed")
        cli = args.bin_dir / "hydroflow"
        result = restart(cli, args.output / "restart", bench.read(path), plan["commit"])
        bench.save(args.output / "restart.json", result)
    else:
        run(args)


if __name__ == "__main__":
    main()

"""Qualify one CUDA gorge replay and compare product archives with the dense receipt."""

import argparse
import json
import math
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cuda_product as product

archive = product.archive
bench = product.bench
require = product.require
REPO = Path(__file__).resolve().parents[2]
DENSE_REPORT = REPO / "validation/reports/gates/d5/execution-gorge.json"
QUALIFICATION = "qualification-cuda"
CUDA_SAMPLES = [label for label in product.ORDER if label.endswith("-cuda")]
TIMED_CUDA = ("first-cuda", "second-cuda")
TIMING = ("label", "target", "wall_s", "drained_s", "within_budget")
CONTROLS = ("host", "source", "request", "resolved", "reference", "order", "timeout_s", "budget_s")
STABLE = ("model", "schema_version", "state", "exit_code", "resolved_study_sha256",
          "diagnostics", "warnings", "resources", "inputs", "terrain_metadata")


def encoded(value):
    # Python's round-trip float representation distinguishes both signed zeros.
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False)


def selected(mapping, keys):
    return {key: mapping[key] for key in keys}


def differences(dense, observed):
    common = dense.keys() & observed.keys()
    return dict(missing=sorted(dense.keys() - common), unexpected=sorted(observed.keys() - common),
                changed=sorted(key for key in common if encoded(dense[key]) != encoded(observed[key])))


def inspect(folder, label, plan, study, row):
    timing = selected(row, TIMING)
    require(timing == bench.read(folder / "timing.json"), f"Timing receipt differs for {label}")
    require(row["label"] == label and row["target"] == "cuda", f"Unexpected timing identity for {label}")
    wall, drained = row["wall_s"], row["drained_s"]
    require(0 < wall <= drained and math.isfinite(drained)
            and row["within_budget"] is (wall <= plan["budget_s"]), f"Invalid elapsed times for {label}")
    require(row["agreement"]["passed"] is True, f"Frozen gorge agreement failed for {label}")
    manifest = bench.read(folder / "stdout.json")
    run_id = manifest["run_id"]
    require(archive.RUN_ID.fullmatch(run_id), f"Invalid archive run ID for {label}")
    run = folder / "runs" / run_id
    require(bench.digest(run / "manifest.json") == row["manifest_sha256"],
            f"Manifest digest differs from the result for {label}")
    require(row["resolved"] == plan["resolved"] == manifest["resolved_study_sha256"],
            f"Resolved gorge request differs for {label}")
    require(manifest["engine"]["commit"] == plan["commit"], f"Engine revision differs for {label}")
    require(encoded(selected(manifest, ("warnings", "engine", "resources")))
            == encoded(selected(row, ("warnings", "engine", "resources"))),
            f"Manifest values differ from the result for {label}")
    metadata, _ = archive.check_archive(run, manifest, study, "cuda")
    require(encoded(metadata) == encoded(row["metadata"]), f"Archive metadata differs for {label}")

    snapshot = selected(manifest, STABLE)
    snapshot["metadata"] = metadata
    snapshot["engine"] = {key: value for key, value in manifest["engine"].items() if key != "commit"}
    snapshot.update({entry["path"]: entry["sha256"] for entry in manifest["artefacts"]})
    return snapshot


def load_dense(folder, report):
    pinned = bench.read(DENSE_REPORT)
    require(pinned["passed"] is True, "Dense product report failed")
    raw_result = folder / "result.json"
    result_digest = bench.digest(raw_result)
    expected = pinned["samples"][QUALIFICATION]
    require(result_digest == expected["raw_sha256"], "Dense qualification result digest differs")
    row = bench.read(raw_result)
    require(row["manifest_sha256"] == expected["manifest_sha256"], "Dense manifest pin differs")
    protocol_file = folder.parent / "protocol.json"
    protocol_digest = bench.digest(protocol_file)
    require(protocol_digest == pinned["protocol_sha256"], "Dense protocol digest differs")
    plan = bench.read(protocol_file)
    study_file = folder.parent / "gorge.json"
    require(bench.digest(study_file) == plan["request"], "Dense gorge request digest differs")
    dense = inspect(folder, QUALIFICATION, plan, bench.read(study_file), row)
    require(all(pinned["samples"][label]["agreement"]["passed"] is True for label in TIMED_CUDA),
            "Dense timed samples failed agreement")
    timed = {label: pinned["samples"][label]["wall_s"] for label in TIMED_CUDA}
    metadata = dense["metadata"]
    report["dense"] = dict(result_sha256=result_digest, manifest_sha256=row["manifest_sha256"],
                           protocol_sha256=protocol_digest, timed_cuda_wall_s=timed,
                           fastest_timed_cuda_wall_s=min(timed.values()),
                           inferred_dense_state_bytes=(metadata["steps"] + 1)
                           * metadata["nx"] * metadata["ny"] * 32)
    fault = {**dense, "metadata": {**metadata, "steps": metadata["steps"] + 1}}
    diff = differences(dense, fault)
    report["corrupted_metadata_control"] = dict(changes=diff, detected=diff["changed"] == ["metadata"])
    require(report["corrupted_metadata_control"]["detected"], "Corrupted metadata escaped comparison")
    return plan, dense


def load_request(directory, dense_plan, report):
    protocol_file = directory / "protocol.json"
    request_file = directory / "gorge.json"
    plan = bench.read(protocol_file)
    require(selected(plan, CONTROLS) == selected(dense_plan, CONTROLS), "Dense timing controls differ")
    require(bench.digest(request_file) == plan["request"], "Candidate gorge request digest differs")
    report["candidate_protocol_sha256"] = bench.digest(protocol_file)
    return plan, request_file, bench.read(request_file)


def compare_sample(folder, label, plan, study, row, dense, report):
    digest = bench.digest(folder / "result.json")
    observed = inspect(folder, label, plan, study, row)
    diff = differences(dense, observed)
    passed = not any(diff.values())
    report["samples"][label] = dict(correct=passed, wall_s=row["wall_s"], within_budget=row["within_budget"],
                                    result_sha256=digest, manifest_sha256=row["manifest_sha256"],
                                    changes=diff)
    return passed


def replay(args, dense_plan, dense, report):
    plan, path, study = load_request(args.output, dense_plan, report)
    require(plan["binaries"] == product.executables(args.bin_dir), "Candidate executable pins differ")
    require(bench.clean_commit() == plan["commit"], "Candidate revision differs")
    row = product.sample(args, plan, path, study, QUALIFICATION)
    bench.verify_pins(plan["binaries"])
    require(bench.clean_commit() == plan["commit"], "Candidate revision changed during timing")
    require(bench.digest(args.reference / "manifest.json") == plan["reference"], "Frozen reference changed")
    folder = args.output / QUALIFICATION
    report["correct"] = compare_sample(folder, QUALIFICATION, plan, study, row, dense, report)
    if args.stats is not None:
        report["observation_stats"] = bench.read(args.stats)
    require(report["correct"], "Candidate differs from the dense gorge archive")
    report["quicker_than_dense"] = row["wall_s"] < report["dense"]["fastest_timed_cuda_wall_s"]
    require(report["quicker_than_dense"], "Candidate did not beat the faster timed dense CUDA run")
    report["verdict"] = "eligible_for_full_qualification"


def compare(args, dense_plan, dense, report):
    plan, _, study = load_request(args.product_run, dense_plan, report)
    product_path = args.product_run / "report.json"
    summary = bench.read(product_path)
    report["product_report_sha256"] = bench.digest(product_path)
    require(summary["protocol_sha256"] == report["candidate_protocol_sha256"],
            "Product protocol digest differs")
    require(summary["passed"] is True and list(summary["samples"]) == product.ORDER,
            "Expected a completed product run in the prescribed order")
    for label in CUDA_SAMPLES:
        folder = args.product_run / label
        try:
            row = bench.read(folder / "result.json")
            require(encoded(row) == encoded(summary["samples"][label]), f"Product row differs for {label}")
            compare_sample(folder, label, plan, study, row, dense, report)
        except (OSError, ValueError, KeyError, TypeError) as error:
            report["samples"][label] = dict(correct=False, error=str(error))
    report["correct"] = all(sample["correct"] for sample in report["samples"].values())
    require(report["correct"], "One or more product CUDA samples differ from the dense gorge archive")
    cpu = {label: summary["samples"][label]["wall_s"] for label in ("first-cpu", "second-cpu")}
    require(all(math.isfinite(value) and value > 0 for value in cpu.values()), "Invalid paired CPU timing")
    ratios = [cpu[f"{pair}-cpu"] / report["samples"][f"{pair}-cuda"]["wall_s"]
              for pair in ("first", "second")]
    require(ratios == summary["paired_cpu_over_cuda"], "Product paired ratios differ")
    report["paired_cpu_over_cuda"] = ratios
    report["cuda_faster_than_cpu_in_both_pairs"] = all(ratio > 1 for ratio in ratios)
    report["verdict"] = "product_cuda_equivalent"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    initial = commands.add_parser("replay", help="Run only the candidate CUDA gorge qualification")
    later = commands.add_parser("compare", help="Compare all CUDA samples of a completed cuda_product.py run")
    path = lambda value: Path(value).resolve()
    for command in (initial, later):
        command.add_argument("--dense", type=path, required=True, help="Dense qualification-cuda folder")
        command.add_argument("--output", type=path, required=True, help="Fresh output directory")
    for name in ("bin-dir", "reference", "baseline"):
        initial.add_argument("--" + name, type=path, required=True)
    initial.add_argument("--stats", type=path, help="Optional JSON, with observation byte and elapsed costs")
    later.add_argument("--product-run", type=path, required=True, help="Complete cuda_product.py output")
    args = parser.parse_args()

    report = dict(action=args.action, correct=None, verdict="rejected", samples={})
    require(not args.output.exists(), f"Output already exists: {args.output}")
    try:
        if args.action == "replay":
            product.prepare(args)
        else:
            args.output.mkdir()
        dense_plan, dense = load_dense(args.dense, report)
        action = replay if args.action == "replay" else compare
        action(args, dense_plan, dense, report)
    except BaseException as error:
        report["error"] = dict(type=type(error).__name__, message=str(error))
        raise
    finally:
        args.output.mkdir(exist_ok=True)
        dest = args.output / "observation.json"
        with dest.open("x") as stream:
            json.dump(report, stream, indent=2, allow_nan=False)
            stream.write("\n")


if __name__ == "__main__":
    main()

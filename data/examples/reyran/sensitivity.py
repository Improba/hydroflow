"""Measure the fictional gorge controls sequentially and inspect the saved depths."""

import argparse
import array
import gzip
import hashlib
import json
import math
from pathlib import Path
import subprocess
import sys
import time

SPECS = json.loads(Path(__file__).with_name("manifest.json").read_bytes())["inputs"]


def require(condition, why):
    if not condition:
        raise ValueError(why)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def load(source, tag):
    raw = source.read_bytes()
    require(sha(raw) == SPECS[tag]["input_sha256"], f"changed input {source}")
    return json.loads(raw)


def run(cli, source, study, destination, tag):
    work = destination / tag
    work.mkdir()
    runs = work / "runs"
    start = time.monotonic()
    with (work / "log").open("wb") as err, (work / "result.json").open("wb") as output:
        result = subprocess.run(
            ["/usr/bin/time", "-v", "-o", work / "time.log", cli, "--root", runs, "run", source],
            stdout=output, stderr=err, timeout=900,
        )
    elapsed = time.monotonic() - start
    return inspect_run(work, tag, study, elapsed, result.returncode)


def inspect_run(work, tag, study, elapsed, status):
    runs = work / "runs"
    manifest = json.loads((work / "result.json").read_bytes())
    diag = manifest["diagnostics"]
    complete = manifest["state"] == "completed" and status == 0
    exhausted = (
        tag == "west-open" and status == 1 and manifest["state"] == "failed"
        and diag["step_count"] == 100_000 and 0 < diag["elapsed_s"] < 1800
        and "result_quality=unconverged" in (work / "log").read_text()
    )
    require(complete or exhausted, f"unexpected run outcome for {tag}")
    require(manifest["resolved_study_sha256"] == SPECS[tag]["resolved_study_sha256"],
            f"wrong study for {tag}")
    archive = runs / manifest["run_id"]
    require(json.loads((archive / "manifest.json").read_bytes()) == manifest, "manifest mismatch")
    require(sha((archive / "study.resolved.json").read_bytes()) == manifest["resolved_study_sha256"],
            "invalid study digest")
    recorded = {a["path"]: a["sha256"] for a in manifest["artefacts"]}
    for key, digest in recorded.items():
        path = (archive / key).resolve()
        require(path.is_relative_to(archive.resolve()) and sha(path.read_bytes()) == digest, key)
    require(diag["min_depth_m"] >= 0, "negative depth")
    if exhausted:
        # Keep the actual stopping data, never draw peaks or extents from a truncated interval.
        series, footprint = {}, None
    else:
        require(diag["elapsed_s"] == 1800, "invalid final time")
        series, footprint = sample(study, archive, recorded)
    return {
        "state": manifest["state"], "quality": "unconverged" if exhausted else "complete",
        "study_sha256": manifest["resolved_study_sha256"], "manifest_sha256": sha(
            (archive / "manifest.json").read_bytes()),
        "run_id": manifest["run_id"], "engine": manifest["engine"], "elapsed_s": elapsed,
        "field_bytes": manifest["resources"]["field_bytes"], "diagnostics": diag,
        "warnings": manifest["warnings"], "probes": series, "newly_wet_at_saved_times_m2": footprint,
    }


def sample(study, archive, recorded):
    domain = study["domain"]
    grid = domain["grid"]
    probes = {}
    for probe in domain["probes"]:
        x = probe["point"]["easting_m"] - grid["origin_easting_m"]
        y = grid["origin_northing_m"] - probe["point"]["northing_m"]
        col, row = math.floor(x / 5), math.floor(y / 5)
        require(0 <= col < 400 and 0 <= row < 600, "probe outside")
        index = 400 * row + col
        excluded = domain["exclusion_mask"]["excluded"][index]
        probes[probe["id"]] = {
            "row": row, "column": col, "excluded": excluded,
            "bed_m_ngf": domain["terrain"]["elevation_m"][index], "depth_m": [],
        }
    dry = study["numerics"]["dry_depth"]
    wet = bytearray(240000)
    initial = study["conditions"]["initial"]["depth_m"]
    for frame in range(31):
        key = f"fields/depth/c/{frame}/0/0"
        require(key in recorded, "uninventoried chunk")
        values = array.array("d")
        values.frombytes(gzip.decompress((archive / key).read_bytes()))
        if sys.byteorder == "big":
            values.byteswap()
        require(len(values) == len(wet), "wrong chunk shape")
        if frame == 0:
            require(values.tolist() == initial, "initial depth mismatch")
        for i, depth in enumerate(values):
            require(math.isfinite(depth) and depth >= 0, "bad saved depth")
            if depth > dry and initial[i] <= dry:
                wet[i] = 1
        for obs in probes.values():
            if not obs["excluded"]:
                obs["depth_m"].append(values[400 * obs["row"] + obs["column"]])
    for obs in probes.values():
        depths = obs["depth_m"]
        if not obs["excluded"]:
            obs["peak_m"] = max(depths)
            obs["first_saved_peak_s"] = 60 * depths.index(obs["peak_m"])
            obs["peak_surface_m_ngf"] = obs["bed_m_ngf"] + obs["peak_m"]
    return probes, 25 * sum(wet)


def compare(records):
    baseline = records["baseline"]
    for tag, record in records.items():
        require(record["engine"] == baseline["engine"], "different build or worker count")
        for name, obs in record["probes"].items():
            ref = baseline["probes"][name]
            require(obs["excluded"] == ref["excluded"], "mask changed")
            if not obs["excluded"]:
                obs["peak_change_m"] = obs["peak_m"] - ref["peak_m"]
                obs["peak_surface_change_m"] = obs["peak_surface_m_ngf"] - ref["peak_surface_m_ngf"]
                obs["largest_depth_change_m"] = max(abs(a - b) for a, b in zip(
                    obs["depth_m"], ref["depth_m"], strict=True))
        print(tag, record["elapsed_s"], record["diagnostics"]["backflow_m3"], flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    parser.add_argument("inputs", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    args.destination.mkdir(exist_ok=False)
    results = {}
    for tag in SPECS:
        source = args.inputs / f"{tag}.json"
        study = load(source, tag)
        results[tag] = run(args.cli, source, study, args.destination, tag)
        state = results[tag]["quality"]
        print(f"{tag} {state} in {results[tag]['elapsed_s']:.3f} s", flush=True)
    compare(results)
    (args.destination / "sensitivity.json").write_text(json.dumps(results, indent=2, allow_nan=False) + "\n")
    if any(row["quality"] != "complete" for row in results.values()):
        raise SystemExit("Unconverged control. The report excludes it from all full-interval comparisons.")


if __name__ == "__main__":
    main()

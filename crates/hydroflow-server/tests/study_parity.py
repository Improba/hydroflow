"""Reproduce the D2 study preparation, export and interrupted-run controls."""
import gzip
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import time

from parity import (BIN, CLI, MCP, ROOT, McpClient, canonical, command, digest, http_server,
                    hydraulic_study, request, require, service, verify_archive)

READERS = ROOT / "scripts/software/interchange"


def study_fixture():
    study = hydraulic_study()
    x = 700000.25 + 23.5 * 5

    def point(row):
        return {"easting_m": x, "northing_m": 6600000.75 - row * 3}

    study["domain"]["probes"] = [{"id": "bridge", "point": point(12.5)}]
    study["domain"]["sections"] = [{"id": "crossing", "start": point(0), "end": point(48)}]
    return study


def invoke(*args):
    return subprocess.run([CLI, *args], capture_output=True, timeout=30)


def prepare(work, study):
    source, variant = work / "source.json", work / "variant.json"
    source.write_bytes(canonical(study))
    name = "Alternative"
    require(invoke("variant", source, name, source).returncode != 0, "overwrite was accepted")
    copy = command("variant", source, name, variant)
    require(copy == {**study, "name": name} == json.loads(variant.read_bytes()), "unexpected copy")
    require(source.read_bytes() == canonical(study), "changed source document")
    estimate = command("estimate", source)
    variant_digest = command("estimate", variant)["resolved_study_sha256"]
    require(variant_digest != estimate["resolved_study_sha256"],
            "the renamed variant kept its original digest")
    return source, copy, estimate, variant_digest


def measured(work, runs, source, estimate):
    cli, runner = work / "hydroflow", work / "hydroflow-runner"
    shutil.copy2(CLI, cli)
    runner.write_text("#!/bin/sh\nexec /usr/bin/time -f %M -o " + shlex.quote(str(work / "rss"))
                      + " " + shlex.quote(str(BIN / runner.name)) + ' "$@"\n')
    runner.chmod(0o700)
    start = time.perf_counter()
    output = subprocess.check_output([cli, "--root", runs, "run", source], timeout=30)
    elapsed = time.perf_counter() - start
    manifest = json.loads(output)
    require(manifest["state"] == "completed", "expected a finished hydraulic run")
    fields = verify_archive(runs, manifest)
    archive = runs / manifest["run_id"]
    chunks = [archive / path for path in fields if "/c/" in path]
    metadata = [archive / path for path in fields if path.endswith("zarr.json")]
    exact = {
        "cells": 2304, "frames": 3, "chunks": len(chunks),
        "raw_field_bytes": sum(len(gzip.decompress(path.read_bytes())) for path in chunks),
        "metadata_bytes": sum(path.stat().st_size for path in metadata),
        "resolved_study_sha256": manifest["resolved_study_sha256"],
    }
    for key, value in exact.items():
        require(estimate[key] == value, f"exact estimate mismatch for {key}")
    observed = {
        "steps": manifest["diagnostics"]["step_count"], "runtime_s": round(elapsed, 6),
        "peak_memory_bytes": int((work / "rss").read_text()) * 1024,
        "output_bytes": manifest["resources"]["field_bytes"],
    }
    (work / "manifest.json").write_bytes(output)
    return manifest, observed


def interrupted(work, runs):
    study = study_fixture()
    study["conditions"]["duration_s"] = 1000
    study["outputs"]["every_steps"] = 100
    study["numerics"]["max_runtime_ms"] = 1
    source = work / "interrupt.json"
    source.write_bytes(canonical(study))
    result = invoke("--root", runs, "run", source)
    require(result.returncode == 130, f"interruption failed: {result.stderr!r}")
    manifest = json.loads(result.stdout)
    require(manifest["state"] == "interrupted", "missing interruption")
    check = invoke("--root", runs, "inspect", manifest["run_id"])
    require(check.returncode == 0 and json.loads(check.stdout) == manifest, "invalid CLI inspection")
    require(b"result_quality=partial" in check.stderr and b"result_quality=partial" in result.stderr,
            "CLI did not disclose partial output")
    return manifest["run_id"]


def exports(work, runs, run_id):
    artifacts = {}
    for kind in ("fields", "series", "study"):
        path = work / (kind + (".csv" if kind == "series" else ".zip"))
        artifact = command("--root", runs, "export", kind, run_id, path)
        require(artifact["sha256"] == digest(path) and artifact["quality"] == "complete",
                "invalid CLI export reference")
        artifacts[kind] = artifact, path
    return artifacts


def parity(runs, study, copy, estimate, variant_digest, artifacts, partial):
    with http_server(runs) as base:
        require(request(base, "/api/v1/studies/estimate", study) == estimate, "HTTP estimate")
        body = {"study": study, "name": copy["name"]}
        require(request(base, "/api/v1/studies/variant", body) == copy, "HTTP variant")
        http_digest = request(base, "/api/v1/studies/validate", copy)["resolved_study_sha256"]
        require(http_digest == variant_digest, "HTTP and CLI variant digests differ")
        for kind, (artifact, path) in artifacts.items():
            entry = {"run_id": artifact["run_id"], "kind": kind}
            response = request(base, "/api/v1/exports", entry)
            require(response["artifact"] == artifact, "HTTP export reference")
            data = request(base, response["download_path"], binary=True)
            require(data == path.read_bytes(), "HTTP export bytes")
        partial_path = "/api/v1/runs/" + partial
        inspected = request(base, partial_path)
        monitored = request(base, partial_path + "/monitor")
        listed = request(base, "/api/v1/runs/list", {"state": "interrupted"})
        require(len(listed["runs"]) == 1, "interrupted run missing")
        for record in (inspected, monitored, listed["runs"][0]):
            require(record["quality"] == "partial", "HTTP showed incomplete output as valid")
        series = {"run_id": artifacts["series"][0]["run_id"]}
        reference = request(base, "/api/v1/exports/series", series)
        require(reference["artifact"] == artifacts["series"][0], "series reference mismatch")
    with service(MCP, runs, stdin=subprocess.PIPE) as process:
        mcp = McpClient(process)
        require(mcp.call("estimate", study) == estimate, "MCP estimate")
        require(mcp.call("variant", body) ==
                {"name": copy["name"], "model": copy["model"], "study_sha256": variant_digest}, "MCP variant")
        plan = mcp.plan("export_series", series)
        require(mcp.execute("export_series", series, plan) == reference, "MCP export reference")
        require(mcp.call("inspect", {"run_id": partial}) == inspected, "MCP inspection")
        require(mcp.call("monitor", {"run_id": partial}) == monitored, "MCP monitor")
        require(mcp.call("list", {"state": "interrupted"}) == listed, "MCP list")


def damaged(work, runs, run_id):
    path = runs / run_id / "fields/depth/c/0/0/0"
    original = path.read_bytes()
    target = work / "broken.zip"
    path.unlink()
    for changed in (False, True):
        if changed:
            path.write_bytes(bytes([original[0] ^ 1]) + original[1:])
        result = invoke("--root", runs, "export", "fields", run_id, target)
        require(result.returncode != 0 and not target.exists(), "corrupt archive exported")


def main():
    python = os.environ.get("HYDROFLOW_READER_PYTHON", ROOT / ".work/readers/bin/python")
    with tempfile.TemporaryDirectory(dir=ROOT / ".work", prefix="interchange-") as temp:
        work = Path(temp)
        runs = work / "runs"
        study = study_fixture()
        source, copy, estimate, variant_digest = prepare(work, study)
        manifest, actual = measured(work, runs, source, estimate)
        partial = interrupted(work, runs)
        artifacts = exports(work, runs, manifest["run_id"])
        parity(runs, study, copy, estimate, variant_digest, artifacts, partial)
        damaged(work, runs, manifest["run_id"])
        check = subprocess.check_output([python, "-I", "-B", READERS / "verify.py", work, BIN],
                                        cwd=ROOT, timeout=150)
        results = json.loads(check)
        require(source.read_bytes() == canonical(study), "source changed during export")
        report(estimate, actual, results, manifest["run_id"], partial)


def report(estimate, actual, results, run_id, partial):
    print("## Study preparation and interchange\n")
    print(f"Run `{run_id}` reproduced study `{estimate['resolved_study_sha256']}`.")
    print("CLI, HTTP and MCP agreed on the variant digest and estimate. The original stayed byte-identical.")
    print("The 2,304-cell grid produced three frames, nine chunks and",
          f"{estimate['raw_field_bytes']} raw bytes plus {estimate['metadata_bytes']} metadata bytes.\n")
    print("| Quantity | Low | High | Observed | Within scenarios |")
    print("|---|---:|---:|---:|---|")
    for key, value in actual.items():
        low, high = estimate[key]["low"], estimate[key]["high"]
        inside = "yes" if low <= value <= high else "no"
        print(f"| {key} | {low:.6g} | {high:.6g} | {value} | {inside} |")
    print("\nRuntime covers the blocking CLI invocation. GNU time measures worker peak RSS.")
    print("Coverage is not guaranteed. See the [method](../../docs/contracts/study-estimate.md).")
    print(f"\n- Interrupted run `{partial}` was marked partial by CLI, HTTP and MCP.")
    print("- HTTP delivered all three CLI exports byte for byte. MCP agreed on the CSV reference.")
    print("- Missing and modified chunks each prevented export after a successful download.")
    print(f"- pandas {results['pandas']} read {results['csv_rows']} rows. Probe and section checks passed.")
    print(f"- Zarr Python {results['zarr']} and zarrs {results['zarrs']} matched all",
          f"{results['field_values']} binary64 values, SHA-256 `{results['decoded_sha256']}`.")
    print(f"- Offline replay `{results['replayed_id']}` in `{results['image']}` matched all 13 field hashes.")


if __name__ == "__main__":
    main()

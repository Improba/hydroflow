"""Verify the fictional valley summary against the source archive, a copy and a damaged copy."""

import argparse
import gzip
from hashlib import sha256
import json
from pathlib import Path
import shutil
import struct
import subprocess
from tempfile import TemporaryDirectory

from agent_pair import digest, read_archive, require
from replay_mcp import BASELINE, CHECKOUT, Session


def cli(binary, root, *args, success=True):
    process = subprocess.run(
        [binary, "--root", root, *args], capture_output=True, timeout=60, check=False,
    )
    if success:
        require(process.returncode == 0, process.stderr.decode())
    else:
        require(process.returncode == 1 and not process.stdout and process.stderr,
                "Invalid archive did not fail cleanly")
    return process.stdout


def mcp(binary, root, run_id, expected):
    trace = {"calls": []}
    with subprocess.Popen([binary, "--root", root], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          bufsize=0) as process:
        session = Session(process, trace)
        try:
            session.request("initialize", {
                "protocolVersion": "2026-07-28", "capabilities": {},
                "clientInfo": {"name": "summary-evidence", "version": "1"},
            })
            session.send({"method": "notifications/initialized"})
            tools = session.request("tools/list", {})["tools"]
            require(sum(tool["name"] == "study_summary" for tool in tools) == 1, "Missing tool")
            listing = trace["calls"][-1]["result_bytes"]
            receipt = session.call("study_summary", {"run_ids": [run_id]})
            require(receipt["run_ids"] == [run_id] and receipt["content"].encode() == expected,
                    "Wrong MCP summary")
            require(receipt["sha256"] == sha256(expected).hexdigest()
                    and receipt["size_bytes"] == len(expected), "Wrong receipt")
            return listing
        finally:
            session.selector.close()
            process.stdin.close()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
                raise
            require(process.returncode == 0, "MCP did not stop cleanly")


def source(folder, reference, path, pointer=None):
    require(reference == {"run_id": folder.name, "path": path, "sha256": digest(folder / path),
                          "json_pointer": pointer}, f"Incorrect source for {path}")


def compare(folder, payload, study):
    document = json.loads(payload)
    require(document["schema_version"] == 1 and len(document["runs"]) == 1, "Wrong schema or count")
    row = document["runs"][0]
    manifest = json.loads((folder / "manifest.json").read_bytes())
    require(row["run_id"] == folder.name and row["state"] == "completed"
            and row["quality"] == "complete" and row["limitations"], "Missing quality or caveats")
    require(row["study_name"] == study["name"] and row["model"] == study["model"], "Wrong study")
    require(row["assumptions"]["grid"] == study["domain"]["grid"]
            and row["assumptions"]["outputs"] == study["outputs"], "Changed grid or outputs")
    provenance = row["provenance"]
    source(folder, provenance["manifest"], "manifest.json")
    source(folder, provenance["resolved_study"], "study.resolved.json")
    require(provenance["engine"] == manifest["engine"], "Engine mismatch")
    source(folder, row["diagnostics"]["source"], "manifest.json", "/diagnostics")
    require(row["diagnostics"]["values"] == manifest["diagnostics"], "Diagnostics mismatch")
    fields = row["fields"]
    source(folder, fields["source"], "fields/zarr.json", "/attributes/time")
    require(fields["frame_count"] == 21 and fields["last_elapsed_s"] == study["conditions"]["duration_s"],
            "Unexpected time coverage")
    grid = study["domain"]["grid"]
    count = grid["rows"] * grid["columns"]
    results = []
    for item, requested in zip(fields["last_frame_ranges"], study["outputs"]["fields"], strict=True):
        name = requested["name"]
        require(item["field"] == name and item["unit"] == requested["unit"], "Wrong variable or unit")
        path = f"fields/{name}/c/20/0/0"
        source(folder, item["source"], path)
        metadata = json.loads((folder / f"fields/{name}/zarr.json").read_bytes())
        dtype = {"float64": "d", "float32": "f"}[metadata["data_type"]]
        values = struct.unpack(f"<{count}{dtype}", gzip.decompress((folder / path).read_bytes()))
        require((item["minimum"], item["maximum"]) == (min(values), max(values)), "Wrong range")
        results.append(f"| {name} | {min(values)} | {max(values)} | {item['unit']} |")
    return results


def verify(work, binaries):
    root, copy = work / "original", work / "copy"
    binary = binaries / "hydroflow"
    baseline = CHECKOUT / BASELINE
    study = json.loads(baseline.read_bytes())
    cli(binary, root, "run", baseline)
    archive = read_archive(root, study)
    run_id = archive["run_id"]
    shutil.copytree(root / run_id, copy / run_id)
    args = ("study-summary", run_id)
    payload = cli(binary, root, *args)
    ranges = compare(root / run_id, payload, study)
    repeated = cli(binary, copy, *args)
    require(repeated == payload, "Copied archive differs")
    listing = mcp(binaries / "hydroflow-mcp", copy, run_id, repeated)
    for path in ["study.resolved.json", "fields/depth/c/20/0/0"]:
        altered = copy / run_id / path
        original = altered.read_bytes()
        altered.write_bytes(original + b" " if path.endswith(".json") else original[:-1])
        cli(binary, copy, *args, success=False)
        altered.write_bytes(original)
        require(cli(binary, copy, *args) == payload, "Restored archive differs")
    require(cli(binary, root, *args) == payload, "Source archive changed")
    return "\n".join([
        "# Replaying a study summary", "",
        "Generated by [study_summary.py](../../../../scripts/software/study_summary.py).",
        "The client uses local stdio. To reproduce the release check run",
        "`cargo build --frozen --release --workspace` and",
        "`python3 -B scripts/software/study_summary.py`.", "",
        f"- CLI SHA-256 `{digest(binary)}`",
        f"- MCP SHA-256 `{digest(binaries / 'hydroflow-mcp')}`",
        f"- Input file SHA-256 `{digest(baseline)}`",
        f"- Resolved study SHA-256 `{archive['resolved_study_sha256']}`",
        f"- Fictional valley run `{run_id}`",
        f"- Published summary SHA-256 `{sha256(payload).hexdigest()}`",
        f"- Copied archive summary SHA-256 `{sha256(repeated).hexdigest()}`",
        f"- Identical CLI and MCP content, {len(payload)} bytes including the final newline",
        f"- MCP tool listing, {listing} bytes in the result", "",
        "The manifest, diagnostics, study, quality, grid and output declarations agree.",
        "The last of 21 frames was decoded independently from the gzip chunks.",
        "Each range points to the exact chunk in this run with its SHA-256.", "",
        "| Variable | Minimum | Maximum | Unit |", "|---|---:|---:|---|", *ranges, "",
        "Appending whitespace to the resolved input and truncating a depth chunk each",
        "caused exit 1 with empty stdout. Each repair restored identical bytes.",
        "The comparison covers copies of one archive. A new run has its own identity",
        "and provenance. This exercise does not qualify the hydraulic model.", "",
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=CHECKOUT / "target/release")
    options = parser.parse_args()
    with TemporaryDirectory() as folder:
        report = verify(Path(folder), options.bin_dir.resolve())
    print(report, end="")


if __name__ == "__main__":
    main()

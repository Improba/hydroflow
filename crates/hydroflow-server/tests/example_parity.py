"""Measure the two Studio journeys and reproduce their archives from separate roots."""

import gzip
import json
import os
from pathlib import Path
import select
import shlex
import shutil
import subprocess
import sys
import tempfile
import time

from parity import (BIN, CLI, MCP, ROOT, SERVER, McpClient, digest, equivalent, require,
                    service, verify_archive)

IMAGE = "ubuntu@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09"
PUBLIC = ROOT / "data/examples/reyran"
RUNNER = BIN / "hydroflow-runner"
BROWSER = ROOT / "scripts/software/studio/example-evidence.mjs"


def read(path):
    return json.loads(path.read_bytes())


def save(path, data):
    path.write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


def prepare(work):
    folder = work / "prepared"
    cache = os.environ.get("HYDROFLOW_TERRAIN_CACHE", ROOT / "data/cache")
    for args in [("prepare.py", CLI, cache, folder), ("check_inputs.py", folder)]:
        script, *inputs = args
        subprocess.run([sys.executable, "-B", PUBLIC / script, *inputs], check=True,
                       stdout=sys.stderr, timeout=120)
    return folder / "baseline.json"


def studio(work, scenario, study):
    runs = work / "studio"
    args = ["node", BROWSER, scenario]
    with service(SERVER, runs, "--port", "0", "--studio-dir", "front/dist", lot="examples") as server:
        require(select.select([server.stdout], [], [], 10)[0], "no server address")
        base = server.stdout.readline().strip()
        require(base.startswith("http://127.0.0.1:"), "unexpected server address")
        subprocess.run([*args, base, work, runs, *([study] if study else [])], check=True,
                       stdout=sys.stderr, timeout=1200)
    proof = read(work / "browser.json")
    require(proof["passed"] and proof["scenario"] == scenario, "incomplete browser proof")
    require(proof["runs"]["original"]["id"] != proof["runs"]["variant"]["id"], "same run ID")
    return proof


def command(work, source, isolated):
    # Measure just the worker. GNU time replaces the runner entry point, then
    # starts the exact same executable with unchanged arguments.
    incoming = work / "input"
    incoming.mkdir()
    shutil.copy2(source, incoming / "study.json")
    shutil.copy2(CLI, incoming / "hydroflow")
    shutil.copy2(RUNNER, incoming / "worker")
    shutil.copy2("/usr/bin/time", incoming / "time")
    runs = work / "runs"
    runs.mkdir()
    src, dst = (Path("/input"), Path("/output")) if isolated else (incoming, runs)
    wrapper = incoming / "hydroflow-runner"
    measure = shlex.join([str(src / "time"), "-f", "%M", "-o", str(dst / "rss"), str(src / "worker")])
    wrapper.write_text(f'#!/bin/sh\nexec {measure} "$@"\n')
    wrapper.chmod(0o700)
    args = [src / "hydroflow", "--root", dst, "run", src / "study.json"]
    if isolated:
        args = [
            "docker", "run", "--rm", "--pull=never", "--network=none", "--read-only",
            "--cap-drop=ALL", "--security-opt=no-new-privileges", "--user", f"{os.getuid()}:{os.getgid()}",
            "--label=project=hydroflow", "--label=lot=examples",
            "--mount", f"type=bind,src={incoming},dst=/input,readonly",
            "--mount", f"type=bind,src={runs},dst=/output", IMAGE, *args,
        ]
    started = time.monotonic()
    raw = subprocess.check_output(args, timeout=600)
    elapsed = time.monotonic() - started
    manifest = json.loads(raw)
    require(manifest["state"] == "completed", "incomplete CLI archive")
    return manifest, elapsed, int((runs / "rss").read_text()) * 1024


def mcp_replay(root, source, reference):
    # This fixed test authorises only a fresh launch of the exact study already
    # checked by the browser. No caller-supplied plan or persistent root is used.
    study = read(source)
    require(not root.exists(), "MCP needs its own fresh root")
    with service(MCP, root, lot="examples", stdin=subprocess.PIPE) as host:
        client = McpClient(host)
        plan = client.plan("launch", study)
        preview = plan["preview"]
        expected = reference["resolved_study_sha256"]
        require(preview["source"]["resolved_study_sha256"] == expected, "different MCP plan")
        require(preview["resources"]["requested_threads"] == study["numerics"]["threads"],
                "unexpected MCP resource request")
        receipt = client.execute("launch", study, plan)
        identity = {"run_id": receipt["run_id"]}
        deadline = time.monotonic() + 600
        while client.call("monitor", identity)["state"] in {"queued", "running"}:
            require(time.monotonic() < deadline, "MCP run timed out")
            time.sleep(0.5)
        manifest = client.call("inspect", identity)["manifest"]
        require(equivalent(reference, manifest), "MCP archive differs")
        verify_archive(root, manifest)
        require(receipt["run_id"] != reference["run_id"], "expected distinct MCP replay")
        return {"run_id": receipt["run_id"], "preview": preview}


def verify(work, label, run, isolated):
    source = work / (label + ".study.json")
    require(digest(source) == run["studyFileSha256"], "changed Studio request")
    reference = read(work / "studio" / run["id"] / "manifest.json")
    require(reference["run_id"] == run["id"], "unexpected archive ID")
    expected = verify_archive(work / "studio", reference)
    dest = work / label
    dest.mkdir()
    replay, seconds, rss = command(dest, source, isolated)
    require(equivalent(reference, replay), "CLI changed the manifest beyond timestamps and ID")
    require(replay["run_id"] != run["id"], "CLI reused the Studio run")
    fields = verify_archive(dest / "runs", replay)
    require(fields == expected, "field hashes differ")
    estimate = json.loads(subprocess.check_output([CLI, "estimate", source], timeout=30))
    require(estimate == run["estimate"], "CLI and Studio estimates differ")
    require(estimate["resolved_study_sha256"] == reference["resolved_study_sha256"], "study mismatch")
    chunks = [key for key in fields if "/c/" in key]
    meta = [key for key in fields if key.endswith("zarr.json")]
    files = dest / "runs" / replay["run_id"]
    actual = {
        "chunks": len(chunks), "metadata_bytes": sum((files / k).stat().st_size for k in meta),
        "raw_field_bytes": sum(len(gzip.decompress((files / k).read_bytes())) for k in chunks),
    }
    require(len(chunks) == 3 * estimate["frames"] and len(meta) == 4, "incomplete field inventory")
    for key, value in actual.items():
        require(estimate[key] == value, f"exact estimate mismatch for {key}")
    if not isolated:
        tag = "baseline" if label == "original" else "rougher"
        row = read(PUBLIC / "manifest.json")["inputs"][tag]
        require(row["resolved_study_sha256"] == run["studySha256"], "wrong Reyran variant")
    observed = {
        "steps": replay["diagnostics"]["step_count"], "runtime_s": run["timings"]["launchToArchive"] / 1000,
        "peak_memory_bytes": rss, "output_bytes": replay["resources"]["field_bytes"],
    }
    return {
        "study": run["studySha256"], "studio": run["id"], "cli": replay["run_id"],
        "cli_wall_s": seconds, "field_hashes": fields, "diagnostics": replay["diagnostics"],
        "warnings": replay["warnings"], "engine": replay["engine"], "timings_ms": run["timings"],
        "observed": observed, "estimate": {key: estimate[key] for key in observed},
        "archive_bytes": run["actual"]["outputBytes"], "within_target": observed["runtime_s"] <= 60,
        "quality_sha256": digest(work / run["qualityFile"]), "reading": run["reading"],
    }


def exercise(work, scenario):
    bridge = scenario == "bridge"
    start = time.monotonic()
    study = None if bridge else prepare(work)
    preparation = time.monotonic() - start
    proof = studio(work, scenario, study)
    results = {label: verify(work, label, proof["runs"][label], bridge)
               for label in ("original", "variant")}
    original = results["original"]
    reference = read(work / "studio" / original["studio"] / "manifest.json")
    require(results["variant"]["study"] != original["study"], "unchanged variant")
    replay = mcp_replay(work / "mcp", work / "original.study.json", reference)
    summary = {
        "scenario": scenario, "engine_commit": reference["engine"]["commit"], "mcp": replay,
        "preparation_s": preparation, "browser_s": proof["totalJourneyMs"] / 1000,
        "comparison_ms": proof["comparison"]["timing"], "browser_sha256": digest(work / "browser.json"),
        "browser": proof["browser"], "renderer": proof["renderer"], "runs": results,
        "offline_image": IMAGE if bridge else None, "cli_sha256": digest(CLI),
    }
    save(work / "measurements.json", summary)
    return summary


def report(summary):
    print("### " + ("Offline bridge" if summary["offline_image"] else "Fictional gorge release") + "\n")
    print(f"Input preparation {summary['preparation_s']:.3f} s. Browser {summary['browser_s']:.3f} s,",
          f"including a {summary['comparison_ms']} ms comparison. MCP replay `{summary['mcp']['run_id']}`.\n")
    for label, run in summary["runs"].items():
        print(f"**{label.capitalize()}**. Studio `{run['studio']}` and CLI `{run['cli']}` matched",
              f"on {len(run['field_hashes'])} field files. CLI elapsed {run['cli_wall_s']:.3f} s.")
        times = run["timings_ms"]
        print(f"Setup {times['setup']} ms, display {times['display']} ms.",
              f"Archive {run['archive_bytes']} bytes.")
        print("Studio met the 60 s execution target." if run["within_target"]
              else "Studio exceeded the 60 s execution target.")
        print("\n| Quantity | Low | High | Observed | Within scenarios |")
        print("|---|---:|---:|---:|---|")
        for key, value in run["observed"].items():
            low, high = (run["estimate"][key][k] for k in ("low", "high"))
            inside = "yes" if low <= value <= high else "no"
            print(f"| {key} | {low:.6g} | {high:.6g} | {value} | {inside} |")
        print()


def main():
    print("## Studio example replay\n")
    print("Runtime covers Studio launch to archive completion. GNU time measured peak worker RSS")
    print("during CLI replay. Bridge CLI runs used a container with networking disabled.")
    print("The MCP replay covers the original of each pair. The browser denied external requests.\n")
    for scenario in sys.argv[2:] or ["bridge", "gorge"]:
        require(scenario in {"bridge", "gorge"}, "unknown example")
        work = Path(tempfile.mkdtemp(dir=ROOT / ".work", prefix="example-" + scenario + "-"))
        print("Example evidence", work, file=sys.stderr, flush=True)
        report(exercise(work, scenario))


if __name__ == "__main__":
    main()

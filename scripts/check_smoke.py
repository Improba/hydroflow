"""Run smoke and verify that the independent controls really detected each injected fault."""
import json
import math
import os
from pathlib import Path
import resource
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib

ROOT = Path(__file__).resolve().parents[1]
REPORTS = ROOT / "validation/reports"
TRACE_CASES = {"a01", "a02", "a03", "a04", "a06-rupture-fond-sec-invariants",
               "a10-mise-au-repos-invariants", "a11-thacker-plan-invariants"}
FAULTS = {
    "missing-trajectory", "duplicate-trajectory", "missing-initialization", "missing-update",
    "duplicate-update", "reordered-update", "nonfinite-update", "time-gap", "missing-final-update",
    "transient-between-saved-frames",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify_case(item, case):
    name = case["id"]
    require(item["verdict"] == "fail" and item["runs"], f"{name} did not reject a measured result")
    require(item["duration_s"] > 0, f"{name} missing duration")
    expected = {metric["name"]: next(t for t in metric["threshold"] if t["config"] == "order1")
                for metric in case["metric"]}
    require(len(item["metrics"]) == len(expected), f"{name} incomplete measure count")
    for metric in item["metrics"]:
        threshold = expected.pop(metric["name"])
        value = metric["value"]
        bound = threshold["value"]
        require(type(value) in (float, int) and math.isfinite(value), f"{name} invalid numeric output")
        rejected = value > bound if threshold["kind"] == "max" else value < bound
        require(rejected and any(
            t["config"] == "order1" and t["kind"] == threshold["kind"] and
            t["threshold"] == bound and t["passed"] is False for t in metric["comparisons"]
        ), f"{name} did not demonstrate threshold rejection")
    if name in TRACE_CASES or name[:3] in TRACE_CASES:
        errors = item["trace_controls"]
        require(len(errors) == len(FAULTS) and {e["name"] for e in errors if e["failure"]} == FAULTS,
                f"{name} incomplete trace rejection evidence")


def smoke_cases(*reports):
    """Registered smoke cases, each of which every report must hold exactly once."""
    cases = {}
    for path in (ROOT / "validation/cases").glob("*/case.toml"):
        case = tomllib.loads(path.read_text())
        if case["status"] == "ready" and case["profile"] == "smoke":
            cases[case["id"]] = case
    for report in reports:
        every = [c["id"] for c in report["cases"]]
        ready = [c["id"] for c in report["cases"] if c["status"] == "ready"]
        require(cases and sorted(ready) == sorted(cases) and len(every) == len(set(every)),
                "missing or duplicated smoke case")
    return cases


def verify(normal, controls):
    require(normal["mode"] == "scientific" and normal["xtask_build_inputs_verified"] is True,
            "smoke ran without verified inputs")
    require(controls["mode"] == "negative-control" and controls["scientific_evidence"] is False,
            "negative controls must stay separate from scientific evidence")
    require(normal["profile"] == "smoke" and normal["filter"] is None, "expected full smoke")
    for key in ("profile", "filter", "lock_sha256", "commit", "engine_sha256", "cli_sha256",
                "cli_capabilities", "xtask_build_inputs_sha256"):
        require(normal[key] == controls[key] and (key == "filter" or normal[key]), f"mismatch for {key}")
    cases = smoke_cases(normal, controls)
    for item in normal["cases"]:
        if item["status"] != "ready":
            continue
        required = set(cases[item["id"]]["requires"])
        missing = required.difference(normal["cli_capabilities"])
        if missing:
            require(item["verdict"] == "skipped" and set(item["missing_capabilities"]) == missing,
                    f"incorrect capability gate for {item['id']}")
        else:
            require(item["verdict"] == "pass" and item["runs"] and item["metrics"],
                    f"no passing measurement for supported case {item['id']}")
    for item in controls["cases"]:
        if item["status"] == "ready":
            verify_case(item, cases[item["id"]])
    print(f"Verified the rejection of {len(cases)} synthetic controls, separate from physics.")


def scratch_parent():
    """Prefer memory-backed scratch for the hosted job's short-lived traces."""
    if os.environ.get("GITHUB_ACTIONS") != "true":
        return None
    root = Path("/dev/shm")
    workers = min(4, os.cpu_count() or 4)
    if (root.is_dir() and os.access(root, os.W_OK | os.X_OK)
            and shutil.disk_usage(root).free >= (workers * 1024 + 128) * 1024**2):
        return root
    return None


def run_science():
    parent = scratch_parent()
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.monotonic()
    with tempfile.TemporaryDirectory(prefix="hydroflow-smoke-", dir=parent) as scratch:
        print(f"Smoke scratch: {Path(scratch).parent}", flush=True)
        env = dict(os.environ, CARGO_PROFILE="ci", HYDROFLOW_SMOKE_PROGRESS="1", TMPDIR=scratch)
        subprocess.run(["scripts/validate.sh", "smoke"], check=True, env=env)
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    print(f"Scientific run: {time.monotonic() - start:.3f} s elapsed, "
          f"{after.ru_utime - before.ru_utime:.3f} s user CPU, "
          f"{after.ru_stime - before.ru_stime:.3f} s system CPU", flush=True)
    for case in json.loads((REPORTS / "smoke.json").read_bytes())["cases"]:
        runs = [r for r in case["runs"] if "trace_duration_s" in r]
        if runs:
            solve = sum(r["cli_duration_s"] for r in runs)
            trace = sum(r["trace_duration_s"] for r in runs)
            print(f"{case['id']}: CLI with writes {solve:.3f} s, trace verification {trace:.3f} s")


def main():
    os.chdir(ROOT)
    path = REPORTS / "control/smoke.json"
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "ci"
    run_science()
    require(not path.parent.is_symlink() and not path.is_symlink(), "invalid control path")
    previous = path.stat() if path.exists() else None
    status = subprocess.run([target / "xtask", "control-smoke", "--cli", target / "hydroflow"])
    require(status.returncode == 1, "negative controls must report failure")
    require(previous is None or not os.path.samestat(previous, path.stat()), "stale control evidence")
    verify(json.loads((REPORTS / "smoke.json").read_text()), json.loads(path.read_text()))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"Smoke verification failed: {error}")

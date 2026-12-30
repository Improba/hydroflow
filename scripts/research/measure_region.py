"""Measure the two frozen finite-region layouts after reproducing both uniform controls."""

import argparse
import json
from pathlib import Path
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from measure_challenge import SCALES, consistent, digest, discrepancies
from measure_detail import REPORTS
from region_observations import analyse
from region_preflight import preflight
from region_motion import blocks


def verify(root):
    controls = REPORTS / "region-controls.json"
    if preflight() != json.loads(controls.read_bytes()):
        raise ValueError("Checker preflight mismatch")
    for shear in (None, False, "0", 0.5, -0.5, complex(0), float("nan"), float("inf")):
        try:
            next(blocks("O", "cubic", shear=shear))
        except ValueError:
            continue
        raise ValueError("Missing or unsupported shear accepted")
    replay = subprocess.check_output([
        sys.executable, "-I", "-B", str(HERE / "measure_detail.py"),
        "--archive", str(root / "uniform-replay"),
    ])
    if replay != (REPORTS / "detail-results.json").read_bytes():
        raise ValueError("Higher-band signal report did not reproduce")
    return json.loads(replay)["runs"]


def read_probes(path, expected):
    if digest(path) != expected:
        raise ValueError(f"Bad probe digest in {path}")
    rows = np.fromfile(path, dtype="<f8").reshape(-1, 1 + 2 * len(SCALES))
    return {"time": rows[:, 0], **{
        key: rows[:, 1 + 2 * i:3 + 2 * i] for i, key in enumerate(SCALES)
    }}


def failures(signal):
    failed = [
        [item["name"], gate] for item in signal["passages"]
        for gate, passed in item["gates"].items() if not passed
    ]
    if not signal["spurious_reflection"]["passed"]:
        failed.append(["spurious_reflection", "peak"])
    if signal["passed"] != (not failed):
        raise ValueError("Inconsistent signal decision")
    # The pinned JSON sorts object keys. Preserve every failure independent of key order.
    return sorted(failed)


def compare_uniform(root, result, baseline):
    geometry, layout = result["geometry"], result["layout"]
    degree = {"cubic": 3, "quintic": 5}[layout]
    match, = [r for r in baseline if r["degree"] == degree and r["signal"]["geometry"] == geometry]
    target = read_probes(root / "uniform-replay" / f"{geometry}{degree}.bin", match["probe_sha256"])
    observed = read_probes(root / f"{geometry}-{layout}.bin", result["probe_sha256"])
    if not np.array_equal(target["time"], observed["time"]):
        raise ValueError("Different uniform save times")
    errors = discrepancies(observed, target)
    if not consistent(errors) or failures(match["signal"]) != result["failed_gates"]:
        raise ValueError(f"Inconsistent uniform control {geometry} {degree}")
    result["uniform"]["archive_errors_U_D"] = errors


def measure(root, baseline, layout, geometry):
    print(f"Starting {geometry} {layout}", file=sys.stderr, flush=True)
    result = analyse(blocks(geometry, layout, shear=0), geometry, layout, root)
    result["failed_gates"] = failures(result["signal"])
    if layout in ("cubic", "quintic"):
        compare_uniform(root, result, baseline)
    elif len(result["verification"]["transitions"]) != 2:
        raise ValueError("Missing transition")
    record = root / f"{geometry}-{layout}.json"
    record.write_text(json.dumps(result, indent=2, allow_nan=False, sort_keys=True) + "\n")
    largest = max(result["verification"]["maxima"].values())
    print(geometry, layout, largest, result["failed_gates"], file=sys.stderr, flush=True)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path, help="New directory for all probe archives")
    root = parser.parse_args().archive
    root.mkdir(exist_ok=False)
    baseline = verify(root)
    layouts = ("east", "west")
    runs = [measure(root, baseline, layout, geometry)
            for layout in ("cubic", "quintic", *layouts) for geometry in ("O", "W")]
    passed = {layout: all(r["signal"]["passed"] for r in runs if r["layout"] == layout)
              for layout in layouts}
    paths = (REPORTS / "region-controls.json", HERE / "region_motion.py", Path(__file__).resolve())
    result = {
        "scope": "Two fixed finite regions on the higher band. No cost or full U4 decision.",
        "frozen_protocol": "b938be16c79c45d7e7af673e6961a6624d679820",
        "sha256": {p.name: digest(p) for p in paths},
        "preflight_passed": True, "unsupported_shear_refused": True,
        "higher_band_reproduced": True, "runs": runs, "layout_passed": passed,
        "screen_passed": all(passed.values()),
    }
    print(json.dumps(result, indent=2, allow_nan=False, sort_keys=True))


if __name__ == "__main__":
    main()

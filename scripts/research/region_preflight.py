"""Reproduce the higher-band oracle and test the finite-region checker before replay."""

import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import detail_reference
import detail_scoring
from measure_detail import REPORTS, SOURCES, digest
from region_controls import run_controls
from region_observations import reject_bad_blocks


def preflight():
    paths = {name: REPORTS / f"detail-{name}.json" for name in ("reference", "controls", "results")}
    high = json.loads(paths["results"].read_bytes())
    inherited = {name: digest(HERE / f"{name}.py") for name in SOURCES}
    if inherited != high["sha256"] or high["qualifying_uniform_degrees"] != [5]:
        raise ValueError("Inconsistent higher-band baseline")
    for name, result, status in (
        ("reference", detail_reference.self_check(), "eligible"),
        ("controls", detail_scoring.run_controls(), "passed"),
    ):
        if result != json.loads(paths[name].read_bytes()) or result["status"] != status:
            raise ValueError(f"Inconclusive {name}")
    controls = run_controls()
    if not controls["passed"] or len(controls["negative"]) != 32 or len(controls["positive"]) != 8:
        raise ValueError("Checker controls failed")
    faults = reject_bad_blocks()
    if len(faults) != 8 or not all(faults.values()):
        raise ValueError("Malformed block controls failed")
    files = [HERE / f"{name}.py" for name in (
        "check_region", "region_controls", "region_observations", "region_preflight",
    )]
    files.extend(paths.values())
    files.append(HERE.parents[1] / "docs/science/region-protocol.md")
    return {
        "status": "passed", "native": controls, "rejected_blocks": faults,
        "higher_band": {"reference": "eligible", "controls": "passed", "sources": inherited},
        "sha256": {path.name: digest(path) for path in files},
    }


if __name__ == "__main__":
    print(json.dumps(preflight(), allow_nan=False, sort_keys=True, indent=2))

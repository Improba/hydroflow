"""Freeze the three packet inputs, the additional regression and column controls."""

import json
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import crossing_reference
import crossing_scoring
import patch_scoring
import reduced_column
from measure_detail import REPORTS, SOURCES, digest


def checked_column():
    check = reduced_column.self_check()
    if check["status"] != "passed":
        raise ValueError("Reduced column calculation not verified")
    for shear in (None, False, "0", 0.2, -0.2, np.nan, np.inf, 0j, np.bool_(False), np.timedelta64(0, "s")):
        try:
            reduced_column.column(1, shear=shear)
        except ValueError:
            continue
        raise ValueError("Unsupported shear accepted")
    for value in (True, np.bool_(True), np.timedelta64(1, "ns"), np.timedelta64(1, "s")):
        try:
            reduced_column.column(value, shear=0)
        except ValueError:
            continue
        raise ValueError("Invalid wavenumber accepted")
    expected = reduced_column.column(1, shear=0)
    if reduced_column.column(np.float64(1), shear=np.int64(0)) != expected:
        raise ValueError("Numeric scalar regression")
    return check


def preflight():
    reports = {
        "crossing-reference": crossing_reference.self_check(),
        "crossing-controls": crossing_scoring.run_controls(),
    }
    for name, result in reports.items():
        if result["status"] not in ("passed", "eligible"):
            raise ValueError(f"Inconclusive {name}")
        if result != json.loads((REPORTS / f"{name}.json").read_bytes()):
            raise ValueError(f"Changed {name}")
    controls = patch_scoring.run_controls()
    if not controls["passed"]:
        raise ValueError("Original U4 scoring controls failed")
    inherited = json.loads((REPORTS / "detail-results.json").read_bytes())
    if inherited["sha256"] != {name: digest(HERE / f"{name}.py") for name in SOURCES}:
        raise ValueError("Earlier packet implementation changed")
    scripts = ("reduced_column", "crossing_reference", "crossing_scoring", "reduced_preflight")
    files = [HERE / f"{name}.py" for name in scripts]
    files.extend(REPORTS / f"{name}.json" for name in (*reports, "packet-results", "detail-results"))
    for name in ("reduced-column", "reduced-protocol", "crossing-protocol"):
        files.append(HERE.parents[1] / "docs" / "science" / f"{name}.md")
    return {
        "column": checked_column(), "unsupported_shear_refused": True,
        "original_controls": {k: v["verified"] for k, v in controls["controls"].items()},
        "sha256": {path.name: digest(path) for path in files},
    }


if __name__ == "__main__":
    print(json.dumps(preflight(), sort_keys=True, indent=2, allow_nan=False))

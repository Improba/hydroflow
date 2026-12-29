"""Exploratory Ritter probes, separate from the preregistered A06 score."""
from pathlib import Path
import hashlib
import json
import sys

import numpy as np


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


root = Path("validation/references/analytic")
module_sha = sha(root / "ritter.py")
if module_sha != "caaecd34d31e73017a5339ef1388a143a11c0b343052977c8bff6424b1960353":
    raise ValueError("unexpected analytical module")
sys.path.insert(0, str(root))
import ritter

archive = Path("validation/reports/gates/d1/cutoff")
report = Path(sys.argv[1])
case = next(c for c in json.loads(report.read_bytes())["cases"] if c["id"] == "a06-rupture-fond-sec")
if case["verdict"] != "pass" or len(case["runs"]) != 2:
    raise ValueError("two completed orientations are required")
edges = np.linspace(0, 10, 401)
csv = root / "data/ritter.csv"
if sha(csv) != json.loads((archive / "summary.json").read_bytes())["inputs"][str(csv)]:
    raise ValueError("unexpected Ritter reference")
terminal = np.loadtxt(csv, delimiter=",", usecols=1)
evidence = []
for run in case["runs"]:
    axis = run["run_id"][0]
    arm = json.loads((archive / f"nominal_ritter-{axis}_1e-06/result.json").read_bytes())
    if arm["trace_sha256"] != run["trace_sha256"]:
        raise ValueError("different numerical time histories")
    times = np.asarray(arm["times_s"])
    means = np.array([ritter.cell_average(edges, time)[0] for time in times])
    if not np.array_equal(terminal, means[-1]):
        raise ValueError("terminal cell means differ from the frozen file")
    samples = run["wetting_probes"]
    if {max(p["ix"], p["iy"]) for p in samples} != {240, 300}:
        raise ValueError("both probes must be retained")
    for p in samples:
        index = max(p["ix"], p["iy"])
        series = means[:, index]
        wet = np.flatnonzero(series > p["dry_depth_m"])
        first = float(times[wet[0]]) if wet.size else None
        observed = p["first_wetting"]
        arrival = observed["elapsed_s"] if observed else None
        lag = arrival - first if arrival is not None and first is not None else None
        evidence.append(dict(axis=axis, index=index, distance_m=p["distance_m"],
                             cutoff_m=p["dry_depth_m"], reference_first_sample_s=first,
                             model_first_sample_s=arrival, lag_s=lag, reference_peak_m=float(series.max()),
                             model_peak_m=p["peak_depth_m"], reference_terminal_m=float(terminal[index])))
print(json.dumps(dict(profile_sha256=sha(report), reference_sha256=sha(csv), module_sha256=module_sha,
                      probes=evidence), indent=2, allow_nan=False))

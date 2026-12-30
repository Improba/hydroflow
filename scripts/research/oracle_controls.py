"""Exercise the D5 comparison boundary with digest-valid perturbations and invalid evidence."""

import argparse
import copy
from pathlib import Path
import shutil
import sys
import tempfile

import numpy as np

if __package__:
    from . import device_agreement as d
else:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import device_agreement as d


def edit_field(array, name):
    """Use a wet adjacent pair for depth errors, independently of the observed solution errors."""
    h = array[0, 0].max()
    limit = min(h * d.CONFIG["limits"]["maximum"], d.CONFIG["limits"]["depth_cap_m"])
    if name in ("local_depth", "within_limit"):
        delta = limit * (2 if name == "local_depth" else 0.25)
        depth = array[1, 0]
        wet = depth > 4 * delta
        y, x = np.argwhere(wet[:, :-1] & wet[:, 1:])[0]
        depth[y, x] += delta
        depth[y, x + 1] -= delta
    elif name == "dry_momentum":
        y, x = np.argwhere(array[1, 0] == 0)[0]
        array[1, 1, y, x] = 1e-12
    elif name == "mean_bias":
        array[-1, 0] += 2 * h * d.CONFIG["limits"]["mean"]
    elif name == "reversed_flow":
        array[-1, 2] *= -1
    else:
        raise ValueError(f"unknown perturbation {name}")


def run(reference, scratch):
    pins = d.read(d.PINS)
    d.require(d.freeze(reference) == pins, "frozen CPU source mismatch")
    sources = d.read(reference / "manifest.json")
    candidate = copy.deepcopy(sources)
    candidate["target"] = "control"
    candidate["cases"] = {k: candidate["cases"][k] for k in d.STANDARD}
    for key in d.STANDARD:
        shutil.copyfile(reference / f"{key}.npy", scratch / f"{key}.npy")

    def exercise(name, key="a02", expected="refused", gate=None):
        record = copy.deepcopy(candidate)
        selected = record["cases"][key]
        proof = copy.deepcopy(pins)
        path = scratch / f"{key}.npy"
        if name == "bad_pin":
            proof["manifest_sha256"] = "0" * 64
        elif name == "wrong_fields":
            selected["fields_sha256"] = "0" * 64
        elif name == "wrong_input":
            selected["input_sha256"] = "0" * 64
        elif name == "missing_frame":
            selected["times"].pop()
        elif name == "shifted_frame":
            selected["times"][-1] += 0.125
        elif name == "missing_case":
            del record["cases"][key]
        elif name == "false_target":
            record["target"] = "cpu"
        elif name != "exact":
            values = np.load(path, mmap_mode="r+", allow_pickle=False)
            edit_field(values, name)
            values.flush()
            del values
            selected["fields_sha256"] = d.digest(path)
        manifest = scratch / "manifest.json"
        d.write(manifest, record)
        result = d.attempt(reference, scratch, proof, "standard", "control", "f64")
        manifest.unlink()
        shutil.copyfile(reference / f"{key}.npy", path)
        d.require(result["status"] == expected, f"{name}: expected {expected}, got {result['status']}")
        details = {k: v for k, v in result.items() if k != "cases"}
        if "cases" in result:
            case = result["cases"][key]
            failures = [k for k, ok in case["gates"].items() if not ok]
            if gate:
                d.require(gate in failures, f"{name}: missing failure on {gate}")
            if name == "mean_bias":
                d.require(case["gates"]["h_maximum"], "mean control also failed the local limit")
            if name == "local_depth":
                d.require(case["gates"]["volume_difference"], "local error changed total water")
            details["case"] = key
            details["failures"] = failures
            details["field_sha256"] = selected["fields_sha256"]
            details["observations"] = {k: case["metrics"][k] for k in failures if k in case["metrics"]}
            if name == "within_limit":
                maximum = case["metrics"]["h_maximum"]
                d.require(maximum["value"] > 0, "missing subthreshold perturbation")
                details["observations"]["h_maximum"] = maximum
        return details

    results = {
        "exact": exercise("exact", expected="pass"),
        "within_limit": exercise("within_limit", expected="pass"),
        "local_depth": exercise("local_depth", "a02", "fail", "h_maximum"),
        "dry_momentum": exercise("dry_momentum", "a02", "fail", "inactive_discharge"),
        "mean_bias": exercise("mean_bias", "a09-x", "fail", "h_mean"),
        "reversed_flow": exercise("reversed_flow", "a09-y", "fail", "qy_maximum"),
        "shifted_frame": exercise("shifted_frame", "r02-x", "fail", "clock_exact"),
    }
    for name in ("wrong_input", "wrong_fields", "bad_pin", "missing_frame", "missing_case", "false_target"):
        results[name] = exercise(name)
    return {"controls": results, "passed": True, "pins_sha256": d.digest(d.PINS)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("report", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temporary:
        d.write(args.report, run(args.reference, Path(temporary)))

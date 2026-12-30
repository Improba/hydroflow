"""Recompute the archived M01 stopping decisions and ledgers from recorded windows."""

import hashlib
import json
import math
from pathlib import Path
import sys


def require(ok, message):
    if not ok:
        raise ValueError(message)


def history(run):
    inbound, outbound, changes = [], [], []
    steps = streak = 0
    windows = run["history"]
    require(len(windows) == 200 and not run["execution_error"], "expected complete history")
    for number, entry in enumerate(windows, 1):
        window = entry["window"]
        require(entry["time_s"] == number * 10 and window["elapsed_s"] == 10, "sampling time")
        require(window["threads"] == 1 and window["cells"] == 996 * 27, "configuration")
        steps += window["steps"]
        require(window["steps"] > 0 and entry["cumulative_steps"] == steps, "step count")
        values = [entry["changes"][f"relative_{key}_l1"] for key in ("depth", "discharge")]
        require(all(math.isfinite(x) and x >= 0 for x in values), "relative change")
        changes.append(max(values))
        streak = streak + 1 if max(values) < 1e-10 else 0
        require(streak == entry["consecutive_intervals"] and streak < 3, "stopping decision")

        ledger = window["boundary_balance"]
        inbound.append(ledger["inflow_m3"])
        outbound.append(ledger["outflow_m3"])
        require(inbound[-1] > 0 and outbound[-1] >= 0, "flow sign")
        added, removed = math.fsum(inbound), math.fsum(outbound)
        require(added == entry["cumulative_inflow_m3"], "inflow")
        require(removed == entry["cumulative_outflow_m3"], "outflow")
        initial, current = run["initial_volume_m3"], entry["volume_m3"]
        residual = math.fsum([current, -initial, -added, removed])
        scale = max(current, initial, added, removed)
        require(residual == entry["cumulative_residual_m3"] and scale == entry["volume_scale_m3"], "balance")
        require(abs(residual) / scale == entry["relative_residual"], "relative balance")

    require(run["steps"] == steps and run["elapsed_s"] == 2000, "run totals")
    peak = max(s["relative_residual"] for s in windows)
    print(f'| {run["experiment"]} | {steps} | {min(changes):.4g} | {peak:.4g} |')


def audit(path):
    report = json.loads(Path(__file__).with_name("etendu.json").read_bytes())
    case, = (c for c in report["cases"] if c["id"] == "m01-ressauts-obstacle")
    require(case["verdict"] == "execution-error" and not case["metrics"], "unexpected aggregate")
    require(case["thresholds"][0]["value"] == 0.0002, "wrong measurement target")
    require([r["experiment"] for r in case["runs"]] == list(range(1, 9)), "experiment order")
    inputs = path.read_bytes()
    print("| Run | Accepted steps | Smallest joint change | Peak relative volume residual |")
    print("|---|---:|---:|---:|")
    for run, data in zip(case["runs"], json.loads(inputs)["experiments"], strict=True):
        require(hashlib.sha256(inputs).hexdigest() == run["provenance"]["generated_inputs_sha256"], "inputs")
        require(run["experiment"] == data["id"], "input order")
        require(run["steady_score"] is None and run["first_steady_s"] is None, "unexpected score")
        require(run["initial_volume_m3"] == math.fsum(data["depth"] * 27) * 0.015 * 0.015, "initial volume")
        profile = run["last_sidewall_profile"]
        stage = [h + z for h, z in zip(profile["depth_m"], data["bed"], strict=True)]
        require(len(stage) == 996 and stage == profile["stage_m"], "sidewall stage")
        if data["id"] == 8:
            require(not run["history"] and run["elapsed_s"] == run["steps"] == 0, "completed windows")
            require(profile["depth_m"] == data["depth"], "expected initial profile only")
            require("step 1119 at t=3.949652706848168" in run["execution_error"], "unexpected abort")
            require("requires subcritical flow" in run["execution_error"], "missing outlet guard")
        else:
            history(run)


if __name__ == "__main__":
    audit(Path(sys.argv[1]))

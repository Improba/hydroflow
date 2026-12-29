"""Check the registered exact caps against the archived R0 controls."""

import hashlib
import json
import math
import runpy
import sys
import tomllib
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
GATE = HERE.parent
ROOT = HERE.parents[4]
CASES = ROOT / "validation/cases"


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def archive(relative):
    return json.loads((GATE / relative).read_text(encoding="utf-8"))


def load(case_id):
    return tomllib.loads((CASES / case_id / "case.toml").read_text(encoding="utf-8"))


def crossing(nominal, fault, cap, key):
    require(math.isfinite(nominal) and math.isfinite(fault) and 0 <= nominal <= cap < fault, key)


def corpus_caps():
    check = runpy.run_path(str(GATE / "corpus-review/verify.py"))["invariant"]
    inventory = archive("corpus-review/candidates.json")["cases"]
    controls = archive("corpus-review/controls.json")
    shore = archive("corpus-review/shore.json")
    history = archive("seuils/resultats/oracle-seuils-2.json")["cas"]
    caps = {}
    for case_id, record in inventory.items():
        if case_id[:3] in ("a01", "a02", "a03", "a04", "a09", "l08"):
            values = record["order1_max"]
            check(load(case_id), values, controls[case_id[:3]], shore, history)
            caps[case_id] = values
    return caps


def l02_caps():
    caps = {}
    evidence = archive("ten-periods/results.json")
    for shape in ("planar", "radial"):
        volume = evidence[shape]["srm"]["volume"]
        cap = volume["candidate_max"]
        budget = 10 * volume["steps"] * sys.float_info.epsilon
        require(cap / 10 < budget <= cap, f"L02 {shape} roundoff budget")
        max_steps = Fraction(str(cap)) // (10 * Fraction(sys.float_info.epsilon))
        require(max_steps == {"planar": 45035, "radial": 4503}[shape], f"L02 {shape} step limit")
        control = evidence[shape]["controls"]["transient_volume_loss"]
        require(control["output_only_relative_drift"] == 0, f"L02 {shape} transient control")
        crossing(volume["worst"]["relative"], control["max_relative_drift"], cap, shape)
        caps[f"volume-drift-{shape}"] = cap
    return caps


def companion_caps():
    caps = {}
    records = archive("mixed-invariants/results.json")["cases"]
    for parent, record in records.items():
        companion = record["companion"]
        pair = load(parent), load(companion)
        for field in ("setup", "profile", "model", "requires"):
            require(pair[0][field] == pair[1][field], f"{companion}: mismatched {field}")
        values = {}
        for name, result in record["exact_checks"].items():
            cap = result["candidate"]
            if cap is not None:
                crossing(result["nominal"], result["fault"], cap, name)
                values[name] = cap
        caps[companion] = values if values else l02_caps()
    return caps


def local_caps():
    random = archive("random-invariants/results.json")
    names = {
        "min-depth": ("negative_depth_m", "outward_overrun"),
        "non-finite-count": ("nonfinite_count", "nan_qx"),
        "volume-drift": ("max_volume_drift", "above_volume_cap"),
    }
    run = random["replay"]
    random_caps = {name: random["candidates"][name]["max"] for name in names}
    require(load("l07-robustesse")["setup"] == random["setup"], "L07 setup changed")
    for name, (field, control) in names.items():
        crossing(run["worst_nominal_draw"][field], run["controls"][control][field], random_caps[name], name)

    building = archive("isolated-building/controls.json")
    building_caps = building["threshold_candidates"]
    for name, cap in building_caps.items():
        faults = [
            control["observed"][name] for control in building["negative_controls"].values()
            if name in control["failed_metrics"]
        ]
        crossing(building["conforming_fixture"][name], max(faults), cap, name)
    return {"l07-robustesse": random_caps, building["case"]: building_caps}


def main():
    caps = corpus_caps() | companion_caps() | local_caps()
    require(len(caps) == 13 and sum(map(len, caps.values())) == 29, "Incomplete invariant inventory")
    for case_id, expected in caps.items():
        case = load(case_id)
        require(case["family"] == "exact-invariant" and case["class"] == "non-negotiable", case_id)
        found = {}
        for metric in case["metric"]:
            threshold, = metric["threshold"]
            kind = tuple(threshold[field] for field in ("basis", "config", "kind"))
            require(kind == ("floating-point", "order1", "max"), f"{case_id}/{metric['name']}")
            found[metric["name"]] = threshold["value"]
        require(found == expected, f"{case_id}: cap differs from evidence")
        require(len(found) == len(case["metric"]), f"{case_id}: duplicate metric")
        for reference in case["reference"].get("files", []):
            actual = hashlib.sha256((ROOT / reference["path"]).read_bytes()).hexdigest()
            require(actual == reference["sha256"], f"{case_id}: reference digest mismatch")
    print(json.dumps({"scope": "archived pre-engine controls", "order1_max": caps}, indent=2, sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError) as exc:
        sys.exit(f"Exact-invariant candidate audit rejected: {exc}")

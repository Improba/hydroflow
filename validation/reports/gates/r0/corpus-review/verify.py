"""Recompute the invariant preview and convergence reductions on the reviewed snapshot."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import sys
import tomllib

REPORT = Path(__file__).resolve().parent
ROOT = REPORT.parents[4]
sys.path.insert(0, str(ROOT / "validation/references/thresholds"))
import apply_thresholds as rules


def require(condition, label):
    if not condition:
        raise ValueError(f"Evidence mismatch for {label}")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(name):
    return json.loads((REPORT / name).read_text())


def invariant(case, recorded, sample, shore, history):
    key = case["id"][:3]
    setup = case["setup"]
    nominal = sample.get("nominal", sample.get("identical_buffers"))
    witnesses = [sample[k] for k in ("altered_state", "one_wet_cell_removed", "omitted_slope",
                                     "one_sign_bit_changed") if k in sample]
    metrics = list(case["metric"])
    extra = "max-depth-initially-dry"
    if key == "a02":
        if extra not in [m["name"] for m in metrics]:
            metrics.append({"name": extra, "unit": "m"})
        require(shore["dry_perimeter_cells"] == 0, "wet perimeter")
        require(shore["dry_block_cells"] + shore["dry_cone_cells"] == sample["dry_cells"], "mask")
        require(shore["candidate_max"] == recorded, "shore thresholds")
        nominal = shore["observed_max"]["unmodified"]
        for fault in ("block", "cone_below_cutoff"):
            observed = shore["observed_max"][fault]
            require([k for k, v in observed.items() if v > recorded[k]] == [extra], fault)
            witnesses.append(observed)
    require(set(recorded) == {m["name"] for m in metrics}, key)
    for metric in metrics:
        name = metric["name"]
        cap = 0.0
        if name not in rules.ZERO_METRICS:
            scale = rules.scale_for(case["id"], setup, metric["unit"])
            cap = rules.pow10_above(10 * setup["steps"] * rules.EPS * scale)
            exact = rules.pow10_above(10 * setup["steps"] * sys.float_info.epsilon * scale)
            require(exact == cap, name)
        if name != extra and key != "l08":
            require(history[case["id"]]["metriques"][name]["seuil"] == cap, name)
        require(recorded[name] == cap and 0 <= nominal[name] <= cap, name)
        require(any(name in fault and fault[name] > cap for fault in witnesses), name)


def convergence(case, entry, sample):
    for metric in case["metric"]:
        name = metric["name"]
        result = sample if name == "order-depth" else sample[name.split("-")[-1]]
        grids = result["grids"]
        require([g["cells"] for g in grids] == metric["grids"] == case["setup"]["cells_along"], name)
        require(all(0 < g["l1_depth"] < math.inf for g in grids), name)
        values = [math.log(a["l1_depth"] / b["l1_depth"]) / math.log(b["cells"] / a["cells"])
                  for a, b in zip(grids, grids[1:])]
        for value, stored in zip(values, result["adjacent_orders"], strict=True):
            require(math.isclose(value, stored, rel_tol=1e-12), name)
        for stored in (entry["order_checks"][name], result["minimum_order"]):
            require(math.isclose(min(values), stored, rel_tol=1e-12), name)
        if name == "order-depth":
            first, last = result["control_equal_first_two_errors"]
            require(first < entry["historical_unapproved_min"] <= min(last, *values), name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT, help="directory with the reviewed inputs")
    snapshot = parser.add_mutually_exclusive_group()
    snapshot.add_argument("--invariants", action="store_true", help="check the six invariant changes alone")
    snapshot.add_argument("--original", action="store_true", help="check the pre-preview snapshot")
    args = parser.parse_args()
    root = args.root.resolve()
    report = read("candidates.json")
    integrated = read("integrated.json")
    require(digest(REPORT / "candidates.json") == integrated["candidate_inventory_sha256"], "inventory")
    changes = {} if args.original else integrated["integrated_digests"]
    if not (args.original or args.invariants):
        changes.update(read("measured.json")["measured_digests"])
    for path, sha in (report["inputs_sha256"] | changes).items():
        source = REPORT / Path(path).name if "r0/corpus-review/" in path else root / path
        require(digest(source) == sha, path)
    auditor = Path(rules.__file__)
    require(digest(auditor) == digest(root / auditor.relative_to(ROOT)), "threshold auditor")
    cases = report["cases"]
    paths = sorted((root / "validation/cases").glob("*/case.toml"))
    require(sorted(cases) == [p.parent.name for p in paths], "inventory")
    controls = read("controls.json")
    oracle = root / "validation/reports/gates/r0/seuils/resultats/oracle-seuils-2.json"
    history = json.loads(oracle.read_text())["cas"]
    for path in paths:
        cid = path.parent.name
        entry = cases[cid]
        expected = changes.get(str(path.relative_to(root)), entry["case_sha256"])
        require(digest(path) == expected, cid)
        case = tomllib.loads(path.read_text())
        require(case["id"] == cid and case["status"] == entry["status"] == "draft", cid)
        if args.original or "order1_max" not in entry:
            require(all("threshold" not in m for m in case["metric"]), cid)
        else:
            require({m["name"] for m in case["metric"]} == set(entry["order1_max"]), cid)
            for metric in case["metric"]:
                threshold, = metric["threshold"]
                require(threshold["config"] == "order1" and threshold["kind"] == "max", cid)
                require(threshold["basis"] == "floating-point", cid)
                require(threshold["value"] == entry["order1_max"][metric["name"]], cid)
        for ref in case["reference"].get("files", []):
            if "manifest" not in ref:
                require(digest(root / ref["path"]) == ref["sha256"], ref["path"])
        if "order1_max" in entry:
            invariant(case, entry["order1_max"], controls[cid[:3]], read("shore.json"), history)
        if "order_checks" in entry:
            convergence(case, entry, controls[cid[:3]])
    print(f"{len(paths)} draft inputs checked. No engine verdict or threshold approval.")


if __name__ == "__main__":
    main()

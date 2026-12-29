"""Reconcile paired cases and signed order-one margins with the archived comparisons."""

import json
from collections import Counter
from pathlib import Path
import tomllib

HERE = Path(__file__).resolve().parent
GATE = HERE.parent
CASES = HERE.parents[4] / "validation/cases"
PILOTS = {"l05", "l06", "m02", "m03", "m04"}


def require(ok, label):
    if not ok:
        raise ValueError(label)


def load(relative):
    return json.loads((GATE / relative).read_text())


def comparisons():
    strips = load("strip-accuracy/results.json")["cases"]
    for key, case in strips.items():
        for name, result in case["metrics"].items():
            oracle = max(row[name] for row in case["oracle_runs"]["nominal"].values())
            external = max(result["external_primary_and_sensitivity"])
            yield key, name, result["cap"], oracle, external
    for run in ("subcritical", "transcritical", "shock", "jump_100"):
        report = load(f"steady-strips/{run}.json")
        for name, row in report["comparison"].items():
            yield report["case"], name, row["limit"], row["oracle"], row["telemac"]
    basins = load("basins/results.json")
    for key in ("short", "planar", "radial"):
        run = basins[key]
        for name, row in run["thresholds"].items():
            require(row["rejected_variants"], name)
            nominal = run["oracle"]["srm"]["metrics"][name]
            yield run["id"], name, row["cap"], nominal, run["telemac"]["metrics"][name]
    slope = load("steep-bed/l03.json")
    external = load("steep-bed/telemac-audusse.json")["results"]
    for cells, cap in zip((50, 100, 200, 400, 800), (7.2e-5, 3.9e-5, 2e-5, 1.1e-5, 5.2e-6), strict=True):
        rows = slope["results"][str(cells)]["variants"]["nominal"]
        oracle = max(max(row["row_l1_depth_m2"]) for row in rows)
        other = max(max(row["row_l1_depth_m2"]) for row in external if row["cells"] == cells)
        yield "l03", f"l1-depth-{cells}", cap, oracle, other


def main():
    cases = {p.parent.name: tomllib.loads(p.read_text()) for p in sorted(CASES.glob("*/case.toml"))}
    active = {k: v for k, v in cases.items() if k[:3] not in PILOTS}
    require({k[:3] for k in active if k.startswith("a")} == {f"a{i:02}" for i in range(1, 13)}, "A series")
    require(all(v["class"] != "non-negotiable" for k, v in cases.items() if k not in active), "pilot")
    pairs = []
    counts = Counter()
    expected = {}
    for key, case in active.items():
        coverage = {"format", "reference", "parameters", "thresholds"}
        require(set(case["verification"]["covers"]) == coverage, key)
        if key.endswith("-invariants"):
            parent = active[key.removesuffix("-invariants")]
            for field in ("setup", "model", "profile", "requires"):
                require(case[field] == parent[field], f"{key} {field}")
            require(case["class"] == "non-negotiable", key)
            pairs.append(key)
        for metric in case["metric"]:
            threshold, = metric["threshold"]
            counts[case["family"]] += 1
            require(threshold["config"] == "order1", key)
            if case["family"] == "error-level":
                expected[key, metric["name"]] = threshold["value"]
    require(len(pairs) == 5, "paired inventory")
    margins = {}
    failures = 0
    for short, metric, cap, oracle, other in comparisons():
        key, = [k for k in active if k.startswith(short) and not k.endswith("-invariants")]
        require(expected.pop((key, metric)) == cap and 0 <= oracle <= cap and 0 <= other, key)
        margins.setdefault(key, {})[metric] = {"limit": cap, "oracle": cap - oracle, "telemac": cap - other}
        failures += int(other > cap)
    require(not expected, str(expected))
    print(json.dumps({"definitions": len(active), "metric_counts": counts, "mandatory_pairs": pairs,
                      "negative_external_margins": failures, "limit_minus_error": margins},
                     indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

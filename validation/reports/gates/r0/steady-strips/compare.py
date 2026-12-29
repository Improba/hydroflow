"""Combine measurements, challenge every proposed limit and verify the case records."""

from decimal import Decimal, ROUND_CEILING
import json
from pathlib import Path
import platform
import sys
import tomllib

import scipy

import steady
from replay import digest, ORACLE
from transfer import cases, analyze


def round_margin(error):
    value = Decimal(str(error)) * Decimal("1.5")
    return float(value.quantize(Decimal(1).scaleb(value.adjusted() - 1), rounding=ROUND_CEILING))


def evaluate(case, own, external):
    result = {}
    hist = json.loads(ORACLE.read_text())["cas"][case["id"]]["metriques"]
    dx = case["setup"]["cell_size_m"]
    for metric in case["metric"]:
        key = metric["name"]

        def maximum(axes):
            return max(max(axes[axis]["errors"][key]) for axis in ("x", "y"))

        oracle = maximum(own["nominal"])
        other = maximum(external)
        cap = hist[key]["seuil"]
        pressure = maximum(own["pressure"])
        stage = maximum(own["stage"]) if "stage" in own else None
        if key == "jump-position":
            assert oracle <= 2 * dx / 3 and cap == dx
            proposal = dx
        else:
            proposal = round_margin(max(oracle, other))
        limit = min(cap, proposal)
        assert oracle <= limit < max(pressure, stage or 0)
        threshold, = metric["threshold"]
        assert threshold["config"] == "order1" and threshold["kind"] == "max"
        assert threshold["value"] == limit and threshold["basis"] == "oracle"
        result[key] = dict(oracle=oracle, telemac=other, pressure=pressure, stage=stage,
                           historical_ceiling=cap, uncapped=proposal, limit=limit,
                           telemac_exceeds=other > limit)
    return result


def compare(path, root, external, old):
    name = path.parent.name
    case = tomllib.loads(path.read_text())
    setup = case["setup"].copy()
    scout = json.loads((root / (name + "-scout.json")).read_text())
    assert setup.get("final_time_s") == scout["end_s"]
    modes = ["nominal", "pressure"]
    if name.endswith("bosse-ressaut"):
        modes.append("stage")
    if name.startswith("a08"):
        modes.append("old")
    own = {mode: {axis: json.loads((root / f"{name}-{mode}-{axis}.json").read_text())
                  for axis in ("x", "y")} for mode in modes}
    if old:
        assert set(old) == {"x", "y"}
        for fail in own["old"].values():
            assert fail["first_failure"][1:3] == ["inlet", "face"] and fail["first_failure"][3] >= 1
    comparison = evaluate(case, own, external)
    for key, row in comparison.items():
        print(name, key, row)
    body = dict(case=name, setup=setup, reference=case["reference"]["files"][0],
                comparison=comparison, scout=scout, oracle=own, telemac=external, telemac_old=old)
    return body


def main(root):
    here = Path(__file__).parent
    files = [Path(m.__file__) for m in (steady.one, steady.two, steady.bump, steady.macdonald)]
    files += [here / n for n in ("steady.py", "compare.py", "transfer.py")]
    files += [here.parent / "equal-grid" / "replay.py", ORACLE]
    info = dict(python=platform.python_version(), numpy=steady.np.__version__, scipy=scipy.__version__,
                sha256={f.name: digest(f) for f in files},
                image="sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7")
    items = {}
    for path, axis, folder, end, old in cases(root):
        p, ref, _, mod = steady.load(path)
        pair = items.setdefault(path, ({}, {}))
        pair[int(old)][axis] = analyze(p, ref, mod, axis, folder, end, old)
    assert len(items) == 4
    for path, (external, old) in items.items():
        result = compare(path, root, external, old)
        output = root / (result["setup"]["reference_case"] + ".json")
        output.write_text(json.dumps(dict(**result, provenance=info), indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))

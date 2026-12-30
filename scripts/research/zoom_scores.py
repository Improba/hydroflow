"""Matched archived outputs and Q7 accuracy and timing decisions. All quantities in SI."""

import hashlib
import json
import re
from copy import deepcopy
from math import fsum, isfinite
from statistics import median

if __package__:
    from . import zoom_reference as exact
else:
    import zoom_reference as exact


BASE = {"depth": 1, "stage": 1, "discharge": 40}
LAYOUT = {"C": [(0, 1)], "F": [(0, 0.25)], "A": [(0, 1), (128, 0.25)], "B": [(0, 1), (160, 0.25)]}
ORDER = "CFABBAFC"*2


def _check(test, reason):
    if not test:
        raise ValueError(reason)


def output_sha256(out):
    """Hash the complete publication, including clock, gauges, peaks and cut roles."""
    data = json.dumps(out, sort_keys=True, separators=(",", ":"), allow_nan=False)
    return hashlib.sha256(data.encode("utf-8") + b"\n").hexdigest()


def _series(values):
    result = list(map(float, values))
    _check(len(result) == len(exact.TIMES) and all(map(isfinite, result)), "incomplete series")
    return result


def _frames(origin, dx, east, frames):
    n = int((east-origin)/dx) * int(8/dx)
    count = 0
    for t, h, u in frames:
        _check(t == count and count in exact.TIMES and len(h) == len(u) == n, "bad frame")
        yield h, u
        count += 1
    _check(count == len(exact.TIMES), "missing frame")


def _sample(x, origin, dx, east, h, u):
    """Integer metre footprints align exactly on both grids. Rows run north to south."""
    n = int(1/dx)
    cols = (east-origin)*n
    start = (x-origin)*n
    _check(int(start) == start and 0 <= start <= cols-n, "footprint outside grid")
    columns = range(int(start), int(start)+n)
    cells = [int(cols)*j+i for j in range(3*n, 4*n) for i in columns]
    depth = fsum(float(h[i]) for i in cells)*dx**2
    indices = (int(cols)*j+i for j in range(8*n) for i in columns)
    flow = fsum(float(h[k])*float(u[k]) for k in indices)*dx**2
    _check(isfinite(depth) and depth >= 0 and isfinite(flow), "invalid observation")
    return {"depth": depth, "stage": depth, "discharge": flow}


def stage(cut, origin, dx, frames, east=208):
    _check(cut in exact.CUTS and dx in (1, 0.25), "stage request")
    return [_sample(cut, origin, dx, east, h, u)["stage"]
            for h, u in _frames(origin, dx, east, frames)]


def _peaks(gauges):
    return {x: {key: {"peak": max(v), "time": v.index(max(v))} for key, v in row.items()}
            for x, row in gauges.items()}


def _sources(name):
    """Key each volume by face position and role so the two sides never collapse."""
    start = LAYOUT[name][-1][0]
    if start == 0:
        return {f"{x}:interior": 0 for x in exact.CUTS}
    return {f"{start}:donor": 0, f"{start}:inlet": 1,
            **{f"{x}:interior": int(x > start) for x in exact.CUTS if x != start}}


def outputs(name, grids):
    """Publish from this request alone. Each grid carries its own cut volumes and frames."""
    layout = [(g["origin"], g["dx"]) for g in grids]
    _check(layout == LAYOUT[name], "wrong source grid")
    gauges = {}
    for i, g in enumerate(grids):
        origin, dx = layout[i]
        end = layout[i+1][0] if i+1 < len(layout) else 448
        here = [x for x in exact.GAUGES if origin <= x < end]
        for x in here:
            gauges[str(x)] = {field: [] for field in BASE}
        for h, u in _frames(origin, dx, 448, g["frames"]):
            for x in here:
                for key, val in _sample(x, origin, dx, 448, h, u).items():
                    gauges[str(x)][key].append(val)
    volumes = {}
    for key, index in _sources(name).items():
        x = int(key.split(":")[0])
        _check(x in grids[index]["volumes"], "missing cut")
        volumes[key] = _series(grids[index]["volumes"][x])
    return {"name": name, "times": list(exact.TIMES), "gauges": gauges,
            "peaks": _peaks(gauges), "volumes": volumes}


def _errors(obs, target, base):
    measured, expected = _series(obs), _series(target)
    scale = fsum(abs(v-base) for v in expected)
    peak_scale = max(expected)-base
    _check(scale > 0 and peak_scale > 0, "zero signal")
    diff = [abs(v-w) for v, w in zip(measured, expected)]
    l1 = fsum(diff)
    peak = abs(max(measured)-max(expected))
    return {"absolute_sum": l1, "max_absolute": max(diff), "history": l1/scale,
            "peak_error": peak, "peak_fraction": peak/peak_scale,
            "target_peak_time": expected.index(max(expected)), "target_peak": max(expected),
            "passed": l1 <= 0.10*scale and peak <= 0.10*peak_scale}


def score(name, out, ref):
    """Score each gauge and both sections, preserving all misses."""
    _check(out["name"] == name and out["times"] == ref["times"] == list(exact.TIMES), "wrong clock")
    _check(out["peaks"] == _peaks(out["gauges"]), "peak differs from published series")
    _check(set(out["volumes"]) == set(_sources(name)), "missing or unexpected cut")
    gauges, volumes = {}, {}
    for x in map(str, exact.GAUGES):
        measured = out["gauges"][x]
        _check(measured["depth"] == measured["stage"], "stage differs from depth over flat bed")
        gauges[x] = {key: _errors(measured[key], ref["gauges"][x][key], base)
                     for key, base in BASE.items()}
    for key, series in out["volumes"].items():
        target = ref["volumes"][key.split(":")[0]]
        diff = [abs(a-b) for a, b in zip(_series(series), _series(target))]
        dose = ref["dose"]
        _check(isfinite(dose) and dose > 0, "invalid dose")
        volumes[key] = {"max_m3": max(diff), "end_m3": diff[-1],
                        "max_fraction": max(diff)/dose, "end_fraction": diff[-1]/dose,
                        "passed": max(diff) <= 0.10*dose and diff[-1] <= 0.01*dose}
    passed = all(e["passed"] for row in gauges.values() for e in row.values())
    error = fsum(gauges[str(x)]["depth"]["history"] for x in exact.GAUGES[1:])/3
    return {"gauges": gauges, "volumes": volumes, "E": error, "output_sha256": output_sha256(out),
            "passed": passed and all(v["passed"] for v in volumes.values())}


def _fine_comparison(zoom, fine):
    # Report absolute differences. Only the analytical comparison determines accuracy.
    def gap(a, b):
        return max(abs(v-w) for v, w in zip(a, b, strict=True))
    gauges = {x: {k: {"max_absolute": gap(v, fine["gauges"][x][k]),
                      "peak_error": abs(max(v)-fine["peaks"][x][k]["peak"])}
                  for k, v in row.items()} for x, row in zoom["gauges"].items()}
    volumes = {key: gap(v, fine["volumes"][key.split(":")[0]+":interior"])
               for key, v in zoom["volumes"].items()}
    return {"gauges": gauges, "max_volume_gap_m3": volumes}


def compare(outputs_by_name, ref):
    result = {name: score(name, outputs_by_name[name], ref) for name in LAYOUT}
    minimum = max(0.01, 0.20*result["C"]["E"])
    for name in ("A", "B"):
        gain = result["C"]["E"] - result[name]["E"]
        result[name].update(gain=gain, required_gain=minimum, improved=gain >= minimum,
                            versus_F=_fine_comparison(outputs_by_name[name], outputs_by_name["F"]))
    return result


def _timings(rows):
    _check("".join(row["name"] for row in rows) == ORDER and len(rows) == 16, "timing order")
    seen, previous = set(), 0
    times = {key: [] for key in LAYOUT}
    for row in rows:
        key, start, end = row["name"], row["start"], row["published"]
        _check(type(start) == type(end) == int and previous <= start < end, "request clock")
        _check(end-start <= 300*10**9, "request deadline")
        _check(len(row["runs"]) == len(LAYOUT[key]), "missing timed archive")
        cursor = start
        for run in row["runs"]:
            _check(run["id"] and run["id"] not in seen, "reused archive")
            seen.add(run["id"])
            _check(cursor <= run["start"] < run["published"] <= end, "unpaid solve or archive")
            cursor = run["published"]
        _check(cursor < end, "missing final publication")
        times[key].append((end-start)/1e9)
        previous = end
    return times


def decision(rows, comparisons, controls_ok):
    """Consume ordered request intervals in monotonic ns, including publication."""
    times = _timings(rows)
    for i, row in enumerate(rows):
        digest = comparisons[row["name"]].get("output_sha256")
        _check(isinstance(digest, str) and re.fullmatch("[0-9a-f]{64}", digest)
               and row.get("output_sha256") == digest, f"unscored publication at request {i+1}")
    medians = {n: median(t) for n, t in times.items()}
    valid = {n: all(r["valid"] is True for r in rows if r["name"] == n) for n in LAYOUT}
    qualified = [n for n in ("C", "F") if valid[n] and comparisons[n]["passed"]]
    baseline = min(qualified, key=medians.get, default=None)
    evidence = all(valid.values()) and controls_ok is True and baseline is not None
    tests = {}
    for n in ("A", "B"):
        timing = {}
        for uniform in ("C", "F"):
            ratios = [a/b for a, b in zip(times[n], times[uniform])]
            centre = median(ratios)
            mad = median(abs(v-centre) for v in ratios)
            timing[uniform] = {"ratios": ratios, "median": centre, "mad": mad,
                               "passed": centre <= 0.80 and max(ratios) < 1 and mad <= 0.05}
        accuracy = comparisons[n]["passed"] and comparisons[n]["improved"]
        tests[n] = {"timing": timing, "accurate_and_improved": accuracy,
                    "passed": evidence and accuracy and timing[baseline]["passed"]}
    return {"passed": all(test["passed"] for test in tests.values()), "baseline": baseline,
            "controls_ok": controls_ok, "valid": valid, "times_s": times, "median_s": medians,
            "placements": tests}


def _fixtures(ref):
    """Exact fixture for each publication. A scale error in C provides a positive gain."""
    result = {}
    for n in LAYOUT:
        gauges = deepcopy(ref["gauges"])
        if n == "C":
            for row in gauges.values():
                for field, series in row.items():
                    row[field] = [v + 0.05*(v-BASE[field]) for v in series]
        result[n] = {"name": n, "times": list(exact.TIMES), "gauges": gauges, "peaks": _peaks(gauges),
                     "volumes": {k: list(ref["volumes"][k.split(":")[0]]) for k in _sources(n)}}
    rows = []
    for i, n in enumerate(ORDER):
        start = i*1000
        runs = [{"id": f"{i}-{j}", "start": start+10+20*j, "published": start+25+20*j}
                for j in range(len(LAYOUT[n]))]
        rows.append({"name": n, "start": start, "published": start+(100 if n in "CF" else 60),
                     "runs": runs, "valid": True, "output_sha256": output_sha256(result[n])})
    return result, rows


def controls(ref):
    """Exercise all scoring and timing refusals before using candidate measurements."""
    examples, rows = _fixtures(ref)
    checks = {}

    def reject(key, fn, reason):
        try:
            fn()
        except ValueError as exc:
            _check(reason in str(exc), f"unexpected failure for {key}: {exc}")
            checks[key] = str(exc)
        else:
            raise ValueError(f"{key} escaped rejection")

    for cut in exact.CUTS:
        s = exact.wall()["speed"]
        for dx in (1, 0.25):
            reject(f"shifted_front_{cut}_{dx}", lambda: exact.arrival(cut, dx, (216-cut)/s, .01),
                   "mistimed reflection")
    reject("wrong_grid", lambda: outputs("F", [{"origin": 0, "dx": 1}]), "wrong source grid")
    reject("missing_frame", lambda: list(_frames(0, 1, 448, [])), "missing frame")
    bad = deepcopy(examples["A"])
    del bad["volumes"]["160:interior"]
    reject("missing_section", lambda: score("A", bad, ref), "missing or unexpected cut")
    bad = deepcopy(examples["A"])
    bad["peaks"]["224"]["depth"]["peak"] += 1
    reject("altered_publication", lambda: score("A", bad, ref), "peak differs")
    for key, edit, reason in (
        ("reused_donor", {"id": rows[0]["runs"][0]["id"]}, "reused archive"),
        ("omitted_publication", {"published": rows[2]["published"]+1}, "unpaid solve or archive"),
    ):
        changed = deepcopy(rows)
        changed[2]["runs"][0].update(edit)
        reject(key, lambda: _timings(changed), reason)
    changed = deepcopy(rows)
    changed[2]["start"] = changed[2]["runs"][1]["start"]
    reject("omitted_donor_time", lambda: _timings(changed), "unpaid solve or archive")
    changed = deepcopy(rows)
    changed[2]["runs"].pop(0)
    reject("missing_donor", lambda: _timings(changed), "missing timed archive")
    changed = deepcopy(rows)
    changed[2]["published"] = changed[2]["runs"][-1]["published"]
    reject("unpaid_outputs", lambda: _timings(changed), "missing final publication")

    shifted = deepcopy(ref)
    v = shifted["gauges"]["288"]["depth"]
    shifted["gauges"]["288"]["depth"] = v[1:] + v[:1]
    measured = score("A", examples["A"], shifted)
    checks["shifted_reference"] = measured["gauges"]["288"]["depth"]["history"] > 0.10
    for index in (12, -1):
        changed = deepcopy(examples["B"])
        changed["volumes"]["160:inlet"][index] += (.02 if index == -1 else .11)*ref["dose"]
        checks[f"dose_{index}"] = not score("B", changed, ref)["passed"]
    for key in ("coarse_copy", "inaccurate_fast"):
        changed = deepcopy(examples)
        if key == "coarse_copy":
            changed["A"]["gauges"] = changed["C"]["gauges"]
        else:
            v = changed["A"]["gauges"]["352"]["discharge"]
            v[v.index(max(v))] += .2*(max(v)-40)
        changed["A"]["peaks"] = _peaks(changed["A"]["gauges"])
        comparisons = compare(changed, ref)
        a = comparisons["A"]
        targeted = (a["passed"] and not a["improved"] if key == "coarse_copy"
                    else a["gauges"]["352"]["discharge"]["peak_fraction"] > .1)
        replay = deepcopy(rows)
        for row in replay:
            row["output_sha256"] = output_sha256(changed[row["name"]])
        checks[key] = targeted and not decision(replay, comparisons, True)["placements"]["A"]["passed"]
    comparisons = compare(examples, ref)
    changed = deepcopy(rows)
    alternate = deepcopy(examples["A"])
    alternate["volumes"]["128:inlet"][12] += 0.11*ref["dose"]
    changed[10]["output_sha256"] = output_sha256(alternate)
    reject("unscored_repetition", lambda: decision(changed, comparisons, True),
           "unscored publication at request 11")
    noisy = deepcopy(rows)
    for i in (2, 10):
        noisy[i]["published"] += 20
    checks["noisy_pairs"] = not decision(noisy, comparisons, True)["passed"]
    _check(all(checks.values()) and decision(rows, comparisons, True)["passed"], "control failed")
    return {"passed": True, "rejections": checks}

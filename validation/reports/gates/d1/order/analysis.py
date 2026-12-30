"""Reduce frozen order-trial archives using only the Python standard library."""

from bisect import bisect_right
from math import fsum, isclose, isfinite, log2
from statistics import median
from struct import pack

from inputs import A12, FIELDS, L10, checked, digest, encode, require, run_id

GRIDS = {"a12": (200, 400, 800), "l10": (16, 32, 64)}
METRICS = {
    "a12": ("order-depth",),
    "l10": ("order-depth", "order-discharge-x", "order-discharge-y"),
}
LIMITS = {"first": 0.8, "second": 1.8}
FINE, COARSE, REFERENCE = (run_id(method, "cordoba", f"channel-{n}")
                           for method, n in [("first", 996), ("second", 332), ("first", 1992)])


def keys(short, method, n):
    axes = ("x", "y") if short == "a12" else ("square",)
    return [run_id(method, short, f"{axis}-{n}") for axis in axes]


def unique(items, label):
    result = {row["id"]: row for row in items}
    require(len(result) == len(items), f"duplicate {label}")
    return result


def check_plan(batch):
    configs = unique(batch["runs"], "configuration or orientation")
    expected = {}
    for short, grids in GRIDS.items():
        for method in LIMITS:
            for n in grids:
                for name in keys(short, method, n):
                    shape = ((n, 4) if "-x-" in name else (4, n)) if short == "a12" else (n, n)
                    expected[name] = (method, shape)
    expected.update({FINE: ("first", (996, 27)), COARSE: ("second", (332, 9)),
                     REFERENCE: ("first", (1992, 54))})
    require(configs.keys() == expected.keys(), "missing or unexpected configuration or orientation")
    for name, cfg in configs.items():
        s = cfg["study"]
        require((cfg["method"], (s["nx"], s["ny"])) == expected[name], f"wrong configuration for {name}")
    pairs = []
    for short, (a, b, c) in GRIDS.items():
        for n, m in [(b, a), (c, b), (a, c)]:
            pairs.extend(map(list, zip(keys(short, "first", n), keys(short, "second", m), strict=True)))
    require(batch["timing_pairs"] == pairs + [[FINE, COARSE]]
            and batch["untimed"] == [REFERENCE] and batch["repeats"] == 5, "wrong timing schedule")
    return configs


def positive(x):
    return isfinite(x) and x > 0


def volume_guard(cells, steps, initial, end, ledger):
    net = ledger["inflow_m3"] - ledger["outflow_m3"]
    residual = fsum((end, -initial, -net))
    bound = 32 * 2**-52 * (cells + 2 * steps + 1) * (initial + abs(net))
    require(positive(initial) and positive(end) and positive(bound) and abs(residual) <= bound,
            f"volume balance {residual:.8g} m3 exceeds {bound:.8g} m3")
    return {"initial_m3": initial, "final_m3": end, "net_inflow_m3": net,
            "signed_residual_m3": residual, "bound_m3": bound, "boundary": ledger}


def check_clock(history, target, cutoff, method):
    previous = 0.0
    require(len(history) >= 2 and history[-1]["time_s"] == target, "wrong final time or missing steps")
    for i, row in enumerate(history):
        time = row["time_s"]
        stages = 0 if i == 0 else (1 if method == "first" else 2)
        retry_limit = 0 if i == 0 or method == "first" else 8
        require(row["step"] == i and isfinite(time) and (time > previous if i else time == 0.0)
                and row["dt_s"] == time - previous, f"inconsistent clock at step {i}")
        require(isfinite(row["min_depth_m"]) and row["min_depth_m"] > cutoff, f"inactive depth at step {i}")
        require(row["accepted_stages"] == stages and 0 <= row["retries"] <= retry_limit,
                f"invalid stage counts at step {i}")
        require(positive(row["volume_m3"]) and isfinite(row["volume_residual_m3"]),
                f"invalid volume history at step {i}")
        require(all(isfinite(row["boundary"][key]) and row["boundary"][key] >= 0
                    for key in ("inflow_m3", "outflow_m3", "backflow_m3")), f"invalid ledger at step {i}")
        previous = time


def verify_run(cfg, result):
    label = cfg["id"]
    s = cfg["study"]
    method = cfg["method"]
    require(method == result["method"], f"wrong method for {label}")
    require(result["error"] is None, result["error"])
    history, fields = result["steps"], result["final_fields"]
    check_clock(history, s["stop"]["time"], s["dry_depth"], method)
    n = s["nx"] * s["ny"]
    for k in FIELDS:
        require(len(fields[k]) == n and all(map(isfinite, fields[k])), f"invalid final {k}")
    require(min(fields["h"]) > s["dry_depth"], "inactive final cell")
    area = s["dx"] * s["dy"]
    initial = fsum(s["h"]) * area
    final = fsum(fields["h"]) * area
    require(isclose(initial, history[0]["volume_m3"], rel_tol=8e-16)
            and isclose(final, history[-1]["volume_m3"], rel_tol=8e-16), "invalid endpoint volumes")
    ledger = volume_guard(n, history[-1]["step"], initial, final, history[-1]["boundary"])
    fields_bytes = b"".join(pack(f"<{n}d", *fields[k]) for k in FIELDS)
    dt = [row["dt_s"] for row in history[1:]]
    return {"steps": history[-1]["step"], "time_s": history[-1]["time_s"], "minimum_dt_s": min(dt),
            "median_dt_s": median(dt), "accepted_stages": sum(row["accepted_stages"] for row in history),
            "retries": sum(row["retries"] for row in history), "final_fields_sha256": digest(fields_bytes),
            "minimum_depth_m": min(row["min_depth_m"] for row in history), "volume": ledger,
            "kernel_ns": None, "median_kernel_ns": None}


def verify_timing(result, repeats, position):
    times = result["timings"]
    require(len(times) == repeats, "timing sample count differs from the schedule")
    durations = []
    for i, timing in enumerate(times):
        require(timing["error"] is None, timing["error"])
        require(timing["repeat"] == i and timing["position_in_pair"] == (i + position) % 2
                and type(timing["kernel_ns"]) is int and timing["kernel_ns"] > 0,
                "invalid timing sample or paired execution order")
        durations.append(timing["kernel_ns"])
    return durations


def wave_error(study, h, exact):
    nx, ny, dx = study["nx"], study["ny"], study["dx"]
    if nx > ny:
        rows = [h[j * nx:(j + 1) * nx] for j in range(ny)]
    else:
        rows = [h[i::nx] for i in range(nx)]
    return max(fsum(abs(a - b) * dx for a, b in zip(row, exact, strict=True)) for row in rows)


def orders(errors, method):
    require(len(errors) == 3 and all(map(positive, errors)), "invalid zero or nonfinite analytical error")
    slopes = [log2(a / b) for a, b in zip(errors, errors[1:])]
    return {"errors": errors, "slopes": slopes, "threshold": LIMITS[method],
            "passed": all(p >= LIMITS[method] for p in slopes)}


def paired(first, second):
    require(positive(first) and positive(second), "invalid comparison operand")
    return {"first": first, "second": second, "ratio_second_over_first": second / first,
            "passed": second <= first}


def analytical(short, method, n, configs, outputs, metadata):
    names = keys(short, method, n)
    if short == "a12":
        exact = metadata["wave"][str(n)]["depth"]
        value = max(wave_error(configs[name]["study"], outputs[name]["final_fields"]["h"], exact)
                    for name in names)
        return [value]
    name, = names
    s, fields = configs[name]["study"], outputs[name]["final_fields"]
    return [fsum(abs(a - b) * s["dx"] * s["dy"] for a, b in zip(s[k], fields[k], strict=True))
            for k in FIELDS]


def group_cost(names, records):
    repeats = [records.get(name, {}).get("kernel_ns") for name in names]
    return median(map(sum, zip(*repeats, strict=True))) if all(repeats) else None


def timing_comparison(first, second, records):
    a, b = group_cost(first, records), group_cost(second, records)
    return paired(a, b) if a is not None and b is not None else None


def bed_metrics(study, lab):
    n, dx = study["nx"], study["dx"]
    centers = [lab["x_in_m"] + (i + 0.5) * dx for i in range(n)]
    gaps = []
    stations = lab["bed_stations"]
    require([row["row"] for row in stations] == list(range(4, 178)) and lab["outlet_row"] == 178,
            "Córdoba bed support differs from the protocol")
    for row in stations:
        x = row["x_m"]
        j = bisect_right(centers, x) - 1
        require(0 <= j < n - 1, f"unbracketed bed station {row['row']}")
        left, right = study["bed"][j:j + 2]
        interp = left + (right - left) * (x - centers[j]) / (centers[j + 1] - centers[j])
        gap = interp - row["bed_m"]
        gaps.append({"row": row["row"], "x_m": x, "model_bed_m": interp,
                     "observed_bed_m": row["bed_m"], "signed_difference_m": gap})
    return {"max_abs_m": max(abs(row["signed_difference_m"]) for row in gaps),
            "mean_abs_m": fsum(abs(row["signed_difference_m"]) for row in gaps) / len(gaps), "stations": gaps}


def restrict(field, study, ratio):
    nx, ny = study["nx"], study["ny"]
    require(nx % ratio == 0 and ny % ratio == 0, "incompatible restriction grid")
    if ratio == 1:
        return field
    return [fsum(field[(j + dy) * nx + i + dx] for dy in range(ratio) for dx in range(ratio)) / ratio**2
            for j in range(0, ny, ratio) for i in range(0, nx, ratio)]


def field_gap(left, right, configs, outputs):
    (a, ar), (b, br) = left, right
    aa, bb = configs[a]["study"], configs[b]["study"]
    require(aa["nx"] // ar == bb["nx"] // br and aa["ny"] // ar == bb["ny"] // br,
            "restriction supports differ")
    result = {"nx": aa["nx"] // ar, "ny": aa["ny"] // ar, "first_run": a, "second_run": b}
    for k in FIELDS:
        x = restrict(outputs[a]["final_fields"][k], aa, ar)
        y = restrict(outputs[b]["final_fields"][k], bb, br)
        result[k] = max(abs(p - q) for p, q in zip(x, y, strict=True))
    return result


def known_score(score):
    require(score is None, "fabricated steady stage score for Córdoba startup")
    return score


def reduce(batch, metadata, raw):
    configs = check_plan(batch)
    require(raw["threads"] == 1 and raw["schema_version"] == 1, "unexpected timing environment")
    require(raw["timing_pairs"] == batch["timing_pairs"] and raw["untimed"] == batch["untimed"],
            "the driver used a different timing schedule")
    outputs = unique(raw["runs"], "output ID")
    require(configs.keys() == outputs.keys(), "missing or unexpected driver results")
    problems, failures, records = [], [], {}
    positions = {name: index for group in batch["timing_pairs"] for index, name in enumerate(group)}
    for name, cfg in configs.items():
        try:
            records[name] = verify_run(cfg, outputs[name])
        except (ValueError, KeyError, TypeError) as error:
            problems.append(f"{name}: {error}")
            continue
        try:
            repeats = 0 if name in batch["untimed"] else batch["repeats"]
            timings = verify_timing(outputs[name], repeats, positions.get(name, 0))
            records[name]["kernel_ns"] = timings
            records[name]["median_kernel_ns"] = median(timings) if timings else None
        except (ValueError, KeyError, TypeError) as error:
            problems.append(f"{name}: {error}")
    observed, series, comparisons = {}, {}, []
    for short, grids in GRIDS.items():
        case_id = {"a12": A12, "l10": L10}[short]
        archived = metadata["baseline"][case_id]
        for run in archived["runs"]:
            name = run_id("first", short, run["run_id"])
            if name in records and (records[name]["steps"] != run["steps"]
                                    or records[name]["time_s"] != run["elapsed_s"]):
                problems.append(f"{name}: step count or final time differs from archived D1")
        archived_metrics = {row["name"]: row["errors"] for row in archived["metrics"]}
        series[short] = {}
        for method in LIMITS:
            for n in grids:
                if all(name in records for name in keys(short, method, n)):
                    errors = analytical(short, method, n, configs, outputs, metadata)
                    for metric, value in zip(METRICS[short], errors, strict=True):
                        key = (short, method, n, metric)
                        if positive(value):
                            observed[key] = value
                        else:
                            problems.append(f"{key}: nonpositive or nonfinite analytical error")
            series[short][method] = {}
            for metric in METRICS[short]:
                errors = [observed.get((short, method, n, metric)) for n in grids]
                if method == "first":
                    baseline_gaps = [None if a is None else abs(a - b) / b
                                     for a, b in zip(errors, archived_metrics[metric], strict=True)]
                    if any(gap is not None and gap > 1e-10 for gap in baseline_gaps):
                        problems.append(f"{short} {metric}: O1 errors differ from archived D1")
                else:
                    baseline_gaps = None
                if all(value is not None for value in errors):
                    row = orders(errors, method)
                else:
                    slopes = [log2(a / b) if a is not None and b is not None else None
                              for a, b in zip(errors, errors[1:])]
                    failed = any(p is not None and p < LIMITS[method] for p in slopes)
                    row = {"errors": errors, "slopes": slopes, "threshold": LIMITS[method],
                           "passed": False if failed else None}
                row["relative_gap_from_d1"] = baseline_gaps
                series[short][method][metric] = row
                if row["passed"] is False:
                    failures.append(f"{short} {method} {metric}: adjacent slope below {LIMITS[method]}")
        for coarse, fine in zip(grids, grids[1:]):
            first, second = keys(short, "first", fine), keys(short, "second", coarse)
            row = {"case": short, "fine": fine, "coarse": coarse, "errors": {},
                   "cost": timing_comparison(first, second, records)}
            for metric in METRICS[short]:
                a = observed.get((short, "first", fine, metric))
                b = observed.get((short, "second", coarse, metric))
                row["errors"][metric] = paired(a, b) if a is not None and b is not None else None
            comparisons.append(row)
    cost = timing_comparison([FINE], [COARSE], records)
    comparisons.append({"case": "cordoba", "fine": 996, "coarse": 332, "errors": {}, "cost": cost})
    improved = False
    for row in comparisons:
        label = f"{row['case']} {row['fine']} to {row['coarse']}"
        if row["cost"] is not None and not row["cost"]["passed"]:
            failures.append(f"{label}: O2 slower than O1")
        for metric, result in row["errors"].items():
            if result is None:
                continue
            if not result["passed"]:
                failures.append(f"{label} {metric}: O2 error greater than O1")
            improved |= result["second"] < result["first"]
    if not improved:
        failures.append("No strictly improved analytical error")
    lab_gaps = {}
    for label, left, right in [
        ("fine_o1_vs_reference", (FINE, 1), (REFERENCE, 2)),
        ("coarse_o2_vs_reference", (COARSE, 1), (REFERENCE, 6)),
        ("restricted_o1_vs_reference", (FINE, 3), (REFERENCE, 6)),
        ("coarse_o2_vs_restricted_o1", (COARSE, 1), (FINE, 3)),
    ]:
        lab_gaps[label] = (field_gap(left, right, configs, outputs)
                           if {left[0], right[0]} <= records.keys() else None)
    lab = {"steady_stage_score": known_score(None), "completion": {name: name in records for name in
           (FINE, COARSE, REFERENCE)}, "field_gaps": lab_gaps,
           "bed_representation": {name: bed_metrics(configs[name]["study"], metadata["lab"])
                                  for name in (FINE, COARSE, REFERENCE)}}
    verdict = "inconclusive" if problems else "unfavourable" if failures else "favourable"
    return {"verdict": verdict, "problems": problems, "failures": failures, "runs": records,
            "series": series, "comparisons": comparisons, "cordoba_startup": lab}


def controls(batch):
    archive = encode(batch)
    expected = digest(archive)
    wrong_initial = dict(batch)
    head, *rest = batch["runs"]
    s = head["study"]
    wrong_initial["runs"] = [dict(head, study=dict(s, h=[1.125, *s["h"][1:]])), *rest]
    wrong_orientation = list(batch["runs"])
    duplicate = wrong_orientation[:-1] + [wrong_orientation[0]]
    tests = {
        "invalid-digest": lambda: checked(archive, "0" * 64, "fixture"),
        "missing-orientation": lambda: check_plan(dict(batch, runs=wrong_orientation[2:])),
        "duplicate-orientation": lambda: check_plan(dict(batch, runs=duplicate)),
        "altered-initial-datum": lambda: checked(encode(wrong_initial), expected, "fixture"),
        "wrong-final-time": lambda: check_clock([{}, {"time_s": 0.5}], 1.0, 1e-6, "first"),
        "false-volume-balance": lambda: volume_guard(200, 15, 5.0, 6.0,
                                                      {"inflow_m3": 0.0, "outflow_m3": 1.0}),
        "zero-error": lambda: orders([1.0, 0.1, 0.0], "second"),
        "nonfinite-error": lambda: orders([1.0, float("inf"), 0.01], "second"),
        "fabricated-steady-stage-score": lambda: known_score(0.0002),
    }
    outcomes = {}
    for name, test in tests.items():
        try:
            test()
        except ValueError as error:
            outcomes[name] = str(error)
        else:
            raise ValueError(f"adverse control did not reject {name}")
    require(not orders([4.0, 2.0, 1.0], "second")["passed"], "O2 accepted first-order convergence")
    require(orders([16.0, 4.0, 1.0], "second")["passed"] and not paired(2.0, 4.0)["passed"],
            "cross-error control failed")
    require(not paired(100, 101)["passed"], "timing control accepted a slower method")
    outcomes.update({"o1-slope-as-o2": "rejected", "worse-error-with-valid-slope": "rejected",
                     "slower-prototype": "rejected"})
    return outcomes

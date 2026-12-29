"""Reproduce the Córdoba stage target and challenge the reduction without an engine."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import sys
import tomllib
import zipfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
sys.path.insert(0, str(HERE.parent / "steady-profiles"))
from inspect_profiles import DISCHARGES, bed, read_rows


def require(condition, note):
    if not condition:
        raise ValueError(note)


def score(runs):
    require(len(runs) == 8, "Missing run")
    errors = []
    for expected, observed in runs:
        require(len(expected) == len(observed) == 21, "Missing station")
        for a, b in zip(expected, observed):
            require(math.isfinite(a) and math.isfinite(b), "Nonfinite input")
            errors.append(abs(a - b))
    return max(errors)


def case_info():
    case = tomllib.loads((ROOT / "validation/cases/m01-ressauts-obstacle/case.toml").read_text())
    reference = case["reference"]["files"]
    manifest = tomllib.loads((ROOT / "data/manifest.toml").read_text())
    source, = (r for r in reference if "manifest" in r)
    dataset, = (r for r in manifest["dataset"] if r["id"] == source["manifest"])
    data, = (f for f in dataset["file"] if f["path"] == source["path"])
    metric, = case["metric"]
    threshold, = metric["threshold"]
    return case["setup"], data, threshold["value"]


def run(cache):
    s, data, cap = case_info()
    require(cap == 0.0002 and tuple(s["inflows_m3_s"]) == DISCHARGES, "Unexpected target or flow")
    path = cache / data["path"]
    require(hashlib.sha256(path.read_bytes()).hexdigest() == data["sha256"], "Wrong workbook")
    dx, width = s["cell_size_m"], s["channel_width_m"]
    require(dx * s["rows_across"] == width or math.isclose(dx * s["rows_across"], width), "Width")
    result = []
    pairs = []
    with zipfile.ZipFile(path) as workbook:
        for i, flow in enumerate(DISCHARGES, 1):
            rows = read_rows(workbook, i)
            outlet_row, end = rows[-1]
            x_out = end["M"]
            x_in = x_out - s["cells_along"] * dx
            require(0 < x_in < dx / 2, "Unexpected inlet location")
            obs = [(k, r) for k, r in rows if r["M"] < s["window_upper_x_m"]]
            require(len(obs) == 21 and all(k != outlet_row for k, r in obs), "Station assignment")
            targets = [r["N"] for k, r in obs]
            pairs.append((targets, targets.copy()))
            coords = [r["M"] for k, r in obs]
            angles = []
            for x, y, a, b in zip(coords, coords[1:], targets, targets[1:]):
                require(x_in + dx / 2 <= x < y <= x_out - dx / 2, "Unbracketed station")
                angles.append(math.degrees(math.atan(abs(a - b) / (y - x))))
            require(max(angles) < 10, "Unsupported slope")
            q, g = flow / width, s["gravity_m_s2"]
            critical = (q * q / g) ** (1 / 3)
            stage = max(end["N"], bed(s["obstacle_crest_x_m"]) + 1.5 * critical)
            shift = s["initial_transition_x_m"]

            def initial(x):
                top = stage + max(0, x - shift) * (end["N"] - stage) / (x_out - shift)
                return top - bed(x)

            depths = [initial(x_in + (j + 0.5) * dx) for j in range(s["cells_along"])]
            require(min(depths) > s["dry_depth_threshold_m"], "Dry start")
            h = end["N"] - bed(x_out)
            last = depths[-1]
            u = q / last + 2 * math.sqrt(g) * (math.sqrt(last) - math.sqrt(h))
            # The inflow already has its prescribed discharge, so the trace equals the cell state.
            froude = max(abs(u) / math.sqrt(g * h),
                         *(q / math.sqrt(g * d**3) for d in (depths[0], last)))
            require(froude < 1, "Initial trace outside prescribed regime")
            result.append(dict(run=i, stations=len(obs), outlet_row=outlet_row, outlet_stage_m=end["N"],
                               inlet_x_m=x_in, maximum_secant_deg=max(angles),
                               minimum_start_depth_m=min(depths),
                               maximum_initial_boundary_froude=froude))
    require(score(pairs) == 0, "Identity")
    pairs[-1][1][-1] += 2 * cap
    fault = score(pairs)
    require(fault > cap, "Missed a two-target offset at the last station")
    pairs[-1][1][-1] = math.nan
    for damaged in (pairs[:-1], pairs):
        try:
            score(damaged)
        except ValueError:
            continue
        raise RuntimeError("Incomplete observation accepted")
    return dict(workbook=data["sha256"], target_m=cap, offset_score_m=fault, missing_run_rejected=True,
                nonfinite_rejected=True, experiments=result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    print(json.dumps(run(parser.parse_args().cache), indent=2, allow_nan=False))

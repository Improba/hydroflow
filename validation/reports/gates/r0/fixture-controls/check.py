"""Replay the public synthetic bridge controls using only the standard library."""

import json
from copy import deepcopy
from decimal import ROUND_HALF_UP, Decimal
from pathlib import Path


class FixtureError(ValueError):
    """The records cannot support a numerical comparison."""


def covers(rectangle, point):
    west, south, east, north = rectangle
    x, y = point
    return west <= x <= east and south <= y <= north


def bridge_peak(fixture, label):
    run = fixture[label]
    if run["state"] != "completed" or run["quality"] != "passed":
        raise FixtureError(f"{label}: inadmissible run")
    probe = fixture["probe"]
    if run["probe"] != probe or run["unit"] != "m":
        raise FixtureError(f"{label}: incompatible probe or unit")

    mask = run.get("mask")
    if (
        mask is None
        or mask["run_id"] != run["id"]
        or mask["crs"] != probe["crs"]
        or mask["period_s"] != fixture["period_s"]
        or not covers(mask["coverage"], probe["xy"])
    ):
        raise FixtureError(f"{label}: unverified mask")
    if any(covers(rectangle, probe["xy"]) for rectangle in mask["excluded"]):
        raise FixtureError(f"{label}: excluded probe")

    times, depths = zip(*run["series"]) if run["series"] else ((), ())
    if (
        list(times) != fixture["sampling_s"]
        or len(times) < 2
        or (times[0], times[-1]) != tuple(fixture["period_s"])
        or any(earlier >= later for earlier, later in zip(times, times[1:]))
        or any(not Decimal(depth).is_finite() for depth in depths)
    ):
        raise FixtureError(f"{label}: invalid series")
    return max(Decimal(depth) for depth in depths)


def centimetres(value):
    return value.quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)


def compare(fixture):
    original_inputs = fixture["original"]["inputs"]
    copy_inputs = fixture["copy"]["inputs"]
    changed = {
        key for key in original_inputs.keys() | copy_inputs.keys()
        if original_inputs.get(key) != copy_inputs.get(key)
    }
    if changed != {"incoming_flow"}:
        raise FixtureError("physical changes must be incoming_flow only")
    if [original_inputs["incoming_flow"], copy_inputs["incoming_flow"]] != fixture["expected_inflows"]:
        raise FixtureError("inflows differ from fixture")

    original_peak = bridge_peak(fixture, "original")
    copy_peak = bridge_peak(fixture, "copy")
    original_rounded, copy_rounded = centimetres(original_peak), centimetres(copy_peak)
    if original_rounded == copy_rounded:
        raise FixtureError("no unique rounded winner")
    return {
        "original_peak_m": str(original_rounded),
        "copy_peak_m": str(copy_rounded),
        "delta_m": str(centimetres(copy_peak - original_peak)),
        "worse": "original" if original_rounded > copy_rounded else "copy",
    }


def main():
    path = Path(__file__).with_name("fixtures.json")
    controls = json.loads(path.read_text(encoding="utf-8"), parse_float=Decimal)
    result = compare(controls["valid"])
    if result != controls["expected"]:
        raise SystemExit(f"Unexpected comparison: {result}")
    print(f"Admissible pair: {json.dumps(result)}")

    for control in controls["invalid"]:
        fixture = deepcopy(controls["valid"])
        target = fixture
        for key in control["field"][:-1]:
            target = target[key]
        target[control["field"][-1]] = control["value"]
        try:
            result = compare(fixture)
        except FixtureError as error:
            if str(error) != control["expected"]:
                raise SystemExit(f"{control['name']}: unexpected rejection: {error}") from error
            print(f"{control['name']}: {error}")
        else:
            raise SystemExit(f"{control['name']}: unexpectedly admitted: {result}")


if __name__ == "__main__":
    main()

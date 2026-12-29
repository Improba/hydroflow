#!/usr/bin/env python3
"""Check exact budgets and exercise the L09 metrics with synthetic snapshots."""

import hashlib
import json
import math
import sys
import tomllib
from decimal import Decimal, localcontext
from fractions import Fraction
from pathlib import Path


HERE = Path(__file__).resolve().parent
CASE = HERE.parents[3] / "cases" / "l09-batiment-isole" / "case.toml"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def next_decade(value):
    return float(10 ** math.ceil(math.log10(value)))


def fixture_reference(setup):
    nx, ny = setup["cells_x"], setup["cells_y"]
    dx = Fraction(setup["cell_size_m"])
    x_low, x_high = map(Fraction, setup["footprint_x_m"])
    y_low, y_high = map(Fraction, setup["footprint_y_m"])
    require(
        0 < x_low < x_high < nx * dx and 0 < y_low < y_high < ny * dx,
        "Footprint must be interior to the basin",
    )
    require(
        all(edge % dx == 0 for edge in (x_low, x_high, y_low, y_high)),
        "Footprint edges must align with cell faces",
    )
    x0, x1, y0, y1 = (int(edge / dx) for edge in (x_low, x_high, y_low, y_high))
    roof = {j * nx + i for j in range(y0, y1) for i in range(x0, x1)}
    west = [j * nx + x0 - 1 for j in range(y0, y1)]
    east = [j * nx + x1 for j in range(y0, y1)]
    area = dx**2
    floor_h = Fraction(setup["initial_floor_depth_m"])
    floor_u, floor_v = map(Fraction, setup["initial_floor_velocity_m_s"])
    require(floor_h > 0 and floor_u > 0 and floor_v == 0, "Require a positive x-directed wet approach")
    require(
        setup["initial_roof_depth_m"] == 0 and setup["initial_roof_velocity_m_s"] == [0.0, 0.0],
        "Initially dry roof must carry no momentum",
    )
    require(setup["boundaries"] == "wall" and setup["friction"] == "none", "Require a closed basin")
    volume = (nx * ny - len(roof)) * floor_h * area
    relief = Fraction(setup["roof_elevation_m"]) - Fraction(setup["floor_elevation_m"])
    clearance = relief - volume / area
    require(clearance > 0, "Total water could reach the roof in one cell")

    # First-step mass balance only. Evaluate the CFL expression with decimal guard digits.
    with localcontext() as context:
        context.prec = 70
        depth = Decimal(floor_h.numerator) / Decimal(floor_h.denominator)
        speed = Decimal(floor_u.numerator) / Decimal(floor_u.denominator)
        width = Decimal(dx.numerator) / Decimal(dx.denominator)
        wave_speed = (Decimal(str(setup["gravity_m_s2"])) * depth).sqrt()
        dt = Decimal(str(setup["cfl"])) * width / (speed + 2 * wave_speed)
        increment = dt * depth * speed / width
        flank_depths = {index: float(depth + increment) for index in west}
        flank_depths.update({index: float(depth - increment) for index in east})

    return {
        "cells": nx * ny,
        "roof": sorted(roof),
        "west": west,
        "east": east,
        "area": float(area),
        "volume": float(volume),
        "minimum_roof_clearance": float(clearance),
        "floor_depth": float(floor_h),
        "floor_discharge_x": float(floor_h * floor_u),
        "first_step_s": float(dt),
        "first_flank_depths": flank_depths,
    }


def initial_state(ref):
    roof = set(ref["roof"])
    return [
        (0.0, 0.0, 0.0) if index in roof else (ref["floor_depth"], ref["floor_discharge_x"], 0.0)
        for index in range(ref["cells"])
    ]


def initial_mass_update(initial, setup):
    """Make one binary64 fixture from a flux ledger over initially flat wet faces."""
    nx, ny = setup["cells_x"], setup["cells_y"]
    dx = setup["cell_size_m"]
    u = setup["initial_floor_velocity_m_s"][0]
    c = math.sqrt(setup["gravity_m_s2"] * setup["initial_floor_depth_m"])
    dt = setup["cfl"] / ((u + c) / dx + c / dx)
    outgoing_flux = [0.0] * len(initial)
    incoming_flux = [0.0] * len(initial)
    for j in range(ny):
        for i in range(nx - 1):
            left = j * nx + i
            right = left + 1
            h, qx, _ = initial[left]
            if h > 0 and initial[right][0] > 0:
                outgoing_flux[left] = qx
                incoming_flux[right] = qx
    return [
        (h - dt / dx * (outgoing - incoming), qx, qy)
        for (h, qx, qy), outgoing, incoming in zip(initial, outgoing_flux, incoming_flux, strict=True)
    ]


def metrics(snapshots, ref, steps):
    require(len(snapshots) == steps + 1 and steps >= 1, "Missing step snapshot")
    require(snapshots[0] == initial_state(ref), "Wrong initial state")
    volume_drift = negative = roof_depth = roof_discharge = 0.0
    initial_volume = ref["volume"]
    for state in snapshots:
        require(len(state) == ref["cells"], "Wrong state size")
        require(all(math.isfinite(value) for cell in state for value in cell), "Nonfinite state")
        depth = [h for h, _, _ in state]
        volume = math.fsum(depth) * ref["area"]
        volume_drift = max(volume_drift, abs(volume - initial_volume) / initial_volume)
        negative = max(negative, -min(depth))
        roof_depth = max(roof_depth, *(abs(depth[index]) for index in ref["roof"]))
        roof_discharge = max(roof_discharge, *(abs(q) for index in ref["roof"] for q in state[index][1:]))
    first_flank_error = max(
        abs(snapshots[1][index][0] - value) for index, value in ref["first_flank_depths"].items()
    )
    return {
        "volume-drift": volume_drift,
        "negative-depth": negative,
        "roof-depth": roof_depth,
        "roof-discharge": roof_discharge,
        "first-step-flank-depth-error": first_flank_error,
    }


def fixture(case, ref, caps):
    steps = case["setup"]["steps"]
    initial = initial_state(ref)
    response = initial_mass_update(initial, case["setup"])
    good = [initial] + [response] * steps
    good_metrics = metrics(good, ref, steps)

    roof, west, east = ref["roof"][0], ref["west"][0], ref["east"][0]
    tiny_leak = 2.0**-22
    require(tiny_leak < case["setup"]["dry_depth_threshold_m"], "Roof leak must be below the dry cutoff")
    ordinary_h = initial[1][0]
    faults = {
        "closed-volume-loss": (2, {1: (ordinary_h - 0.125, 0.0, 0.0)}, ["volume-drift"]),
        "balanced-negative-depth": (
            2,
            {1: (-0.125, 0.0, 0.0), 2: (2 * ordinary_h + 0.125, 0.0, 0.0)},
            ["negative-depth"],
        ),
        "subcutoff-roof-leak": (
            2,
            {roof: (tiny_leak, 0.0, 0.0), 1: (ordinary_h - tiny_leak, 0.0, 0.0)},
            ["roof-depth"],
        ),
        "spurious-roof-momentum": (2, {roof: (0.0, 0.0, tiny_leak)}, ["roof-discharge"]),
        "first-step-no-obstacle-response": (
            1,
            {west: initial[west], east: initial[east]},
            ["first-step-flank-depth-error"],
        ),
    }
    require(not failed_metrics(good_metrics, caps), "Conforming metric fixture failed")
    witnesses = {}
    for name, (step, changes, expected) in faults.items():
        bad = good.copy()
        bad[step] = bad[step].copy()
        for index, cell in changes.items():
            bad[step][index] = cell
        observed = metrics(bad, ref, steps)
        failed = failed_metrics(observed, caps)
        require(failed == expected, f"{name}: expected {expected}, found {failed}")
        witnesses[name] = {"step": step, "failed_metrics": failed, "observed": observed}
    return good_metrics, witnesses


def failed_metrics(observed, caps):
    return [name for name, value in observed.items() if value > caps[name]]


def main():
    raw_case = CASE.read_bytes()
    case = tomllib.loads(raw_case.decode())
    epsilon = sys.float_info.epsilon
    caps = {
        "volume-drift": next_decade(10 * case["setup"]["steps"] * epsilon),
        "negative-depth": 0.0,
        "roof-depth": 0.0,
        "roof-discharge": 0.0,
        "first-step-flank-depth-error": next_decade(32 * epsilon),
    }
    declared_caps = {metric["name"]: metric["threshold"][0]["value"] for metric in case["metric"]}
    require(caps == declared_caps, "TOML thresholds diverge from the independently evaluated rules")
    ref = fixture_reference(case["setup"])
    good, witnesses = fixture(case, ref, caps)
    print(json.dumps({
        "case": case["id"],
        "case_sha256": hashlib.sha256(raw_case).hexdigest(),
        "scope": "exact setup and metric fixtures; no hydraulic trajectory or engine verdict",
        "reference": ref,
        "threshold_candidates": caps,
        "conforming_fixture": good,
        "negative_controls": witnesses,
    }, indent=2, sort_keys=True, allow_nan=False))


if __name__ == "__main__":
    main()

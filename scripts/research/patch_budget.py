#!/usr/bin/env python3
"""Independent streamed midpoint field and applied-impulse audit for the fixed patch."""

import argparse
import json
from contextlib import ExitStack
from pathlib import Path

import numpy as np


DX = 1 / 16
DT = 1 / 32
DZ = 1 / 4
SCALE = 0.001 * 64
IMPULSE_LIMIT = 1e-8 * SCALE
EDGES = {"first": (416, 736), "second": (480, 800)}
CHANNELS = ["volume", "x_impulse", "y_impulse", "energy"]
DTYPE = np.dtype("<f8")


def peak(a):
    return float(np.max(np.abs(a), initial=0))


def bottom(a):
    """Lower-end values on four intervals with a zero bed node."""
    return np.concatenate((np.zeros_like(a[..., :1]), a[..., :-1]), axis=-1)


def velocity(psi):
    return (psi - bottom(psi)) / DZ


def endpoints(eta, psi):
    u = velocity(psi)
    w = -np.diff(psi, axis=1) / DX
    wl = bottom(w)
    w2 = DZ / 3 * (wl * wl + w * wl + w * w).sum(axis=-1)
    u2 = DZ * (u * u).sum(axis=-1)
    energy = 0.5 * (eta * eta + w2) + 0.25 * (u2[:, :-1] + u2[:, 1:])
    q = 0.5 * (psi[:, :-1, -1] + psi[:, 1:, -1])
    return DX * np.stack((eta, q, np.zeros_like(eta), energy), axis=-1)


def pressure_layers(eta, gradient):
    """Mean of the quadratic pressure on each interval, integrating down from the surface."""
    lower = bottom(gradient)
    jump = DZ / 2 * (lower + gradient)
    above = np.cumsum(jump[..., ::-1], axis=-1)[..., ::-1] - jump
    return eta[..., None] - above - DZ * (lower / 6 + gradient / 3)


def neighbors(cell, periodic):
    left = cell[:, -1:] if periodic else cell[:, :1]
    right = cell[:, :1] if periodic else cell[:, -1:]
    return np.concatenate((left, cell), axis=1), np.concatenate((cell, right), axis=1)


def coarse_faces(n, layout, placements):
    coarse = np.full(n + 1, layout != "four")
    if layout in placements:
        lo, hi = placements[layout]
        coarse[lo + 1:hi] = False
    return coarse


def constraint(psi, coarse, periodic):
    """Apply the mass form to each unconstrained interior hat, including coarse prolongation."""
    w = np.diff(psi, axis=1) / DX
    wl = bottom(w)
    moment = DZ / 6 * (2 * w + wl)
    moment[..., :-1] += DZ / 6 * (2 * wl[..., 1:] + w[..., 1:])
    left, right = neighbors(moment, periodic)
    u = velocity(psi)
    residual = u[..., :-1] - u[..., 1:] + (left[..., :-1] - right[..., :-1]) / DX
    free = np.ones(coarse.size, dtype=bool)
    free[[0, -1]] = periodic
    fine = (~coarse) & free
    mid = residual[:, coarse & free, :]
    return max(peak(residual[:, fine]), peak(mid[..., 1] + 0.5 * (mid[..., 0] + mid[..., 2])))


class Region:
    def __init__(self, lo, hi):
        self.lo, self.hi = lo, hi
        self.start = None
        self.running = np.zeros((2, 4))
        self.peak_step = np.zeros(4)
        self.peak_closure = np.zeros(4)
        self.peak_change = np.zeros(4)
        self.peak_sides = np.zeros((2, 4))
        self.abs_sides = np.zeros((2, 4))
        self.side_y = 0.0
        self.creation = 0.0

    def add(self, state, impulse, integrated_pressure):
        lo, hi = self.lo, self.hi
        values = state[:, lo:hi].sum(axis=1)
        if self.start is None:
            self.start = values[0].copy()
        sides = np.stack((-impulse[:, lo, 1], impulse[:, hi, 0]), axis=1)
        outward = self.running + np.cumsum(sides, axis=0)
        step = np.diff(values, axis=0) + sides.sum(axis=1)
        changes = values[1:] - self.start
        defects = changes + outward.sum(axis=1)
        self.peak_step = np.maximum(self.peak_step, np.abs(step).max(axis=0))
        self.peak_closure = np.maximum(self.peak_closure, np.abs(defects).max(axis=0))
        self.peak_change = np.maximum(self.peak_change, np.abs(changes).max(axis=0))
        self.peak_sides = np.maximum(self.peak_sides, np.abs(outward).max(axis=0))
        self.abs_sides += np.abs(sides).sum(axis=0)
        self.side_y += float(integrated_pressure[:, lo:hi].sum() * DX * DT)
        self.creation += float(np.maximum(step[:, 3], 0).sum())
        self.running = outward[-1].copy()
        self.end = values[-1].copy()

    def report(self, limits):
        return {
            "cells": [self.lo, self.hi],
            "passed": bool(np.all(self.peak_step <= limits) and np.all(self.peak_closure <= limits)),
            "initial": self.start.tolist(), "final": self.end.tolist(),
            "max_abs_change": self.peak_change.tolist(),
            "max_step_defect": self.peak_step.tolist(), "max_cumulative_defect": self.peak_closure.tolist(),
            "signed_outward_by_side": self.running.tolist(),
            "max_abs_cumulative_outward_by_side": self.peak_sides.tolist(),
            "total_abs_outward_by_side": self.abs_sides.tolist(),
            "signed_sidewall_y_impulses": [-self.side_y, self.side_y],
        }


def audit(blocks, geometry, layout, n, placements):
    periodic = geometry == "O"
    coarse = coarse_faces(n, layout, placements)
    selected = placements if layout in ("two", "four") else {layout: placements[layout]}
    regions = {"global": Region(0, n)}
    for name, (i, j) in selected.items():
        for label, lo, hi in (("upstream", 0, i), ("patch", i, j), ("downstream", j, n)):
            regions[f"{name}_{label}"] = Region(lo, hi)
    side_difference = np.zeros((n + 1, 4))
    stencil_difference = np.zeros((n + 1, 2, 4))
    seam_difference = np.zeros((2, 4))
    local_step = np.zeros(4)
    local_sum = np.zeros((n, 4))
    local_cumulative = np.zeros(4)
    mismatch_peak = np.zeros(4)
    checks = {}
    min_depth = np.inf
    count = 0

    def observe(name, value):
        checks[name] = max(checks.get(name, 0.0), peak(value))

    for eta, psi, gradient, rates in blocks:
        if not all(np.isfinite(a).all() for a in (eta, psi, gradient, rates)):
            raise ValueError("Nonfinite field in native budget ledger")
        count += len(gradient)
        min_depth = min(min_depth, float(1 + eta.min()))
        observe("coarse_profile", psi[:, coarse, ::2] - 0.5 * (
            psi[:, coarse, 1::2] + bottom(psi)[:, coarse, ::2]))
        observe("interior_mass_form", constraint(psi, coarse, periodic))
        if periodic:
            observe("periodic_profile", psi[:, 0] - psi[:, -1])
        else:
            observe("wall_profile", psi[:, [0, -1]])

        acc = np.diff(psi, axis=0) / DT
        observe("gradient", gradient - np.diff(acc, axis=1) / DX)
        stage = 0.5 * (psi[:-1] + psi[1:])
        pressure = pressure_layers(0.5 * (eta[:-1] + eta[1:]), gradient)
        left, right = neighbors(pressure, periodic)
        mean = (left + right) / 2
        expected = np.stack((stage[..., -1], DZ * mean.sum(axis=-1), np.zeros_like(stage[..., -1]),
                             DZ * (velocity(stage) * mean).sum(axis=-1)), axis=-1)
        force_error = velocity(acc) - (left - right) / DX
        active = np.ones(n + 1, dtype=bool)
        active[[0, -1]] = periodic
        observe("fine_layer_acceleration", force_error[:, (~coarse) & active])
        pairs = force_error[:, coarse & active]
        observe("coarse_layer_acceleration", (pairs[..., ::2] + pairs[..., 1::2]) / 2)

        impulse = DT * rates
        stencil_difference += np.abs(impulse - DT * expected[:, :, None]).sum(axis=0)
        mismatch = np.abs(impulse[:, :, 0] - impulse[:, :, 1])
        mismatch_peak = np.maximum(mismatch_peak, mismatch.max(axis=(0, 1)))
        side_difference += mismatch.sum(axis=0)
        if periodic:
            seam_difference += np.abs(impulse[:, 0] - impulse[:, -1]).sum(axis=0)
            seam = np.abs(impulse[:, -1, 0] - impulse[:, 0, 1])
            # Physical seam pairs the last cell at face n with the first cell at face zero.
            side_difference[-1] += seam.sum(axis=0) - mismatch[:, -1].sum(axis=0)
            mismatch_peak = np.maximum(mismatch_peak, seam.max(axis=0))

        state = endpoints(eta, psi)
        defect = np.diff(state, axis=0) + impulse[:, 1:, 0] - impulse[:, :-1, 1]
        local_step = np.maximum(local_step, np.abs(defect).max(axis=(0, 1)))
        accum = local_sum + np.cumsum(defect, axis=0)
        local_cumulative = np.maximum(local_cumulative, np.abs(accum).max(axis=(0, 1)))
        local_sum = accum[-1].copy()
        for region in regions.values():
            region.add(state, impulse, DZ * pressure.sum(axis=-1))

    domain = regions["global"]
    e0 = float(domain.start[3])
    limits = np.array([IMPULSE_LIMIT] * 3 + [e0 * 0.01])
    budgets = {k: v.report(limits) for k, v in regions.items()}
    edge_max = side_difference.max(axis=0)
    # Structural comparisons use raw field units; 1e-8 of the incident amplitude.
    field_limit = 1e-11
    gates = {
        "regions": all(v["passed"] for v in budgets.values()),
        "native_fields": all(v <= field_limit for v in checks.values()),
        "positive_depth": min_depth > 0,
        "applied_stencils": np.all(stencil_difference <= limits),
        "cell_closure": np.all(local_step <= limits) and np.all(local_cumulative <= limits),
        "opposite_sides": np.all(edge_max <= limits) and np.all(mismatch_peak <= limits),
        "seam_copies": np.all(seam_difference <= limits),
        "creation": domain.creation <= e0 * 0.001,
    }
    return {
        "passed": all(gates.values()), "gates": {k: bool(v) for k, v in gates.items()},
        "geometry": geometry, "layout": layout, "step_count": count, "channels": CHANNELS,
        "budgets": budgets, "limits": limits.tolist(), "initial_energy": e0,
        "min_depth": min_depth, "structural_maxima": checks, "structural_limit": field_limit,
        "max_cell_step_defect": local_step.tolist(), "max_cell_cumulative_defect": local_cumulative.tolist(),
        "max_step_opposite_side_mismatch": mismatch_peak.tolist(),
        "max_relative_step_impulse_mismatch": (mismatch_peak[:3] / SCALE).tolist(),
        "max_cumulative_abs_mismatch_per_edge": edge_max.tolist(),
        "max_relative_cumulative_abs_impulse_mismatch": (edge_max[:3] / SCALE).tolist(),
        "edge_cumulative_abs_mismatch": {
            name: side_difference[list(indices)].tolist() for name, indices in selected.items()},
        "max_cumulative_abs_stencil_error_by_side": stencil_difference.max(axis=0).tolist(),
        "seam_copy_cumulative_abs_mismatch": seam_difference.tolist() if periodic else None,
        "global_positive_residual_sum": domain.creation, "creation_limit": 0.001 * e0,
        "positive_loss_limit": 0.05 * e0, "loss_by_source": {"projection": 0.0, "damping": 0.0},
        "source_impulses": [0.0] * 3, "bed_work": 0.0, "time_quadrature_defect": 0.0,
    }


def shapes(m, n):
    return {"eta": (m + 1, n), "psi": (m + 1, n + 1, 4), "gradient": (m, n, 4),
            "flux": (m, n + 1, 2, 4), "pressure": (m // 4 + 1, 2)}


def stream(path, m, n):
    with ExitStack() as stack:
        handles = {}
        for name, shape in shapes(m, n).items():
            file = Path(path) / (name + ".bin")
            if file.stat().st_size != int(np.prod(shape)) * DTYPE.itemsize:
                raise ValueError(f"Incorrect size for {file}, expected {shape} little-endian doubles")
            handles[name] = stack.enter_context(file.open("rb"))
        if not np.isfinite(np.fromfile(handles["pressure"], dtype=DTYPE)).all():
            raise ValueError("Nonfinite saved bed pressure")

        def read(name, shape):
            return np.fromfile(handles[name], dtype=DTYPE, count=int(np.prod(shape))).reshape(shape)

        e = read("eta", (1, n))
        p = read("psi", (1, n + 1, 4))
        for index in range(0, m, 16):
            size = min(m - index, 16)
            e = np.concatenate((e[-1:], read("eta", (size, n))))
            p = np.concatenate((p[-1:], read("psi", (size, n + 1, 4))))
            yield e, p, read("gradient", (size, n, 4)), read("flux", (size, n + 1, 2, 4))


def reduce_budget(path, geometry, layout):
    if geometry not in ("O", "W") or layout not in ("two", "four", "first", "second"):
        raise ValueError("Expected O/W and two/four/first/second")
    m, n = (3712, 2048) if geometry == "O" else (7168, 1024)
    return audit(stream(path, m, n), geometry, layout, n, EDGES)


def controls():
    n = 8
    placements = {"first": (2, 6), "second": (3, 7)}
    # Four steps of stationary flow bracketing t=60. Only the affected step is perturbed.
    eta = np.full((5, n), 0.001)
    heights = np.arange(1, 5) * DZ
    psi = np.tile(0.0005 * heights, (5, n + 1, 1))
    gradient = np.zeros((4, n, 4))
    rates = np.broadcast_to([0.0005, 0.001, 0, 0.0000005], (4, n + 1, 2, 4)).copy()

    def run(geometry):
        return audit([(eta, psi, gradient, rates)], geometry, "first", n, placements)

    periodic = run("O")
    psi.fill(0)
    rates[..., [0, 3]] = 0
    wall = run("W")
    injection = 0.001 * SCALE
    rates[1, 2, 1, 0] += injection / DT
    bad = run("W")
    measured = bad["edge_cumulative_abs_mismatch"]["first"][0][0]
    region = bad["budgets"]["first_patch"]
    passed = (periodic["passed"] and wall["passed"] and not bad["passed"]
              and not region["passed"] and not bad["gates"]["opposite_sides"]
              and measured == injection and region["max_cumulative_defect"][0] == injection)
    return {
        "passed": passed, "step_start_s": 60.0, "ledger_start_s": 60 - DT,
        "injected_one_sided_volume": injection, "measured_volume_mismatch": measured,
        "measured_patch_volume_defect": region["max_cumulative_defect"][0],
        "periodic_balanced": periodic, "wall_balanced": wall, "mismatched_edge": bad,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", nargs="*", metavar="ARG", help="trace_directory geometry layout, or controls")
    args = parser.parse_args()
    if args.run and len(args.run) != 3:
        parser.error("Supply all of trace_directory, geometry and layout, or omit all three")
    result = reduce_budget(*args.run) if args.run else controls()
    print(json.dumps(result, indent=2, allow_nan=False))
    raise SystemExit(0 if result["passed"] else 1)

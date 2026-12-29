"""Regenerate the L02 references and replay one in-house research oracle trajectory."""

import argparse
from fractions import Fraction
import hashlib
import importlib
from importlib.metadata import version
import json
from math import ceil, fsum, hypot, log10, pi
from pathlib import Path
import platform
import sys
import tempfile
import tomllib

import numpy as np

ROOT = Path(__file__).resolve().parents[5]
CASE = ROOT / "validation/cases/l02-thacker-dix-periodes/case.toml"
ORACLE_HASHES = {
    "oracle1d.py": "88971768d3df0b03805db36fe7bbd0e0fb3ba682194e629c837fcfae30b9c298",
    "oracle2d.py": "020abe5b88110d8a94fd41bc1fbb481393748ed62cb8415c10563bdf1d5f8a26",
}
TICKS_PER_PERIOD = 10


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(path, expected):
    actual = digest(path)
    if actual != expected:
        raise ValueError(f"{path.name}: expected {expected}, got {actual}")
    return actual


def load_inputs():
    case = tomllib.loads(CASE.read_text(encoding="utf-8"))
    sources = {item["path"]: verify(ROOT / item["path"], item["sha256"])
               for item in case["reference"]["files"]}
    locked = dict(line.split("==") for line in
                  (ROOT / "validation/references/requirements.txt").read_text().splitlines())
    dependencies = {name: version(name) for name in locked}
    if locked != dependencies:
        raise ValueError(f"Expected {locked}, got {dependencies}")
    return case["setup"], {"case_sha256": digest(CASE), "pinned_sources": sources,
                           "dependencies": dependencies, "python": platform.python_version(),
                           "platform": platform.platform()}


def verify_csv(module, shape, setup, centers):
    stem = f"{shape}_reference"
    filename = setup[f"{stem}_artifact"]
    expected = setup[f"{stem}_sha256"]
    with tempfile.TemporaryDirectory(prefix="hydroflow-l02-") as temporary:
        path = Path(temporary) / filename
        data = []
        for _ in range(2):
            module.write_csv(path, len(centers), setup[f"{shape}_final_time_s"])
            data.append(verify(path, expected))
        table = np.loadtxt(path, delimiter=",")
        coordinates = np.column_stack([axis.ravel() for axis in np.meshgrid(centers, centers)])
        if not np.array_equal(table[:, :2], coordinates) or not np.isfinite(table).all():
            raise ValueError(f"Invalid coordinates or nonfinite CSV entries in {filename}")
        fields = table[:, 2:].T.reshape(3, len(centers), len(centers))
        with path.open("ab") as stream:
            stream.write(b"# deliberately corrupted\n")
        try:
            verify(path, expected)
        except ValueError:
            bad_digest = digest(path)
        else:
            raise ValueError("The modified CSV passed its hash check")
    return fields, {"filename": filename, "regenerations_sha256": data,
                    "modified_csv_sha256": bad_digest, "rows": len(table)}


def integral(depth, area):
    return fsum(depth.ravel()) * area


def relative_drift(current, initial):
    return abs(current - initial) / initial


def variation(stage, mask):
    # Sum adjacent differences only where both cells are in the reference wet core.
    return fsum(np.abs(np.diff(stage))[mask[:-1] & mask[1:]])


class Metrics:
    def __init__(self, shape, setup, centers, reference, bed):
        self.shape = shape
        self.setup = setup
        self.centers = centers
        self.reference = reference
        self.bed = bed
        self.area = setup["cell_size_m"] ** 2
        self.middle = (len(centers) - 1) // 2
        self.rows = (self.middle, self.middle + 1)
        self.central = [(iy, ix) for iy in self.rows for ix in self.rows]
        self.last_period = len(reference) - 1 - TICKS_PER_PERIOD
        self.half_h0 = setup[f"{shape}_param_h0"] / 2
        self.center_offsets = centers - setup["domain_x_m"] / 2
        self.exact_volume = pi * setup[f"{shape}_param_h0"] * setup[f"{shape}_param_a"] ** 2 / 2

    def tv_excess(self, h, exact):
        excess = []
        for row in self.rows:
            mask = exact[row] > self.half_h0
            stage = h[row] + self.bed[row]
            exact_stage = exact[row] + self.bed[row]
            excess.append(variation(stage, mask) - variation(exact_stage, mask))
        return excess

    def sample(self, h, tick, time):
        exact = self.reference[tick]
        volume = integral(h, self.area)
        total_depth = volume / self.area
        cx = fsum((self.center_offsets * h).ravel()) / total_depth
        cy = fsum((self.center_offsets[:, None] * h).ravel()) / total_depth
        return {"tick": tick, "time_s": time, "volume_m3": volume,
                "center_of_mass_radius_m": hypot(cx, cy),
                "central_depths_m": [float(h[cell]) for cell in self.central],
                "tv_excess_m_by_row": self.tv_excess(h, exact)}

    def summarize(self, samples, last, volume_drift):
        late = samples[self.last_period:]
        orbit_radius = max(row["center_of_mass_radius_m"] for row in late)
        central_depth_ranges = np.ptp([row["central_depths_m"] for row in late], axis=0)
        tv_maxima = np.max([row["tv_excess_m_by_row"] for row in samples], axis=0)
        if self.shape == "planar":
            target = self.setup["planar_param_eta"]
            amplitude_error = relative_drift(orbit_radius, target)
        else:
            target = np.ptp([[h[cell] for cell in self.central]
                             for h in self.reference[self.last_period:]], axis=0)
            amplitude_error = relative_drift(central_depth_ranges[0], target[0])
        return {f"l1-depth-{self.shape}": integral(abs(last - self.reference[-1]), self.area),
                f"volume-drift-{self.shape}": volume_drift,
                f"amplitude-drift-{self.shape}": amplitude_error,
                f"total-variation-excess-{self.shape}": float(tv_maxima[0]),
                "tied_row_tv_maxima_m": tv_maxima.tolist(),
                "center_of_mass_radius_max_m": orbit_radius,
                "tied_central_depth_ranges_m": central_depth_ranges.tolist(),
                "amplitude_target": target if self.shape == "planar" else target.tolist()}


def solver_initial(raw, shape, setup):
    """Clear quadrature residue only in cells proved outside or tangent to the initial disk."""
    initial = raw.copy()
    dx = Fraction(str(setup["cell_size_m"]))
    center = Fraction(str(setup["domain_x_m"])) / 2
    cx, cy = center + Fraction(str(setup["planar_param_eta"])), center
    radius = Fraction(str(setup["planar_param_a"]))
    cleared = []
    for iy, ix in np.argwhere(raw[0] < 0):
        x_distance = max(ix * dx - cx, cx - (ix + 1) * dx, 0)
        y_distance = max(iy * dx - cy, cy - (iy + 1) * dx, 0)
        distance_squared = x_distance**2 + y_distance**2
        if shape != "planar" or distance_squared < radius**2:
            raise ValueError(f"Negative average in a cell with unverified exact dryness: {(iy, ix)}")
        cleared.append({"cell_yx": [int(iy), int(ix)], "raw_state": raw[:, iy, ix].tolist(),
                        "nearest_distance_squared_m2": str(distance_squared)})
        initial[:, iy, ix] = 0
    return initial, cleared


def oracle_run(oracle, reconstruction, initial, times, metrics):
    samples = [metrics.sample(initial[0], 0, times[0])]
    volume_initial = samples[0]["volume_m3"]
    worst = {"relative": 0.0, "time_s": 0.0, "step": 0}
    steps = 0
    interval_steps = []
    state = initial
    dx = metrics.setup["cell_size_m"]
    for tick in range(1, len(times)):
        start, end = times[tick - 1:tick + 1]
        interval_duration = end - start

        def observe(local_time, fields):
            nonlocal steps, worst
            if local_time == 0:
                return
            steps += 1
            drift = relative_drift(integral(fields[0], metrics.area), volume_initial)
            if drift > worst["relative"]:
                time = end if local_time == interval_duration else start + local_time
                worst = {"relative": drift, "time_s": time, "step": steps}

        result = oracle.simuler(state, metrics.bed, dx, dx, t_fin=interval_duration,
                               bords=(oracle.mur,) * 4, reconstruction=reconstruction,
                               g=metrics.setup["gravity_m_s2"], cfl=metrics.setup["cfl"],
                               seuil_sec=metrics.setup["dry_depth_threshold_m"], observer=observe)
        state = result.etat
        interval_steps.append(result.pas)
        samples.append(metrics.sample(state[0], tick, end))
    if steps != sum(interval_steps):
        raise ValueError("The volume observer missed accepted steps")
    budget = 10 * steps * np.finfo(np.float64).eps
    candidate = 10.0 ** ceil(log10(budget))
    return {
        "metrics": metrics.summarize(samples, state[0], worst["relative"]),
        "samples": samples,
        "volume": {"steps": steps, "initial_volume_m3": volume_initial, "worst": worst,
                   "accepted_steps_per_output_interval": interval_steps,
                   "unrounded_budget": budget, "candidate_max": candidate,
                   "basis": "floating-point", "scale": 1},
    }


def controls(metrics, times, initial):
    depths = metrics.reference
    exact = [metrics.sample(h, tick, time) for tick, (time, h) in enumerate(zip(times, depths))]
    exact_volumes = [row["volume_m3"] for row in exact]
    initial_volume = integral(initial, metrics.area)
    analytic_mass_drift = max(relative_drift(volume, initial_volume) for volume in exact_volumes)
    exact_metrics = metrics.summarize(exact, depths[-1], analytic_mass_drift)

    phase_shift = integral(abs(depths[-3] - depths[-1]), metrics.area)
    if metrics.shape == "planar":
        # Average two opposing disks to remove the orbit while retaining the total volume.
        frozen = (depths[0] + depths[TICKS_PER_PERIOD // 2]) / 2
    else:
        frozen = depths[0]
    stalled = exact[:metrics.last_period]
    stalled += [metrics.sample(frozen, tick, times[tick]) for tick in range(metrics.last_period, len(times))]
    amplitude_key = f"amplitude-drift-{metrics.shape}"
    frozen_amplitude = metrics.summarize(stalled, frozen, 0.0)[amplitude_key]

    # Add an alternating 2 cm ripple, balanced over an even number of cells in the reference wet core.
    iy = metrics.middle
    ripple = depths[-1].copy()
    columns = np.flatnonzero(depths[-1][iy] > metrics.half_h0)
    columns = columns[:len(columns) // 2 * 2]
    ripple[iy, columns[::2]] += 0.02
    ripple[iy, columns[1::2]] -= 0.02
    ripple_variations = metrics.tv_excess(ripple, depths[-1])

    # A missing wet cell between outputs is restored before the next output.
    leaked = initial.copy()
    lost_cell = np.unravel_index(initial.argmax(), initial.shape)
    leaked[lost_cell] = 0.0
    transient_volumes = [integral(h, metrics.area) for h in (initial, leaked, initial)]
    drift = [relative_drift(volume, initial_volume) for volume in transient_volumes]
    if not (phase_shift > 0 and frozen_amplitude > 0.99 and ripple_variations[0] > 0
            and ripple_variations[1] == 0 and max(drift) > 0 and drift[-1] == 0):
        raise ValueError("A deliberately faulty analytical trajectory escaped its metric")
    return {
        "analytic": {"closed_form_volume_m3": metrics.exact_volume, "metrics": exact_metrics,
                     "max_relative_volume_error": max(relative_drift(volume, metrics.exact_volume)
                                                      for volume in exact_volumes)},
        "terminal_depth_wrong_phase": {"source_tick": len(times) - 3, "l1_depth_m3": phase_shift},
        "frozen_amplitude": {"relative_amplitude_error": frozen_amplitude},
        "surface_ripple": {"affected_cells": len(columns), "tv_excess_m_by_row": ripple_variations},
        "transient_volume_loss": {"removed_cell_yx": [int(index) for index in lost_cell],
                                  "time_s": [0.0, times[1] / 2, times[1]],
                                  "volumes_m3": transient_volumes, "max_relative_drift": max(drift),
                                  "output_only_relative_drift": max(drift[::2])},
    }


def summarize_result(output):
    report = output.get("oracle")
    if report is None:
        return output
    samples = report.pop("samples")
    encoded = json.dumps(samples, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()
    report["samples_count"] = len(samples)
    report["samples_sha256"] = hashlib.sha256(encoded).hexdigest()
    interval_steps = report["volume"].pop("accepted_steps_per_output_interval")
    report["volume"]["accepted_steps_per_output_interval_min_max"] = [
        min(interval_steps), max(interval_steps),
    ]
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("shape", choices=("planar", "radial"))
    parser.add_argument("--oracle", type=Path, help="directory of the pinned in-house research oracle")
    parser.add_argument("--controls", action="store_true", help="run the analytical and synthetic controls")
    parser.add_argument("--summary", action="store_true", help="replace sample rows with their digest")
    parser.add_argument("--reconstruction", choices=("srm", "audusse"), default="srm")
    args = parser.parse_args()
    setup, inputs = load_inputs()
    shape = args.shape
    sys.path.insert(0, str(ROOT / "validation/references"))
    module = importlib.import_module(f"analytic.thacker_{shape}")
    count = setup["cells_x"]
    if count != setup["cells_y"] or setup["domain_x_m"] != setup["domain_y_m"]:
        raise ValueError("This replay expects the square registered L02 grid")
    edges = np.linspace(0.0, setup["domain_x_m"], count + 1)
    centers = 0.5 * (edges[:-1] + edges[1:])
    terminal, artifact = verify_csv(module, shape, setup, centers)
    output = {"inputs": inputs, "shape": shape, "artifact": artifact}
    if args.oracle is not None or args.controls:
        last_tick = setup["periods"] * TICKS_PER_PERIOD
        period = setup[f"{shape}_period_s"]
        times = [period * (tick / TICKS_PER_PERIOD) for tick in range(last_tick + 1)]
        if period != module.period() or times[-1] != setup[f"{shape}_final_time_s"]:
            raise ValueError("The module or final output disagrees with the registered period")
        raw = np.asarray(module.cell_average(edges, edges, 0.0)).reshape(3, count, count)
        initial, cleared = solver_initial(raw, shape, setup)
        output["initial_quadrature_residue"] = cleared
        depths = [raw[0]]
        for time in times[1:-1]:
            depths.append(module.cell_average(edges, edges, time)[0].reshape(count, count))
        depths.append(terminal[0])
        bed = module.bed(*np.meshgrid(centers, centers))
        metrics = Metrics(shape, setup, centers, depths, bed)
        if args.controls:
            output["controls"] = controls(metrics, times, initial[0])
        if args.oracle is not None:
            for name, expected in ORACLE_HASHES.items():
                verify(args.oracle / name, expected)
            sys.path.insert(0, str(args.oracle.resolve()))
            oracle = importlib.import_module("oracle2d")
            reconstruction = getattr(importlib.import_module("oracle1d"), args.reconstruction)
            output["oracle_sha256"] = ORACLE_HASHES
            output["reconstruction"] = args.reconstruction
            output["oracle"] = oracle_run(oracle, reconstruction, initial, times, metrics)
    if args.summary:
        summarize_result(output)
    print(json.dumps(output, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

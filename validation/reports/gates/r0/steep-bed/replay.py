"""Measure steep-bed and dry-cutoff thresholds with the pre-engine Cartesian oracle."""

import argparse
from concurrent.futures import ProcessPoolExecutor, as_completed
from hashlib import sha256
import json
from pathlib import Path
import sys
import tomllib

import numpy as np
from scipy.optimize import brentq

ROOT = Path(__file__).resolve().parents[5]
ORACLE = ROOT.parent / "conception/essais/science/oracle-seuils"
REFERENCES = ROOT / "validation/references"
sys.path.insert(0, str(ORACLE))
sys.path.insert(0, str(REFERENCES))
import oracle1d as one
import oracle2d as two
from analytic import thacker_planar


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def case(short):
    path, = (ROOT / "validation/cases").glob(f"{short}-*/case.toml")
    return tomllib.loads(path.read_text())


def centers(n, dx):
    return (np.arange(n) + 0.5) * dx


def bernoulli(s, n, dx):
    h0, u0 = s["inflow_depth_m"], s["inflow_velocity_m_s"]
    g, slope, q = s["gravity_m_s2"], s["bed_slope"], s["inflow_discharge_m2_s"]
    assert abs(q - h0 * u0) < np.spacing(q)
    energy = h0 + u0**2 / (2 * g)
    coefficient = q**2 / (2 * g)
    critical = (q**2 / g)**(1 / 3)

    def root(x):
        return brentq(lambda h: h + coefficient / h**2 - (energy + slope * x),
                      h0 / 16, critical, xtol=1e-18)

    edges = np.arange(n + 1) * dx
    h = np.array([root(x) for x in edges])
    # Integrate h dx by changing variables from x to the supercritical depth.
    means = np.diff(h**2 / 2 + 2 * coefficient / h) / (slope * dx)
    nodes, weights = np.polynomial.legendre.leggauss(16)
    points = centers(n, dx)[:, None] + dx * nodes / 2
    quadrature = np.vectorize(root, otypes=[float])(points) @ weights / 2
    residual = float(np.max(abs(h + coefficient / h**2 - (energy + slope * edges))))
    mean_gap = float(np.max(abs(means - quadrature)))
    assert np.all((means > h[1:]) & (means < h[:-1])) and np.all(h < critical)
    assert mean_gap < 1e-13 and residual < 1e-13
    return means, {"max_head_residual_m": residual, "max_independent_mean_gap_m": mean_gap,
                   "inlet_froude": u0 / np.sqrt(g * h0), "outlet_depth_m": h[-1]}


def periodic(_state, _time):
    raise AssertionError("Evaluate both periodic ends together")


def strip(s, axis, depth, q, bed, dx, *, variant, fall=None, friction=0., open_inflow=False,
          cutoff=None):
    rows = s["rows_across"]
    n = len(bed)
    gh, g = np.broadcast_to(np.array([depth, q, np.zeros_like(depth)])[:, None, :],
                            (3, rows, n)), s["gravity_m_s2"]
    z = np.broadcast_to(bed, gh.shape[1:])
    walls = (one.mur, one.mur)
    ends = walls
    original_traces, original_reconstruct, original_div = (
        two.traces_bord, two.preparer_reconstruction, two.divergence)
    min_inlet_froude = np.inf

    def inflow(interior, time):
        nonlocal min_inlet_froude
        c = np.sqrt(g * interior[0])
        froude = interior[1] / interior[0] / c
        assert np.all(interior[0] >= s["dry_depth_threshold_m"]) and np.all(froude > 1), time
        min_inlet_froude = min(min_inlet_froude, float(np.min(froude)))
        return one.etat_impose(s["inflow_depth_m"], s["inflow_discharge_m2_s"])(interior, time)

    def traces(state, boundary, t, gravity):
        if boundary != (periodic, periodic):
            return original_traces(state, boundary, t, gravity)
        full = np.concatenate((state[:, -1:], state, state[:, :1]), axis=1)
        h = full[0]
        u = np.divide(full[1:], h, out=np.zeros_like(full[1:]), where=h > 0)
        return h, u, np.sqrt(gravity * h), (None, None)

    def correction(h, z, u, dx, reconstruction, g, *, faces, **kwargs):
        residual = original_div(h, z, u, dx, reconstruction, g, faces=faces, **kwargs)
        for sign, k, i, j, trace in ((1, 0, 1, 2, faces[0]), (-1, -1, -2, -3, faces[1])):
            if trace is not None:
                d = z[i] - z[j]
                uplift = np.maximum(0., np.minimum(d, h[i] - h[j] + d))
                residual[1, k] += sign * g * h[i] * uplift / dx
        return residual

    if open_inflow:
        ends = (inflow, one.sortie_libre)
    if fall is not None:
        ends = (periodic, periodic)
    if axis == "x":
        boundaries, dim = (*ends, *walls), 0
    else:
        gh, z = gh[[0, 2, 1]].swapaxes(1, 2), z.T
        boundaries, dim = (*walls, *ends), 1
    beds = two.fond_etendu(z, prolonge_x=open_inflow and dim == 0, prolonge_y=open_inflow and dim == 1)
    if fall is not None:
        beds[dim][0] = beds[dim][-2] + fall
        beds[dim][-1] = beds[dim][1] - fall

    def reconstruct(method, extended_bed, gravity):
        return original_reconstruct(method, extended_bed, gravity,
                                    periodique=fall is not None and extended_bed is beds[dim])

    two.traces_bord, two.preparer_reconstruction = traces, reconstruct
    if open_inflow and variant != "omit-open-face-slope":
        two.divergence = correction
    method = one.audusse if variant == "audusse" else one.srm
    try:
        run = two.simuler(gh, z, dx, dx, t_fin=s["final_time_s"], bords=boundaries,
                          fonds=beds, reconstruction=method, n_manning=friction,
                          g=g, cfl=s["cfl"],
                          seuil_sec=s["dry_depth_threshold_m"] if cutoff is None else cutoff)
    finally:
        two.traces_bord, two.preparer_reconstruction, two.divergence = (
            original_traces, original_reconstruct, original_div)
    state = run.etat if axis == "x" else run.etat[[0, 2, 1]].swapaxes(1, 2)
    info = summary(run, axis)
    if open_inflow:
        info.pop("max_relative_volume_change")
        info["minimum_inlet_interior_froude"] = min_inlet_froude
    return state, info


def summary(run, axis):
    return {"axis": axis, "steps": run.pas, "time_s": run.temps, "minimum_depth_m": run.h_min,
            "max_relative_volume_change": run.derive_volume}


def row_l1(depth, ref, dx):
    return (abs(depth - ref).sum(axis=-1) * dx).tolist()


def l03(s):
    result = {}
    references = {}
    for n, dx in zip(s["cells_along"], s["cell_size_m"], strict=True):
        assert np.isclose(n * dx, s["domain_length_m"])
        means, check = bernoulli(s, n, dx)
        z = -s["bed_slope"] * centers(n, dx)
        h, q = (np.full(n, s[key]) for key in ("inflow_depth_m", "inflow_discharge_m2_s"))
        variants = {}
        for variant in ("nominal", "audusse", "omit-open-face-slope", "omit-bed-force"):
            variants[variant] = []
            for axis in s["directions"]:
                bed = np.zeros_like(z) if variant == "omit-bed-force" else z
                state, info = strip(s, axis, h, q, bed, dx, variant=variant, open_inflow=True)
                variants[variant].append({**info, "row_l1_depth_m2": row_l1(state[0], means, dx)})
        result[n] = {"cell_size_m": dx, "bernoulli_checks": check,
                     "initial_bed_step_to_depth": s["bed_slope"] * dx / s["inflow_depth_m"],
                     "variants": variants}
        references[n] = np.column_stack((centers(n, dx), means))
    return result, references


def l04(s):
    n, h, slope = s["cells_along"], s["normal_depth_m"], s["bed_slope"]
    normal = h**(2/3) * np.sqrt(slope) / s["manning_n"]
    results = []
    for r, dx in zip(s["step_ratios_r"], s["cell_size_m"], strict=True):
        assert np.isclose(slope * dx / h, r)
        variants = {}
        for variant in ("nominal", "audusse"):
            variants[variant] = []
            for axis in s["directions"]:
                state, info = strip(s, axis, np.full(n, h), np.zeros(n), -slope * centers(n, dx), dx,
                                    variant=variant, fall=slope*n*dx, friction=s["manning_n"])
                mean = (state[1] / state[0]).mean(axis=1)
                variants[variant].append({**info, "row_velocity_m_s": mean.tolist(),
                                          "row_relative_error": abs(mean / normal - 1).tolist()})
        results.append({"bed_step_to_depth": r, "cell_size_m": dx, "variants": variants})
    return {"normal_velocity_m_s": normal, "ratios": results}


def ratio(coarse, fine):
    coarse, fine = np.asarray(coarse), np.asarray(fine)
    if not np.all(np.isfinite([coarse, fine])) or np.any(fine == 0.):
        raise ValueError("Invalid signed discharge ratio")
    return coarse / fine


def l05(s):
    h, length, slope = s["mean_depth_m"], s["domain_length_m"], s["mean_bed_slope"]
    results = {}
    for amplitude in s["sawtooth_amplitude_over_depth"]:
        variants = {}
        for variant in ("nominal", "audusse", "double-manning", "unshifted-periodic-bed"):
            series = {}
            for n, dx in zip(s["cells_along"], s["cell_size_m"], strict=True):
                assert np.isclose(n * dx, length)
                x = centers(n, dx)
                phase = (x / s["sawtooth_period_m"]) % 1.
                rise = s["sawtooth_rise_fraction"]
                z = -slope * x + amplitude * h * np.minimum(phase / rise, (1 - phase) / (1 - rise))
                series[n] = []
                for axis in s["directions"]:
                    state, info = strip(s, axis, np.full(n, h), np.zeros(n), z, dx,
                                        variant=variant,
                                        fall=0. if variant == "unshifted-periodic-bed" else slope * length,
                                        friction=(2. if variant == "double-manning" else 1.) * s["manning_n"])
                    series[n].append({**info, "row_mean_discharge_m2_s": state[1].mean(axis=-1).tolist()})
            coarse, fine = s["cells_along"]
            ratios = {}
            for c, f in zip(series[coarse], series[fine], strict=True):
                assert c["axis"] == f["axis"]
                ratios[c["axis"]] = ratio(c["row_mean_discharge_m2_s"],
                                          f["row_mean_discharge_m2_s"]).tolist()
            deviation = max(abs(r - 1.) for a in ratios.values() for r in a)
            variants[variant] = {"grids": series, "row_coarse_fine_ratios": ratios,
                                 "max_deviation_from_one": deviation}
        results[amplitude] = variants
    return results


def reference(case_data):
    entry = case_data["reference"]["files"][0]
    path = ROOT / entry["path"]
    if digest(path) != entry["sha256"]:
        raise ValueError(f"Incorrect analytical file digest: {path}")
    return np.loadtxt(path, delimiter=",")


def spread(values, baseline):
    nominal = values[baseline]
    if not np.isfinite(nominal) or nominal <= 0 or not np.all(np.isfinite(list(values.values()))):
        raise ValueError("Invalid relative sensitivity denominator or numerator")
    return max(abs(value - nominal) / nominal for cutoff, value in values.items() if cutoff != baseline)


def l06(s):
    a06, a11 = case("a06"), case("a11")
    r, t = a06["setup"], a11["setup"]
    assert r["cells_along"] == s["ritter_cells_along"] and r["final_time_s"] == s["ritter_final_time_s"]
    assert t["cells_x"] == t["cells_y"] == s["thacker_cells"]
    assert t["final_time_s"] == s["thacker_final_time_s"] == thacker_planar.period()
    assert r["upstream_boundary"] == r["downstream_boundary"] == t["boundaries"] == "wall"
    refs = {group: reference(c) for group, c in (("ritter", a06), ("thacker", a11))}
    nr, dx = r["cells_along"], r["cell_size_m"]
    nt, dxt = t["cells_x"], t["cell_size_m"]
    x = centers(nr, dx)
    hr = np.where(x < r["dam_position_m"], r["depth_left_m"], r["depth_right_m"])
    edges = np.linspace(0, t["domain_x_m"], nt + 1)
    xt = centers(nt, dxt)
    ut = np.asarray(thacker_planar.cell_average(edges, edges, 0)).reshape(3, nt, nt)
    zt = thacker_planar.bed(xt[None, :], xt[:, None])
    results = {}
    for variant in ("nominal", "audusse", "pressure-gain-1.05"):
        ritter, thacker = {}, {}
        for cutoff in s["dry_depth_thresholds_m"]:
            ritter[cutoff] = []
            factor = 1.05 if variant == "pressure-gain-1.05" else 1.
            def ritter_run(axis):
                return strip(r, axis, hr, np.zeros(nr), np.zeros(nr), dx, variant=variant, cutoff=cutoff)
            div = two.divergence
            def pressurized(*args, **kwargs):
                return div(*args, **(kwargs | {"facteur_pression": factor}))
            try:
                two.divergence = pressurized
                for axis in r["directions"]:
                    state, info = ritter_run(axis)
                    row_errors = row_l1(state[0], refs["ritter"][:, 1], dx)
                    ritter[cutoff].append({**info, "row_l1_depth_m2": row_errors})
            finally:
                two.divergence = div
            try:
                tc = two.simuler(ut, zt, dxt, dxt, t_fin=t["final_time_s"], g=t["gravity_m_s2"],
                                 cfl=t["cfl"], seuil_sec=cutoff, facteur_pression=factor,
                                 reconstruction=one.audusse if variant == "audusse" else one.srm)
                ref = refs["thacker"][:, 2].reshape(nt, nt)
                thacker[cutoff] = {**summary(tc, "xy"),
                                   "l1_depth_m3": float(abs(tc.etat[0] - ref).sum() * dxt**2)}
            except two.EtatInvalide as e:
                thacker[cutoff] = {"invalid_state": {"step": e.pas, "time_s": e.temps,
                                                   "minimum_depth_m": e.h_min}}
        baseline = s["baseline_dry_depth_threshold_m"]
        r_errors = {k: max(max(a["row_l1_depth_m2"]) for a in v) for k, v in ritter.items()}
        t_errors = {k: v["l1_depth_m3"] for k, v in thacker.items() if "l1_depth_m3" in v}
        t_spread = spread(t_errors, baseline) if len(t_errors) == len(thacker) else None
        results[variant] = {"ritter": ritter, "thacker": thacker,
                            "ritter_spread": spread(r_errors, baseline), "thacker_spread": t_spread}
    return results


def measure(name):
    setup = case(name)["setup"]
    return globals()[name](setup)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("cases", nargs="+", choices=("l03", "l04", "l05", "l06"))
    args = parser.parse_args()
    args.output.mkdir()
    sources = (Path(__file__), ORACLE / "oracle1d.py", ORACLE / "oracle2d.py")
    source_hashes = {p.name: digest(p) for p in sources}
    with ProcessPoolExecutor(max_workers=len(args.cases)) as pool:
        futures = {pool.submit(measure, name): name for name in args.cases}
        for future in as_completed(futures):
            name = futures[future]
            output = future.result()
            if name == "l03":
                output, references = output
                for n, values in references.items():
                    np.savetxt(args.output / f"bernoulli-{n}.csv", values, delimiter=",", fmt="%.17g")
            result = {"sha256": source_hashes, "setup": case(name)["setup"], "results": output}
            (args.output / f"{name}.json").write_text(json.dumps(result, indent=2, allow_nan=False) + "\n")
            print(f"Completed {name}", flush=True)


if __name__ == "__main__":
    main()

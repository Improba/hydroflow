"""Recompute the wall-strip and copied-state oracle controls from the pinned case inputs."""

import argparse
from decimal import Decimal, ROUND_CEILING
import hashlib
import json
from pathlib import Path
import sys
import tomllib

import numpy as np


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def simulate(two, case, axis, reference, options):
    setup = case["setup"]
    ny, nx, dx = setup["rows_across"], setup["cells_along"], setup["cell_size_m"]
    bed = np.zeros((ny, nx))
    state = np.zeros((3, ny, nx))
    friction = setup.get("manning_n", 0)
    if friction:
        state[0] = setup["depth_m"]
        state[1] = setup["initial_discharge_m2_s"]
        ends = (two.sortie_libre,) * 2
    else:
        s = (np.arange(nx) + 0.5) * dx
        state[0] = np.where(s < setup["dam_position_m"], setup["depth_left_m"], setup["depth_right_m"])
        ends = (two.mur,) * 2
    walls = (two.mur,) * 2
    boundaries = (*ends, *walls)
    if axis == "y":
        state = state[[0, 2, 1]].swapaxes(1, 2)
        bed = bed.T
        boundaries = (*walls, *ends)
    config = dict(seuil_sec=setup["dry_depth_threshold_m"], cfl=setup["cfl"])
    config.update(options)
    run = two.simuler(state, bed, dx, dx, bords=boundaries, g=setup["gravity_m_s2"],
                      t_fin=setup["final_time_s"], n_manning=friction, **config)
    if run.temps != setup["final_time_s"] or not np.isfinite(run.etat).all():
        raise ValueError("Incomplete oracle run")
    h, q, _ = run.etat if axis == "x" else run.etat[[0, 2, 1]].swapaxes(1, 2)
    if friction:
        return {"discharge-relative-error": float((abs(q - reference[:, 2]) / reference[:, 2]).max())}
    return {name: float((abs(field - reference[:, i]).sum(axis=1) * dx).max())
            for i, (name, field) in enumerate((("l1-depth", h), ("l1-discharge", q)), 1)}


def friction_evidence(report, source_case, cap):
    results = {}
    hashes = {}
    for kind in ("direct", "extended", "steps"):
        path = report / f"{kind}.json"
        data = json.loads(path.read_text())
        if data["case_sha256"] != source_case or data["script_sha256"] != digest(report / "friction.py"):
            raise ValueError(f"{kind}: execution receipt with unexpected inputs")
        if data["grid_module_sha256"] != digest(report.parent / "equal-grid/replay.py"):
            raise ValueError("Unexpected projection implementation")
        per_axis = data["axes"]
        if set(per_axis) != {"x", "y"}:
            raise ValueError("Incomplete orientation coverage")
        for axis in per_axis.values():
            if kind == "direct":
                if axis["max_relative_error"] <= cap or axis["last_frame"]["max_q"] >= 0:
                    raise ValueError("Literal-open negative control missed")
                continue
            if axis["max_saved_trace_differences_h_longitudinal_transverse_velocity"] != [0, 0, 0]:
                raise ValueError("Exterior traces differ from interior continuation")
            if kind == "steps":
                complete = axis["audited_step_endpoints"] == axis["solver_steps"]
                if not complete or axis["max_saved_discharge_range"]:
                    raise ValueError("Incomplete uniform-field check")
                for name in ("grid.slf", "initial.slf", "boundaries.cli"):
                    if axis["sha256"][name] != axis["supplementary_first_step_sha256"][name]:
                        raise ValueError("First-step control changed the spatial inputs")
        results[kind] = max(row["max_relative_error"] for row in per_axis.values())
        hashes[path.name] = digest(path)
    return [results["extended"], results["steps"]], hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("oracle", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(args.oracle.resolve()))
    import oracle1d as one
    import oracle2d as two

    root = Path(__file__).resolve().parents[5]
    report = Path(__file__).resolve().parent
    old = report.parent / "seuils/resultats/oracle-seuils-2.json"
    equal = report.parent / "equal-grid/results.json"
    secondary = report.parent / "equal-grid/capped-step.json"
    pins = json.loads((report.parent / "mixed-invariants/results.json").read_text())["cases"]
    archive = json.loads(old.read_text())["cas"]
    external = json.loads(equal.read_text())["cases"]
    capped = json.loads(secondary.read_text())["cases"]
    files = [old, equal, secondary, Path(__file__), args.oracle / "oracle1d.py", args.oracle / "oracle2d.py"]
    out = {"source_sha256": {p.name: digest(p) for p in files}, "cases": {}}
    for key in ("a05", "a06", "a10"):
        path, = [p for p in (root / "validation/cases").glob(f"{key}-*/case.toml")
                 if not p.parent.name.endswith("-invariants")]
        case = tomllib.loads(path.read_text())
        pin = pins[case["id"]]
        setup_body = path.read_bytes().partition(b"[setup]\n")[2].partition(b"[reference]\n")[0]
        if hashlib.sha256(setup_body).hexdigest() != pin["setup_sha256"]:
            raise ValueError("Setup differs from the original case")
        ref = case["reference"]["files"][0]
        if digest(root / ref["path"]) != ref["sha256"]:
            raise ValueError("CSV digest mismatch")
        reference = np.loadtxt(root / ref["path"], delimiter=",")
        outputs = {}
        for variant, options in (("nominal", {}), ("audusse", {"reconstruction": one.audusse}),
                                 ("dry-1e-3", {"seuil_sec": 1.e-3}), ("cfl-0.45", {"cfl": .45}),
                                 ("pressure-1.05", {"facteur_pression": 1.05}),
                                 ("omit-pressure", {"facteur_pression": 0.0})):
            if key == "a10" and variant == "omit-pressure":
                continue
            outputs[variant] = {axis: simulate(two, case, axis, reference, options)
                                for axis in case["setup"]["directions"]}
        summary = {}
        for metric in outputs["nominal"]["x"]:
            nominal = max(row[metric] for row in outputs["nominal"].values())
            raw = Decimal("1.5") * Decimal(str(nominal))
            cap = float(raw.quantize(Decimal(1).scaleb(raw.adjusted() - 1), rounding=ROUND_CEILING))
            if cap != archive[case["id"]]["metriques"][metric]["seuil"]:
                raise ValueError("Computed cap differs from the historical ceiling")
            fault = "pressure-1.05" if key == "a10" else "omit-pressure"
            if min(row[metric] for row in outputs[fault].values()) <= cap:
                raise ValueError("Pressure control did not cross the ceiling on both axes")
            if key == "a10":
                errors, hashes = friction_evidence(report, pin["source_sha256"], cap)
                out["source_sha256"].update(hashes)
            else:
                for run in (external[key], capped[key]):
                    if run["case_sha256"] != pin["source_sha256"] or run["analytic"] != ref:
                        raise ValueError("External solver used different inputs")
                errors = [r[key]["comparison"][metric]["telemac_error"] for r in (external, capped)]
            remaining = cap - max(nominal, *errors)
            if remaining <= 0:
                raise ValueError("Nominal primary or sensitivity run exceeded ceiling")
            summary[metric] = {"cap": cap, "external_primary_and_sensitivity": errors,
                               "headroom_above_worst_nominal": remaining}
        out["cases"][key] = {"metrics": summary, "oracle_runs": outputs, "reference": ref,
                             "setup_sha256": pin["setup_sha256"]}
    print(json.dumps(out, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()

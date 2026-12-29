"""Steady strips, using the in-house research oracle via PYTHONPATH."""

import concurrent.futures
import json
from pathlib import Path
import sys
import tomllib

import numpy as np

from replay import digest
from analytic import bump, macdonald
import oracle1d as one
import oracle2d as two


def load(path):
    case = tomllib.loads(path.read_text())
    p = case["setup"]
    csv = case["reference"]["files"][0]
    assert digest(Path(csv["path"])) == csv["sha256"]
    x, h, q = np.loadtxt(csv["path"], delimiter=",").T
    mod = bump if p["reference_module"] == "bump" else macdonald
    name = p["reference_case"]
    params = mod.params(name)
    dx = p["cell_size_m"]
    assert params["g"] == p["gravity_m_s2"] == one.G
    assert params.get("n", 0) == p.get("manning_n", 0)
    assert p["domain_length_m"] == params["L"] == dx * len(x)
    assert p["directions"] == ["x", "y"] and p["domain_width_m"] == 4 * dx
    assert len(x) == p["cells_along"] == 200 and p["rows_across"] == 4
    edges = dx * np.arange(len(x) + 1)
    assert np.array_equal(x, edges[:-1] + dx / 2)
    assert np.all(q == p["inflow_discharge_m2_s"])
    assert np.array_equal([h, q], mod.cell_average(edges, case=name))
    if mod is bump:
        assert params["hL"] == p["initial_surface_m"]
        assert params["hL"] == p.get("outflow_surface_m", 0.66)
    else:
        assert not p["use_published_a4"] and params["a4"] == p["a4_recomputed"]
        assert mod.height(params["L"], name) == p["outflow_depth_m"]
    p = dict(p, targets={m["name"]: m["target"] for m in case["metric"] if "target" in m})
    if name == "transcritical":
        assert p["targets"]["outlet-froude"] == q[-1] / (h[-1] * np.sqrt(one.G * h[-1]))
    elif name in ("jump_100", "shock"):
        assert p["targets"]["jump-position"] == params.get("x_jump", bump.shock_position())
    return p, np.array([h, q]), x, mod


def fields(p, x, mod, ref=None, old=False):
    key = p["reference_case"]
    z = mod.bed(x, key)
    if key == "jump_100" and not old:
        h, q = ref if ref is not None else (mod.height(x, key), np.full_like(x, mod.params(key)["q"]))
    else:
        h = np.where(x <= p.get("initial_wet_limit_m", np.inf),
                     np.maximum(0, p.get("initial_surface_m", p.get("outflow_depth_m")) - z), 0.)
        q = np.zeros_like(x)
    return z, np.array([h, q])


def scores(p, h, q, ref):
    dx = p["cell_size_m"]
    errors = {"l1-depth": (np.abs(h - ref[0]).sum(axis=1) * dx).tolist()}
    if "jump-position" in p["targets"]:
        faces = dx * np.arange(1, h.shape[1])
        mask = faces > (10 if p["reference_case"] == "shock" else 0)
        rise = np.diff(h, axis=1)[:, mask]
        assert rise.max(axis=1).min() > 0
        pos = faces[mask][rise.argmax(axis=1)]
        errors["jump-position"] = np.abs(pos - p["targets"]["jump-position"]).tolist()
    else:
        errors["max-discharge-deviation"] = np.abs(q - ref[1]).max(axis=1).tolist()
    if "outlet-froude" in p["targets"]:
        fr = q[:, -1] / (h[:, -1] * np.sqrt(one.G * h[:, -1]))
        errors["outlet-froude"] = np.abs(fr - p["targets"]["outlet-froude"]).tolist()
    return errors


def corrected(h, z, u, dx, reconstruction, g, *args, faces, **kwargs):
    result = one.divergence(h, z, u, dx, reconstruction, g, *args, faces=faces, **kwargs)
    for sign, k, i, j, trace in ((1, 0, 1, 2, faces[0]), (-1, -1, -2, -3, faces[1])):
        if trace is not None:
            d = z[i] - z[j]
            result[1, k] += sign * g * h[i] * np.maximum(0, np.minimum(d, h[i] - h[j] + d)) / dx
    return result


class InvalidRegime(Exception):
    pass


def monitor(f, name, stats, dry):
    def checked(interior, t):
        face = f(interior, t)
        if f == two.sortie_libre:
            h, q = interior[:2]
            if np.any((h > dry) & (q <= h * np.sqrt(one.G * h))):
                stats["approximate_free_exit_steps"] += 1
            if (q < 0).any():
                stats["backflow_steps"] += 1
            return face
        for location, state in (("cell", interior), ("face", face)):
            h, q = state[:2]
            if np.min(h) <= dry:
                raise InvalidRegime(t, name, location, float(h.min()))
            fr = float(np.max(abs(q) / (h * np.sqrt(one.G * h))))
            key = name + "_" + location + "_max_Fr"
            stats[key] = max(stats.get(key, 0.), fr)
            if fr >= 1:
                raise InvalidRegime(float(t), name, location, fr)
        return face
    return checked


def strip(path, axis, mode, end=None):
    p, ref, x, mod = load(path)
    z, init = fields(p, x, mod, ref, old=mode == "old")
    q, dx, dry = p["inflow_discharge_m2_s"], p["cell_size_m"], p["dry_depth_threshold_m"]
    bed = np.broadcast_to(z, (4, len(x)))
    state = np.broadcast_to(np.vstack((init, np.zeros_like(z)))[:, None, :], (3, *bed.shape))
    outlet = p.get("outflow_surface_m", p.get("outflow_depth_m"))
    if mode == "stage":
        outlet *= 1.1
    right = two.niveau_impose(outlet, z[-1], one.G) if outlet else two.sortie_libre
    stats = {"approximate_free_exit_steps": 0, "backflow_steps": 0}
    left = monitor(two.debit_impose(q, one.G), "inlet", stats, dry)
    right = monitor(right, "exit", stats, dry)
    walls = (two.mur, two.mur)
    ends = (left, right)
    if axis == "y":
        bed = bed.T
        state = state[[0, 2, 1]].swapaxes(1, 2)
    two.divergence = corrected
    options = dict(bords=ends + walls if axis == "x" else walls + ends,
                   fonds=two.fond_etendu(bed, prolonge_x=True, prolonge_y=True),
                   facteur_pression=1.05 if mode == "pressure" else 1.,
                   n_manning=p.get("manning_n", 0), cfl=p["cfl"], seuil_sec=dry)
    if mode == "scout":
        for t in range(10, 2001, 10):
            updated = two.simuler(state, bed, dx, dx, t_fin=10, **options).etat
            old = abs(state[:2]).sum(axis=2)
            norm = np.where(old > 0, old, np.abs(ref).sum(axis=1)[:, None])
            changes = (abs(updated[:2] - state[:2]).sum(axis=2) / norm).max(axis=1)
            if max(changes) < 1e-10:
                return dict(first_s=t, relative=changes.tolist(), end_s=100 * ((t + 99) // 100))
            state = updated
        raise RuntimeError("No steady state")
    try:
        run = two.simuler(state, bed, dx, dx, t_fin=end, **options)
    except InvalidRegime as exc:
        if mode != "old":
            raise
        return dict(first_failure=list(exc.args), **stats)
    assert mode != "old"
    h, q = run.etat[:2] if axis == "x" else run.etat[[0, 2]].swapaxes(1, 2)
    fr = q / (h * np.sqrt(one.G * h))
    stats.update(end_min_Fr=float(fr.min()), end_max_Fr=float(fr.max()),
                 end_min_outlet_Fr=float(fr[:, -1].min()))
    return dict(steps=run.pas, min_depth=run.h_min, errors=scores(p, h, q, ref), **stats)


def main(out):
    def emit(key, data):
        (out / (key + ".json")).write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")

    with concurrent.futures.ProcessPoolExecutor(8) as pool:
        paths = sorted(Path("validation/cases").glob("a0[78]*/case.toml"))
        scouts = {pool.submit(strip, p, "x", "scout"): p for p in paths}
        runs = {}
        for future in concurrent.futures.as_completed(scouts):
            path = scouts[future]
            key = path.parent.name
            scout = future.result()
            print(key, scout, flush=True)
            emit(key + "-scout", scout)
            modes = ["nominal", "pressure"]
            if key.endswith("bosse-ressaut"):
                modes.append("stage")
            if key.startswith("a08"):
                modes.append("old")
            for mode in modes:
                for axis in ("x", "y"):
                    fut = pool.submit(strip, path, axis, mode, scout["end_s"])
                    runs[fut] = f"{key}-{mode}-{axis}"
        for future in concurrent.futures.as_completed(runs):
            print(runs[future], flush=True)
            emit(runs[future], future.result())


if __name__ == "__main__":
    main(Path(sys.argv[1]))

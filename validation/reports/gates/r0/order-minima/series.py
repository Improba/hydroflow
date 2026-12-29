"""Offline sampling of the R0 research oracle. Emit final observations, never choose limits."""
from hashlib import sha256
import json
from pathlib import Path
import sys
import tomllib

import mpmath as mp
import numpy as np
import scipy

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def case(prefix):
    path, = (ROOT / "validation/cases").glob(f"{prefix}-*/case.toml")
    data = tomllib.loads(path.read_text())
    for file in data["reference"]["files"]:
        if digest(ROOT / file["path"]) != file["sha256"]:
            raise ValueError(file["path"])
    return data["setup"]


def run(initial, bed, d, setup, time, **kwargs):
    result = oracle2d.simuler(initial, bed, d, d, t_fin=time, g=setup["gravity_m_s2"],
                              cfl=setup["cfl"], seuil_sec=setup["dry_depth_threshold_m"], **kwargs)
    if result.temps != time or not np.isfinite(result.etat).all():
        raise ValueError("incomplete trajectory")
    return result


def strips(name, setup):
    grids = []
    length = setup["domain_length_m"]
    for n in setup["cells_along"]:
        d = length / n
        file = name + ("" if n == 400 else f"_{n}") + ".csv"
        target = np.loadtxt(ROOT / "validation/references/analytic/data" / file, delimiter=",")[:, 1]
        state = np.zeros((3, setup["rows_across"], n))
        if name == "simple_wave":
            state[0], state[1] = simple_wave.cell_average(np.linspace(0, length, n+1), 0)
            control = np.full(n, setup["param_h0_m"])
            time = setup["final_time_s"]
        else:
            state[0, :, :n//2] = setup[name + "_depth_left_m"]
            state[0, :, n//2:] = setup[name + "_depth_right_m"]
            control = state[0, 0].copy()
            time = setup[name + "_final_time_s"]
        steps, errors = [], []
        for axis in setup["directions"]:
            initial = state if axis == "x" else state[[0, 2, 1]].transpose(0, 2, 1)
            solution = run(initial, np.zeros_like(initial[0]), d, setup, time)
            steps.append(solution.pas)
            depth = solution.etat[0] if axis == "x" else solution.etat[0].T
            errors.append(float(np.max(np.sum(abs(depth-target)*d, axis=1))))
        grids.append({"N": n, "steps": steps, "errors_xy": errors,
                      "control": float(np.sum(abs(control-target)*d))})
    return grids


def wall_srm(depth, bed, gravity):
    # The affine extension supplies edge slopes for interior faces. The two
    # actual mirrors have zero bed jumps regardless of that extension.
    left, right, add_left, add_right = oracle1d.srm(depth, bed, gravity)
    left[[0, -1]] = depth[[0, -2]]
    right[[0, -1]] = depth[[1, -1]]
    add_left[[0, -1]] = add_right[[0, -1]] = 0
    return left, right, add_left, add_right


def vortex_inputs(setup, n):
    # Cell averages by integrating each trigonometric factor at the edges.
    with mp.workdps(55):
        h = mp.mpf(str(setup["depth_m"]))
        g = mp.mpf(str(setup["gravity_m_s2"]))
        u = mp.mpf(str(setup["peak_froude"])) * mp.sqrt(g*h)
        v = u / 2

        def modes(step):
            for i in range(n):
                a, b = i*step, (i+1)*step
                yield ((mp.cos(a)-mp.cos(b))/step, (mp.sin(b)-mp.sin(a))/step, mp.sin((a+b)/2))

        bed = np.empty((n, n))
        state = np.full((3, n, n), float(h))
        column = list(modes(mp.pi/n))
        for j, (sy, cy, point_y) in enumerate(modes(2*mp.pi/n)):
            for i, (sx, cx, point_x) in enumerate(column):
                state[1, j, i] = h*u*sx*cy
                state[2, j, i] = -h*v*cx*sy
                bed[j, i] = -((u*point_x)**2 + (v*point_y)**2)/(2*g)
    return state, bed


def vortex(setup):
    grids = []
    for n in setup["cells_per_side"]:
        target, z = vortex_inputs(setup, n)
        d = setup["side_m"]/n
        record = {"N": n}
        for label, bed in (("flat", np.zeros_like(z)), ("curved", z)):
            slopes = oracle2d.fond_etendu(bed, prolonge_x=True, prolonge_y=True)
            result = run(target, bed, d, setup, setup["final_time_s"], fonds=slopes, reconstruction=wall_srm)
            if result.h_min <= setup["dry_depth_threshold_m"]:
                raise ValueError("inactive vortex")
            totals = np.sum(abs(result.etat-target)*d**2, axis=(1, 2))
            record[label] = {"steps": result.pas, "errors": totals.tolist()}
        grids.append(record)
    return grids


if __name__ == "__main__":
    directory = Path(sys.argv[1]).resolve()
    old = json.loads((HERE.parent / "corpus-review/controls.json").read_text())
    hashes = {name: digest(directory / name) for name in ("oracle1d.py", "oracle2d.py")}
    if any(old["sha256"][name] != value for name, value in hashes.items()):
        raise ValueError("oracle version")
    sys.path[:0] = [str(directory), str(ROOT / "validation/references/analytic")]
    import oracle1d
    import oracle2d
    import simple_wave

    hashes["simple_wave.py"] = digest(Path(simple_wave.__file__))
    print(json.dumps({
        "sha256": hashes,
        "versions": {"numpy": np.__version__, "scipy": scipy.__version__, "mpmath": mp.__version__},
        "vortex": vortex(case("l10")),
        "simple_wave": strips("simple_wave", case("a12")),
        "stoker": strips("stoker", case("l01")),
        "ritter": strips("ritter", case("l01")),
    }, indent=2, allow_nan=False))

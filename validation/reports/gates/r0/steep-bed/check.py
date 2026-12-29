"""Verify steep-bed reference digests, reductions and registered bounds."""

from decimal import Decimal, ROUND_CEILING
from hashlib import sha256
import json
from math import exp, log1p, sqrt
from pathlib import Path
import tomllib

REPORT = Path(__file__).resolve().parent
ROOT = REPORT.parents[4]


def load(name):
    return json.loads((REPORT / f"{name}.json").read_text())


def case_path(prefix):
    path, = (ROOT / "validation/cases").glob(f"{prefix}-*/case.toml")
    return path


def case(prefix):
    return tomllib.loads(case_path(prefix).read_text())


def maximum(rows, field):
    return max(max(row[field]) for row in rows)


def l03():
    definition = case("l03")
    oracle = load("l03")
    assert oracle["setup"] == definition["setup"]
    externals = [load(name) for name in ("telemac-audusse", "telemac-chen-noelle")]
    for external in externals:
        assert external["setup"] == definition["setup"]
    references = {}
    for entry in definition["reference"]["files"]:
        path = ROOT / entry["path"]
        data = path.read_bytes()
        assert sha256(data).hexdigest() == entry["sha256"]
        grid = int(path.stem.split("-")[1])
        references[grid] = references.get(grid, b"") + data
    source = (REPORT / "replay.py").read_text()
    archived_source = source.replace(
        '    sources = (Path(__file__), ORACLE / "oracle1d.py", ORACLE / "oracle2d.py")\n'
        '    source_hashes = {p.name: digest(p) for p in sources}',
        '    source_hashes = {p.name: digest(p) for p in (' +
        'Path(__file__), ORACLE / "oracle1d.py", ORACLE / "oracle2d.py")}',
    )
    assert sha256(archived_source.encode()).hexdigest() == oracle["sha256"]["replay.py"]
    input_file = REPORT / "telemac-l03-input.toml"
    assert tomllib.loads(input_file.read_text())["setup"] == definition["setup"]
    for external in externals:
        assert sha256(input_file.read_bytes()).hexdigest() == external["case_sha256"]
    field = "row_l1_depth_m2"
    for metric in definition["metric"]:
        cells = int(metric["name"].rsplit("-", 1)[1])
        variants = oracle["results"][str(cells)]["variants"]
        nominal = maximum(variants["nominal"], field)
        raw = Decimal(str(nominal)) * Decimal("1.5")
        ceiling = float(raw.quantize(Decimal(1).scaleb(raw.adjusted() - 1), rounding=ROUND_CEILING))
        assert metric["threshold"][0]["value"] == ceiling
        controls = [maximum(variants[k], field) for k in ("audusse", "omit-open-face-slope")]
        assert all(m > ceiling for m in controls)
        inputs = [[r for r in data["results"] if r["cells"] == cells] for data in externals]
        for rows in inputs:
            assert {r["axis"] for r in rows} == set(definition["setup"]["directions"])
            for row in rows:
                assert row["bernoulli_sha256"] == sha256(references[cells]).hexdigest()
        for row in inputs[0]:
            assert set(row["final_inlet_nodal_depth_m"]) == {definition["setup"]["inflow_depth_m"]}
            velocity = definition["setup"]["inflow_velocity_m_s"]
            assert max(abs(u - velocity) for u in row["final_inlet_longitudinal_velocity_m_s"]) < 1e-14
        third_party = [maximum(rows, field) for rows in inputs]
        assert ceiling < third_party[0]
        margins = [ceiling - observed for observed in (nominal, *controls, *third_party)]
        print(f"L03 {cells} cells. Ceiling {ceiling:g} m², signed margins "
              + ", ".join(f"{m:+.6g}" for m in margins))


def terminal_bound(setup, dx):
    g = setup["gravity_m_s2"]
    h = setup["normal_depth_m"]
    slope = setup["bed_slope"]
    normal = h**(2/3) * sqrt(slope) / setup["manning_n"]
    time = setup["final_time_s"]
    rate = g * slope / normal
    cfl = setup["cfl"]
    wave_bound = 2 * sqrt(g * h)
    first_dt = cfl * dx / wave_bound
    assert 0 < first_dt < time
    first = 2 * rate * first_dt / (1 + sqrt(1 + 4 * (rate * first_dt)**2))
    next_dt = cfl * dx / (wave_bound + normal * first)
    decay = log1p(rate * next_dt * (1 + first)) / next_dt
    return (1 - first) * exp(-(time - first_dt) * decay)


def l04():
    definition = case("l04")
    oracle, manning = load("l04"), load("manning")
    assert definition["setup"] == oracle["setup"] == manning["setup"]
    ceiling, allowance = (m["threshold"][0]["value"] for m in definition["metric"])
    setup = definition["setup"]
    bound = max(terminal_bound(setup, dx) for dx in setup["cell_size_m"])
    for kind in ("nominal", "audusse"):
        rows = [r for r in manning["rows"] if r["variant"] == kind]
        ratios = oracle["results"]["ratios"]
        terminal = max(maximum(r["variants"][kind], "row_relative_error") for r in ratios)
        residual = max(max(r[k] for k in ("max_step_relative_depth_error",
                                         "max_step_relative_velocity_error",
                                         "max_step_relative_transverse_velocity")) for r in rows)
        steps = max(r["steps"] for r in rows)
        raw = 10 * steps * 2.220446049250313e-16
        assert raw < allowance and bound + raw < ceiling
        assert (terminal < ceiling) == (kind == "nominal")
        assert (residual < allowance) == (kind == "nominal")
        print(f"L04 {kind}. Terminal error {terminal:.6g}, stepwise residual {residual:.6g}. "
              f"bound plus arithmetic margin {bound + raw:.6g}")


if __name__ == "__main__":
    l03()
    l04()

"""Derive the L07 candidate maxima and replay their metric controls."""

import hashlib
import json
import math
import struct
import subprocess
import sys
import tempfile
import tomllib
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
REPRO = HERE.parent / "reproducibility"
sys.path.insert(0, str(REPRO))
import verify as inputs  # noqa: E402


def require(condition, message):
    if not condition:
        raise ValueError(message)


def candidate_bounds(setup):
    steps = setup["steps"]
    cells = setup["cells_x"] * setup["cells_y"]
    ulp_at_one = Fraction(1, 2**52)
    u = ulp_at_one / 2
    historical_budget = 10 * steps * Decimal("2.2e-16")
    cap = Decimal(10) ** (historical_budget.adjusted() + 1)

    def ceiling(value):
        approx = float(value)
        return math.nextafter(approx, math.inf) if approx < value else approx

    def gamma(operations):
        ku = operations * u
        return ku / (1 - ku)

    # Sum of absolute intermediate contributions <= H + 2 * total outward transfer <= 3 H.
    update = 3 * gamma(4)
    summation = gamma(cells - 1)
    upper = (1 + update) ** steps * (1 + summation) - 1
    lower = 1 - (1 - update) ** steps * (1 - summation)
    bound = max(upper, lower) * (1 + u)
    require(bound < historical_budget < cap, "roundoff allowance does not cover the calculation")
    return {
        "basis": "floating-point",
        "min-depth": {"max": 0, "unit": "m"},
        "non-finite-count": {"max": 0, "unit": "1"},
        "volume-drift": {"max": float(cap), "unit": "1"},
        "roundoff": {
            "absolute_local_update_factor": ceiling(update),
            "row_major_sum_relative_bound": ceiling(summation),
            "accumulated_relative_bound": ceiling(bound),
            "historical_unrounded_allowance": float(historical_budget),
        },
    }


def replay(setup, cap, archived):
    stream = inputs.words(setup["random_seed"])
    count = setup["cells_x"] * setup["cells_y"]
    volumes = []
    corpus = hashlib.sha256()
    with tempfile.TemporaryDirectory(prefix="hydroflow-l07-") as directory:
        binary = Path(directory) / "replay"
        subprocess.run(
            ["cc", "-std=c11", "-O2", "-fno-fast-math", "-ffp-contract=off", "-Wall", "-Wextra",
             "-Werror", str(HERE / "replay.c"), "-o", str(binary)],
            check=True,
        )
        with tempfile.TemporaryFile() as frames:
            for index in range(setup["draws"]):
                cells = inputs.draw(stream, count)
                ticks = inputs.check_draw(cells, setup["cells_x"])
                packed = inputs.tick_buffer(cells)
                require(inputs.digest(packed) == archived["draw_sha256_in_index_order"][index],
                        f"draw {index} differs from the archived input")
                corpus.update(packed)
                volumes.append(ticks / 16384)
                for cell in cells:
                    _, h, qx, qy, _ = inputs.physical_cell(cell)
                    frames.write(struct.pack("=ddd", h, qx, qy))
            require(corpus.hexdigest() == archived["corpus_sha256"], "corpus digest mismatch")
            frames.seek(0)
            output = subprocess.run([str(binary), str(cap)], stdin=frames, capture_output=True, check=True)
    return json.loads(output.stdout), volumes


def verify_results(result, volumes, bounds, setup):
    cap = bounds["volume-drift"]["max"]
    steps = setup["steps"]
    require(result["frames"] == len(volumes) * (steps + 1), "wrong nominal coverage")
    nominal = result["worst_nominal_draw"]
    require(nominal["initial_volume_m3"] == volumes[result["max_drift_draw"]], "nominal V0 mismatch")
    require(0 <= nominal["max_volume_drift"] <= bounds["roundoff"]["accumulated_relative_bound"],
            "nominal replay exceeds the analytical roundoff budget")
    expected = {
        "outward_overrun": ["min-depth"],
        "nan_qx": ["non-finite-count"],
        "infinite_qy": ["non-finite-count"],
        "two_nonfinite_values": ["non-finite-count"],
        "wall_leak": ["volume-drift"],
        "below_volume_cap": [],
        "above_volume_cap": ["volume-drift"],
        "missing_final_step": ["trajectory"],
        "duplicate_step": ["trajectory"],
        "truncated_frame": ["trajectory"],
    }
    for name, metrics in result["controls"].items():
        require(metrics["initial_volume_m3"] == volumes[result["controls_draw"]], "control V0 mismatch")
        if metrics["max_volume_drift"] is None:
            metrics["drift_step"] = None
        crossed = []
        if metrics["invalid"]:
            crossed.append("trajectory")
        else:
            require(metrics["frames"] == steps + 1, f"incomplete control {name}")
            if metrics["negative_depth_m"] > 0:
                crossed.append("min-depth")
            if metrics["nonfinite_count"] > 0:
                require(metrics["max_volume_drift"] is None, "volume returned for nonfinite state")
                crossed.append("non-finite-count")
            elif metrics["max_volume_drift"] > cap:
                crossed.append("volume-drift")
        require(crossed == expected[name], f"unexpected verdict for {name}: {crossed}")
        metrics["crossed"] = crossed
    controls = result["controls"]
    require(set(controls) == set(expected), "control coverage mismatch")
    require(controls["outward_overrun"]["negative_step"] == steps // 2, "lost transient negative depth")
    require(controls["wall_leak"]["drift_step"] == steps // 2, "lost transient wall leak")
    require(controls["infinite_qy"]["first_nonfinite_component"] == 2, "lost qy failure index")
    require(controls["infinite_qy"]["first_nonfinite_step"] == steps, "lost last-step failure")
    require(controls["two_nonfinite_values"]["nonfinite_count"] == 2, "incomplete count after failure")
    return result


def main():
    case = ROOT / "validation/cases/l07-robustesse/case.toml"
    case_data = tomllib.loads(case.read_text())
    setup = case_data["setup"]
    require(
        (setup["draws"], setup["cells_x"], setup["cells_y"], setup["steps"]) == (200, 48, 48, 2000)
        and setup["cell_size_m"] == 0.25
        and setup["scheme_config"] == "order1"
        and setup["precision"] == "double"
        and setup["boundaries"] == "wall"
        and setup["draw_generator"] == "lcg32-grid-v1"
        and setup["cfl"] == 0.9,
        "registered setup differs from the proof and replay",
    )
    require(
        [metric["name"] for metric in case_data["metric"]]
        == ["min-depth", "non-finite-count", "volume-drift"]
        and case_data["family"] == "exact-invariant"
        and case_data["status"] == "draft",
        "registered evidence definition differs from the preview",
    )
    archived_path = REPRO / "results.json"
    archived = json.loads(archived_path.read_text())["l07"]
    require(setup["random_seed"] == archived["seed"], "archived seed differs from the draft")
    bounds = candidate_bounds(setup)
    result, volumes = replay(setup, bounds["volume-drift"]["max"], archived)
    verified = verify_results(result, volumes, bounds, setup)
    sources = [
        case, REPRO / "README.md", REPRO / "verify.py", archived_path,
        ROOT / case_data["model"], ROOT / "docs/science/protocol.md",
        HERE.parent / "seuils/CHALLENGE-SEUILS-2.md", HERE / "replay.c", HERE / "verify.py",
    ]
    print(json.dumps({
        "evidence": "pre-engine synthetic metric replay",
        "sources_sha256": {str(path.relative_to(ROOT)): inputs.digest(path.read_bytes()) for path in sources},
        "corpus_sha256": archived["corpus_sha256"],
        "setup": setup,
        "candidates": bounds,
        "replay": verified,
    }, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()

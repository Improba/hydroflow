"""Rebuild the order comparison from its archive without running the prototype."""

import argparse
import gzip
import json
from pathlib import Path

from analysis import controls, reduce
from inputs import checked, require

ARCHIVES = ("inputs.json.gz", "engine.json.gz", "analysis-inputs.json.gz")


def verify_initial_controls(outcomes):
    message = "observed initial fields differ from the input"
    require(outcomes == {"wrong-initial-discharge-bits": message, "permuted-initial-depth": message},
            "native initial-state controls did not record both expected rejections")


def cell(value):
    return "unavailable" if value is None else f"{value:.7g}"


def table(result):
    rows = ["# D1 order trial error and kernel cost", "", f"Numerical screen **{result['verdict']}**.", "",
            "| Case | Fine O1 | Coarse O2 | Observable | O1 | O2 | O2 / O1 | Criterion |",
            "|---|---:|---:|---|---:|---:|---:|---|"]
    for row in result["comparisons"]:
        case = {"a12": "A12", "l10": "L10", "cordoba": "Córdoba startup"}[row["case"]]
        fine, coarse = row["fine"], row["coarse"]
        if case == "Córdoba startup":
            fine, coarse = "996 × 27", "332 × 9"
        units = {"order-depth": "m²" if case == "A12" else "m³", "order-discharge-x": "m⁴/s",
                 "order-discharge-y": "m⁴/s"}
        values = {f"{name.removeprefix('order-')} L1 ({units[name]})": v for name, v in row["errors"].items()}
        values["Median kernel (ms)"] = row["cost"]
        for measure, value in values.items():
            a = b = ratio = None
            passed = "unavailable"
            if value is not None:
                scale = 1e6 if measure == "Median kernel (ms)" else 1
                a, b = value["first"] / scale, value["second"] / scale
                ratio = value["ratio_second_over_first"]
                passed = "pass" if value["passed"] else "fail"
            rows.append(f"| {case} | {fine} | {coarse} | {measure} | {cell(a)} | {cell(b)} | "
                        f"{cell(ratio)} | {passed} |")
    rows.extend(["", "## Observed convergence", "",
                 "| Case | Method | Quantity | Errors from coarse to fine | Adjacent slopes | Minimum |",
                 "|---|---|---|---|---|---:|"])
    for case, methods in result["series"].items():
        for method, quantities in methods.items():
            for name, value in quantities.items():
                errors = ", ".join(map(cell, value["errors"]))
                slopes = ", ".join(map(cell, value["slopes"])) if value["slopes"] else "unavailable"
                label = "O1" if method == "first" else "O2"
                quantity = name.removeprefix("order-")
                rows.append(f"| {case.upper()} | {label} | {quantity} | {errors} | {slopes} | "
                            f"{value['threshold']} |")
    lab = result["cordoba_startup"]
    rows.extend(["", "## Córdoba experiment 1 startup", "", "Steady stage score unavailable.", "",
                 "| Configuration | Bed MAE (m) | Maximum bed error (m) | Mass residual (m³) |",
                 "|---|---:|---:|---:|"])
    for name, row in lab["bed_representation"].items():
        run = result["runs"].get(name)
        mass = run["volume"]["signed_residual_m3"] if run else None
        rows.append(f"| {name} | {cell(row['mean_abs_m'])} | {cell(row['max_abs_m'])} | {cell(mass)} |")
    rows.extend(["",
                 "| Final field comparison | Grid | Depth (m) | X discharge (m²/s) | Y discharge (m²/s) |",
                 "|---|---:|---:|---:|---:|"])
    labels = {"fine_o1_vs_reference": "O1 vs reference restricted by 2",
              "coarse_o2_vs_reference": "O2 vs reference restricted by 6",
              "restricted_o1_vs_reference": "O1 restricted by 3 vs reference restricted by 6",
              "coarse_o2_vs_restricted_o1": "O2 vs O1 restricted by 3"}
    for key, row in lab["field_gaps"].items():
        if row is not None:
            rows.append(f"| {labels[key]} | {row['nx']} × {row['ny']} | {cell(row['h'])} | "
                        f"{cell(row['qx'])} | {cell(row['qy'])} |")
        else:
            rows.append(f"| {labels[key]} | unavailable | unavailable | unavailable | unavailable |")
    rows.extend(["", "The reference uses the 1992 × 54 first-order numerical solution.",
                 "The four field comparisons report maximum absolute differences.",
                 "Córdoba bed ordinates and forcing derive from the [ROLLER v.2 dataset]"
                 "(https://doi.org/10.5281/zenodo.10581318) by Francisco Nicolás Cantero-Chinchilla and "
                 "Óscar Castro-Orgaz under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)."])
    if result["problems"] or result["failures"]:
        rows.extend(["", "## Findings", ""])
        rows.extend(f"- {item}" for item in result["problems"] + result["failures"])
    return "\n".join(rows) + "\n"


def replay(directory):
    manifest = json.loads((directory / "manifest.json").read_bytes())
    names = (*ARCHIVES, "protocol.md")
    payload = {}
    for name in names:
        content = (directory / name).read_bytes()
        checked(content, manifest["archive_sha256"][name], name)
        if name.endswith(".gz"):
            data = gzip.decompress(content)
            payload[name] = json.loads(checked(data, manifest["payload_sha256"][name], name))
    batch, driver, metadata = (payload[name] for name in ARCHIVES)
    require(manifest["controls"] == controls(batch), "control results differ from the run manifest")
    verify_initial_controls(manifest["native_initial_controls"])
    result = reduce(batch, metadata, driver)
    result["provenance"] = manifest
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="emit the full numerical summary")
    arguments = parser.parse_args()
    result = replay(Path(__file__).resolve().parent)
    if arguments.json:
        print(json.dumps(result, indent=2, ensure_ascii=False, allow_nan=False))
    else:
        print(table(result), end="")

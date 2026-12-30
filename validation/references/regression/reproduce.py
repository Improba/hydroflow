#!/usr/bin/env python3
"""Verify the frozen scientific runs and extract their final trace records."""

import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import tempfile
import tomllib


ARCHIVES = Path(__file__).resolve().parent
ROOT = ARCHIVES.parents[2]
REPORT = "validation/reports/gates/d1/threads/standard.json"
REPORT_SHA256 = "9b2a5fa5f66e7a076c72652e6374f5b07a5c24ca02aedf1f23113037fdcd2f11"
REVISION = "1e54e90be6cd9dcf87db8dc8ec4bf1b88f5b4bc7"
CASES = (
    (
        "r01-circular-dam-break",
        "a04-symetries",
        "5507d2b8641678ff571dd6b9d709ad44fb14fac9c454e419c0683ee2375cc381",
    ),
    (
        "r02-dry-bed-dam-break",
        "a06-rupture-fond-sec",
        "5521a77b7d3afbdb6616b69ac398073f74f71f0b64df6fe5879d223b3a17c26e",
    ),
)
HEADER = struct.Struct("<Qd")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def file_digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def studies(setup):
    if setup["grid"] == "square":
        nx, ny = setup["cells_x"], setup["cells_y"]
        dx = setup["cell_size_m"]
        radius = setup["disk_radius_m"] / dx
        cx, cy = (nx - 1) / 2, (ny - 1) / 2
        depth = [
            setup["disk_depth_m"]
            if (i - cx) ** 2 + (j - cy) ** 2 < radius**2
            else setup["outer_depth_m"]
            for j in range(ny)
            for i in range(nx)
        ]
        yield f"square-{nx}", study(nx, ny, dx, setup, depth, {"steps": setup["steps"]})
        return
    require(setup["grid"] == "strip", "unexpected archived grid")
    cells, rows = setup["cells_along"], setup["rows_across"]
    dx = setup["domain_length_m"] / cells
    stop = {"time": setup["final_time_s"]}
    for direction, nx, ny in [("x", cells, rows), ("y", rows, cells)]:
        depth = [
            setup["depth_left_m"]
            if ((i if direction == "x" else j) + 0.5) * dx < setup["dam_position_m"]
            else setup["depth_right_m"]
            for j in range(ny)
            for i in range(nx)
        ]
        yield f"{direction}-{cells}", study(nx, ny, dx, setup, depth, stop)


def study(nx, ny, dx, setup, depth, stop):
    # The byte encoding is checked against the study SHA-256 from the scientific report.
    # Python and Rust spell small decimal exponents differently.
    data = {
        "schema_version": 1,
        "nx": nx,
        "ny": ny,
        "dx": dx,
        "dy": dx,
        "gravity": setup.get("gravity_m_s2", 9.81),
        "cfl": setup["cfl"],
        "dry_depth": setup["dry_depth_threshold_m"],
        "bed": [0.0] * (nx * ny),
        "h": depth,
        "qx": [0.0] * (nx * ny),
        "qy": [0.0] * (nx * ny),
        "stop": stop,
    }
    encoded = json.dumps(data, separators=(",", ":"), allow_nan=False)
    return encoded.replace('"dry_depth":1e-06', '"dry_depth":1e-6').encode()


def replay(cli, scratch, name, study_bytes, run):
    require(digest(study_bytes) == run["study_sha256"], f"{name}: study digest mismatch")
    require(run["threads"] == 1, f"{name}: expected the default single worker")
    study_path = scratch / f"{name}.json"
    out_dir = scratch / name
    study_path.write_bytes(study_bytes)
    result = subprocess.run(
        [cli, "verify-2d", study_path, out_dir],
        check=True,
        capture_output=True,
        timeout=30,
    )
    summary = json.loads(result.stdout)
    require(summary["steps"] == run["steps"], f"{name}: step count mismatch")
    require(summary["elapsed_s"] == run["elapsed_s"], f"{name}: final time mismatch")
    trace = out_dir / "trace.bin"
    require(file_digest(trace) == run["trace_sha256"], f"{name}: full trace digest mismatch")
    record_size = HEADER.size + 24 * run["nx"] * run["ny"]
    require(trace.stat().st_size == record_size * (run["steps"] + 1), f"{name}: trace shape mismatch")
    with trace.open("rb") as stream:
        stream.seek(-record_size, 2)
        final = stream.read(record_size)
    require(
        HEADER.unpack_from(final) == (run["steps"], run["elapsed_s"]),
        f"{name}: final header mismatch",
    )
    return final


def extract(cli):
    report_path = ROOT / REPORT
    require(file_digest(report_path) == REPORT_SHA256, "scientific report digest mismatch")
    report = json.loads(report_path.read_bytes())
    require(report["commit"] == REVISION and not report["worktree_dirty"], "wrong scientific revision")
    require(report["profile"] == "standard" and report["scientific_evidence"], "wrong scientific profile")
    require(report["xtask_build_inputs_verified"], "scientific runner input verification missing")
    require(file_digest(cli) == report["cli_sha256"], "frozen CLI digest mismatch")

    artifacts = {}
    with tempfile.TemporaryDirectory(prefix="regression-", dir=ROOT / ".work") as tmp:
        for case_id, science_id, science_sha256 in CASES:
            source = ROOT / "validation/cases" / science_id / "case.toml"
            science_bytes = source.read_bytes()
            require(digest(science_bytes) == science_sha256, f"{science_id}: science case digest mismatch")
            evidence = next(case for case in report["cases"] if case["id"] == science_id)
            require(
                evidence["verdict"] == "pass" and evidence["thresholds"],
                f"{science_id}: scientific thresholds did not pass",
            )
            archived_runs = []
            setup = tomllib.loads(science_bytes.decode())["setup"]
            for (name, study_bytes), run in zip(studies(setup), evidence["runs"], strict=True):
                require(name == run["run_id"], f"{science_id}: archived run identity mismatch")
                final = replay(cli, Path(tmp), name, study_bytes, run)
                artifacts[Path(case_id) / f"{name}.f64le"] = final
                fields = ["run_id", "nx", "ny", "steps", "elapsed_s", "study_sha256", "trace_sha256"]
                archived_runs.append({
                    key: run[key] for key in fields
                } | {
                    "final_sha256": digest(final),
                })
            manifest = {
                "format": 1,
                "regression_case": case_id,
                "scientific_case": science_id,
                "scientific_case_sha256": science_sha256,
                "commit": report["commit"],
                "report_path": REPORT,
                "report_sha256": REPORT_SHA256,
                "engine_sha256": report["engine_sha256"],
                "cli_sha256": report["cli_sha256"],
                "toolchain": report["toolchain"],
                "scheme_config": setup["scheme_config"],
                "precision": setup["precision"],
                "threads": 1,
                "runs": archived_runs,
            }
            artifacts[Path(case_id) / "provenance.json"] = (json.dumps(manifest, indent=2) + "\n").encode()
    return artifacts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True, help="frozen scientific release CLI")
    parser.add_argument("--out", type=Path, help="new directory for output (default: verify the archives)")
    args = parser.parse_args()
    artifacts = extract(args.cli.resolve(strict=True))
    if args.out:
        args.out.mkdir()
    for path, data in artifacts.items():
        target = (args.out or ARCHIVES) / path
        if args.out:
            target.parent.mkdir(exist_ok=True)
            target.write_bytes(data)
        else:
            require(target.read_bytes() == data, f"{path}: archived bytes differ")
        print(f"{digest(data)}  {path}")


if __name__ == "__main__":
    main()

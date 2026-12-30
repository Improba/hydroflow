"""Build the pinned production one-step oracle, check walls, and compare native output.

Run with no arguments to create the pre-candidate control report. An optional
--candidate JSON file contains the same six fields as the production observation.
The three cell arrays have 32 entries in southwest-first row-major order.
"""

import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
REVISION = "79be39a1f524ee76336fbf45841c0ce94f101b96"
BUILD_INPUTS = (
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "crates/hydroflow-engine",
    "crates/hydroflow-model",
)
NX, NY = 8, 4
GRAVITY = 1.0
TOLERANCE = 1e-12
ARRAYS = ("h", "qx", "qy")
IMPULSES = ("impulse_x", "impulse_y")


def production():
    """Compile against the exact artifact paths emitted by the isolated Cargo build."""
    subprocess.run(
        ["git", "diff", "--quiet", REVISION, "--", *BUILD_INPUTS], cwd=ROOT, check=True
    )
    work = ROOT / ".work" / "d1"
    work.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / ".work" / "d1-target"), CARGO_BUILD_JOBS="1")
    build = subprocess.run(
        [
            "nice", "-n", "15", "cargo", "build", "--locked", "--offline",
            "--profile", "ci", "--message-format=json", "-p", "hydroflow-engine",
        ],
        cwd=ROOT, env=env, stdout=subprocess.PIPE, text=True, check=True,
    )
    wanted = {"hydroflow_engine", "hydroflow_model"}
    artifacts = {}
    for line in build.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "compiler-message":
            print(message["message"].get("rendered") or message["message"]["message"], file=sys.stderr)
        if message["reason"] != "compiler-artifact" or message["target"]["name"] not in wanted:
            continue
        name = message["target"]["name"]
        libraries = [Path(filename) for filename in message["filenames"] if filename.endswith(".rlib")]
        if len(libraries) != 1 or name in artifacts:
            raise ValueError(f"expected a unique Cargo library artifact for {name}")
        artifacts[name] = libraries[0]
    if artifacts.keys() != wanted:
        raise ValueError(f"missing Cargo artifacts: {wanted - artifacts.keys()}")

    binary = work / "d1_oracle"
    arguments = [
        "nice", "-n", "15", "rustc", "--edition", "2024",
        str(Path(__file__).with_suffix(".rs")), "-o", str(binary),
    ]
    for directory in sorted({path.parent for path in artifacts.values()}):
        arguments.extend(("-L", f"dependency={directory}"))
    for name in sorted(artifacts):
        arguments.extend(("--extern", f"{name}={artifacts[name]}"))
    subprocess.run(arguments, cwd=ROOT, env=env, check=True)
    return json.loads(subprocess.check_output([binary], cwd=ROOT, text=True))


def _number(value):
    return type(value) in (int, float) and math.isfinite(value)


def _values(observation, field):
    value = observation[field]
    count = NX * NY if field in ARRAYS else 1
    values = value if field in ARRAYS else [value]
    if not isinstance(values, list) or len(values) != count or not all(map(_number, values)):
        raise ValueError(f"{field} must have {count} finite numeric value(s)")
    return values


def _check(reference, observed):
    errors = [abs(actual - expected) for expected, actual in zip(reference, observed, strict=True)]
    scaled = [error / max(1.0, abs(expected)) for error, expected in zip(errors, reference, strict=True)]
    worst = max(range(len(scaled)), key=scaled.__getitem__)
    return {
        "passed": scaled[worst] <= TOLERANCE,
        "max_scaled_error": scaled[worst],
        "max_absolute_error": max(errors),
        "worst_index": worst,
        "reference": reference[worst],
        "observed": observed[worst],
    }


def compare(oracle, candidate):
    """Compare native solver output to the production observation at the protocol cutoff."""
    fields = {
        field: _check(_values(oracle, field), _values(candidate, field))
        for field in ("dt", *ARRAYS, *IMPULSES)
    }
    return {
        "passed": all(result["passed"] for result in fields.values()),
        "tolerance": TOLERANCE,
        "fields": fields,
    }


def wall_impulses(dt, *, hydrostatic_only=False):
    """Integrate reflected Riemann fluxes over the four unit-spaced walls."""
    def face_flux(i, j, q_normal):
        h = 1.0 + 0.02 * i + 0.01 * j
        pressure = 0.5 * GRAVITY * h**2
        if hydrostatic_only:
            return pressure
        u = q_normal / h
        speed = math.sqrt(GRAVITY * h) + abs(u)
        # In the outward frame, the right trace mirrors the left trace.
        # Speeds are -speed,+speed and the discharge jump is -2*q_normal.
        # The resulting HLL normal flux is pressure + q*u + speed*q.
        # Both mass and HLLC tangential flux vanish.
        return pressure + q_normal * (u + speed)

    # Signed impulse on the fluid is the low-wall flux minus the high-wall flux.
    west = [face_flux(0, j, 0.12) for j in range(NY)]
    east = [face_flux(NX - 1, j, 0.04 * (NX - 1 - 3)) for j in range(NY)]
    south = [face_flux(i, 0, 0.03) for i in range(NX)]
    north = [face_flux(i, NY - 1, 0.03 * (NY - 1 - 1)) for i in range(NX)]
    return dict(zip(IMPULSES, (
        dt * math.fsum([*west, *(-flux for flux in east)]),
        dt * math.fsum([*south, *(-flux for flux in north)]),
    ), strict=True))


def controls(oracle):
    """Cross-check momentum against reflected walls and exercise two failure paths."""
    dt, = _values(oracle, "dt")
    reference = wall_impulses(dt)
    negative = wall_impulses(dt, hydrostatic_only=True)
    wall_fields = {key: _check([reference[key]], _values(oracle, key)) for key in IMPULSES}
    negative_fields = {key: _check([reference[key]], [negative[key]]) for key in IMPULSES}

    # A balanced pair of changed qx entries preserves summed impulse but must fail cell checks.
    changed = dict(oracle, qx=oracle["qx"].copy())
    changed["qx"][0] += 1e-6
    changed["qx"][1] -= 1e-6
    identity = compare(oracle, oracle)
    changed_cells = compare(oracle, changed)
    return {
        "passed": (
            identity["passed"]
            and all(result["passed"] for result in wall_fields.values())
            and all(not result["passed"] for result in negative_fields.values())
            and not changed_cells["fields"]["qx"]["passed"]
        ),
        "wall_flux": wall_fields,
        "hydrostatic_only_negative_control": negative_fields,
        "identity": identity,
        "balanced_cell_error_negative_control": changed_cells,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, help="compare a native one-step JSON observation")
    args = parser.parse_args()
    oracle = production()
    checks = controls(oracle)
    report = {
        "revision": REVISION,
        "oracle": oracle,
        "controls": checks,
        "passed": checks["passed"],
    }
    if args.candidate is not None:
        candidate = json.loads(args.candidate.read_text(encoding="utf-8"))
        report["candidate"] = compare(oracle, candidate)
        report["passed"] &= report["candidate"]["passed"]
    print(json.dumps(report, indent=2, allow_nan=False))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())

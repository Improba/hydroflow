"""Verify the reduction order with one intentionally altered, isolated CPU build."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MODULE = Path("crates/hydroflow-engine/src/solver2d/boundary/mod.rs")
GROUPS = ".chunk_by(|a, b| a.cell / Grid::BLOCK == b.cell / Grid::BLOCK)"
DT = 1 / 16


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, why):
    if not condition:
        raise ValueError(why)


def added(terms):
    total = 0.0
    for value in terms:
        total += value
    return total


def write_case(path):
    # The west face of each block's first cell is an outlet of unit width.
    # A short time target fixes dt before either CFL limit could be reached.
    n = 3 * 256
    terms = [1.0, 2.0**-53, 2.0**-53]
    qx = [0.0] * n
    for i, discharge in enumerate(terms):
        qx[i * 256] = -discharge
    study = {
        "schema_version": 1, "nx": 2, "ny": n // 2, "dx": 1.0, "dy": 1.0,
        "gravity": 9.81, "cfl": 0.9, "dry_depth": 1e-6,
        "bed": [0.0] * n, "h": [1.0] * n, "qx": qx, "qy": [0.0] * n,
        "boundaries": {"west": "outflow", "east": "wall", "south": "wall", "north": "wall"},
        "stop": {"time": DT},
    }
    path.write_text(json.dumps(study, allow_nan=False))
    volumes = [value * DT for value in terms]
    forward, reverse = added(volumes), added(reversed(volumes))
    require(forward != reverse, "the arithmetic control is insensitive to addition order")
    return forward, reverse


def build_mutant(work, profile, target, revision):
    # Copy only workspace sources. Keep the original target and checkout untouched.
    names = subprocess.check_output([
        "git", "ls-files", "-z", "--", "crates", "xtask", "Cargo.toml", "Cargo.lock",
        "rust-toolchain.toml", "data/manifest.toml", "docs/science/models/shallow-water-2d.md",
        "docs/science/limits.md", "docs/science/validation.md",
        "validation/reports/gates/d1/evidence/etendu.json",
    ]).decode().split("\0")
    for name in filter(None, names):
        source = ROOT / name
        require(source.is_file() and source.resolve() == source, f"invalid workspace file {name}")
        destination = work / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
    file = work / MODULE
    ordinary = file.read_text()
    require(ordinary.count(GROUPS) == 1, "expected one boundary block combination")
    file.write_text(ordinary.replace(GROUPS, GROUPS + ".rev()"))
    subprocess.run([
        "cargo", "build", "--frozen", "--quiet", "--profile", profile,
        "-p", "hydroflow-cli", "--target-dir", target,
    ], cwd=work, env=dict(os.environ, HYDROFLOW_BUILD_COMMIT=revision), check=True)
    name = {"dev": "debug", "test": "debug", "bench": "release"}.get(profile, profile)
    return target / name / "hydroflow"


def solve(cli, study, destination, workers):
    command = [cli, "verify-2d", study, destination, "--threads", str(workers)]
    summary = json.loads(subprocess.check_output(command))
    require(summary["requested_threads"] == summary["effective_threads"] == workers,
            "incorrect worker accounting")
    require(summary["steps"] == 1 and summary["elapsed_s"] == DT, "unexpected clock")
    trace = (destination / "trace.bin").read_bytes()
    require(len(trace) == 2 * (16 + 24 * 768), "unexpected trace length")
    return trace, summary["boundary_balance"]


def compare(cli, study, other):
    # Use the same verifier and comparison function as L08 itself.
    command = [cli.with_name("xtask"), "check-worker-identity", study, cli, other]
    return subprocess.run(command, capture_output=True, text=True, check=False)


def main(cli, profile):
    os.chdir(ROOT)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")).absolute() / "reduction-control"
    (ROOT / ".work").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / ".work", prefix="reduction-") as directory:
        work = Path(directory)
        study = work / "probe.json"
        forward, reverse = write_case(study)
        one = solve(cli, study, work / "one", 1)
        eight = solve(cli, study, work / "eight", 8)
        positive = compare(cli, study, cli)
        require(positive.returncode == 0 and one == eight,
                f"unaltered worker-count identity failed: {positive.stderr}")
        require(one[1]["outflow_m3"] == forward, "unexpected reference outflow")
        mutant = build_mutant(work, profile, target, revision)
        altered = solve(mutant, study, work / "altered", 8)
        require(altered[1]["outflow_m3"] == reverse, "the altered build missed the reverse sum")
        require(one[0] == altered[0], "the control changed the physical fields")
        negative = compare(cli, study, mutant)
        require(negative.returncode == 1 and
                negative.stderr.strip() == "xtask : worker identity: boundary ledger differs",
                f"reversed order did not trigger the expected identity failure: {negative.stderr}")
        record = {
            "control": "reverse-block-combination", "reference_commit": revision,
            "scientific_evidence": False, "workers": [1, 8], "mutant_workers": 8,
            "study_sha256": digest(study), "reference_cli_sha256": digest(cli),
            "test_copy_cli_sha256": digest(mutant), "source_sha256": digest(ROOT / MODULE),
            "test_copy_source_sha256": digest(work / MODULE),
            "shared_trace_sha256": hashlib.sha256(one[0]).hexdigest(),
            "expected_order_m3": forward.hex(), "reversed_order_m3": reverse.hex(),
            "reference_balance": one[1], "reversed_balance": altered[1],
            "xtask_sha256": digest(cli.with_name("xtask")),
            "ordinary_identity_exit": positive.returncode, "mutant_identity_exit": negative.returncode,
            "mutant_identity_reason": negative.stderr.strip(),
        }
    print(json.dumps(record, sort_keys=True, allow_nan=False))


if __name__ == "__main__":
    main(Path(sys.argv[1]).absolute(), sys.argv[2])

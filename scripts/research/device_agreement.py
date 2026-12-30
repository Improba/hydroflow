"""Generate CPU fields and compare independent D5 backend archives at the frozen sample times."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
if __package__:
    from . import oracle_errors as errors
else:
    sys.path.insert(0, str(HERE))
    import oracle_errors as errors

MATRIX = ROOT / "validation/cases/l08-identite-fils/device-agreement.toml"
PROOF = ROOT / "validation/reports/gates/d5"
PINS = PROOF / "cpu-oracle.json"
TIMING = PROOF / "cpu-timing.json"
PROTOCOL = "83c8a80d5bd67555d9acd0e985fb493fbf2d04f2"
CONFIG = tomllib.loads(MATRIX.read_text())
STANDARD = CONFIG["standard"]
ALL = STANDARD + CONFIG["etendu_additions"]
EXAMPLES = CONFIG["examples"]
require = errors.require


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    def unique(pairs):
        record = dict(pairs)
        require(len(record) == len(pairs), "duplicate JSON key")
        return record

    require(path.is_file() and not path.is_symlink() and path.stat().st_size <= 2**23,
            f"missing or invalid {path.name}")
    result = json.loads(path.read_bytes(), object_pairs_hook=unique)
    json.dumps(result, allow_nan=False)
    return result


def write(path, value):
    data = json.dumps(value, indent=2, allow_nan=False, sort_keys=True)
    with path.open("x") as stream:
        stream.write(data + "\n")


def identity(key, record):
    """Include the external schedule as part of the L02 problem."""
    if key.startswith("l02-"):
        return record["input_sha256"], record["schedule_sha256"]
    return (record["input_sha256"],)


def fields(folder, key, record):
    path = folder / f"{key}.npy"
    require(path.is_file() and not path.is_symlink() and path.stat().st_size < 2**30,
            f"missing or invalid {key} fields")
    require(digest(path) == record["fields_sha256"], f"{key} field digest mismatch")
    values = np.load(path, mmap_mode="r", allow_pickle=False)
    require(isinstance(values, np.memmap) and values.dtype == np.dtype("<f8")
            and values.flags.c_contiguous and values.offset + values.nbytes == path.stat().st_size,
            f"invalid {key} array encoding")
    return values


def freeze(folder):
    archive = read(folder / "manifest.json")
    require(archive["target"] == "cpu" and archive["precision"] == "f64", "wrong reference backend")
    require(archive["matrix_sha256"] == digest(MATRIX), "changed comparison matrix")
    require(set(archive["cases"]) == set(ALL), "incomplete reference")
    cases = {}
    for key in ALL:
        meta = archive["cases"][key]
        item = {k: meta[k] for k in ("input_sha256", "fields_sha256", "steps", "workers", "nx", "ny")}
        if key.startswith("l02-"):
            item["schedule_sha256"] = meta["schedule_sha256"]
        item["frames"] = len(meta["times"])
        cases[key] = item
    return {
        "protocol": PROTOCOL, "matrix_sha256": digest(MATRIX),
        "d1_lock_sha256": digest(ROOT / "validation/cases.lock"),
        "timing_sha256": digest(TIMING), "manifest_sha256": digest(folder / "manifest.json"),
        "cli_sha256": archive["executable_sha256"], "cpu_commit": archive["commit"], "cases": cases,
    }


def generate(args):
    if __package__:
        from . import oracle_examples, oracle_traces
    else:
        import oracle_examples
        import oracle_traces
    timing = read(TIMING)
    require(digest(args.cli) == timing["binaries_sha256"]["plain"]["hydroflow"],
            "expected the measured plain release CLI")
    require(not subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT),
            "generate in a clean checkout")
    subprocess.run(["git", "diff", "--exit-code", PROTOCOL, "--", MATRIX.relative_to(ROOT)],
                   cwd=ROOT, check=True)
    args.output.mkdir()
    inputs = args.output / "inputs"
    subprocess.run([args.xtask.resolve(), "oracle-inputs", inputs.resolve()], cwd=ROOT, check=True)
    cases = oracle_traces.export(args.cli, inputs, args.output, [k for k in ALL if k not in EXAMPLES])
    cases.update(oracle_examples.export(args.scaling, args.output))
    for key in ALL:
        meta = cases[key]
        if key.startswith("l02-"):
            meta["schedule_sha256"] = meta["provenance"]["schedule_sha256"]
        meta["fields_sha256"] = digest(args.output / f"{key}.npy")
        values = fields(args.output, key, meta)
        check = errors.compare(key, values, values, meta, meta, CONFIG["limits"])
        require(check["passed"], f"{key}: CPU failed independent checks {check['gates']}")
    require(digest(args.cli) == timing["binaries_sha256"]["plain"]["hydroflow"], "CPU executable changed")
    write(args.output / "manifest.json", {
        "target": "cpu", "precision": "f64", "commit": timing["commit"],
        "executable_sha256": digest(args.cli), "matrix_sha256": digest(MATRIX), "cases": cases,
    })
    write(args.output / "pins.json", freeze(args.output))


def evaluate(reference, candidate, pins, profile, target, precision):
    require(freeze(reference) == pins, "CPU reference differs from independent pins")
    original = read(reference / "manifest.json")
    attempted = read(candidate / "manifest.json")
    require(attempted["target"] == target and attempted["precision"] == precision,
            "candidate target or precision mismatch")
    require(attempted["matrix_sha256"] == pins["matrix_sha256"], "candidate matrix mismatch")
    require(re.fullmatch("[0-9a-f]{40}", attempted["commit"])
            and re.fullmatch("[0-9a-f]{64}", attempted["executable_sha256"]), "missing candidate provenance")
    selected = STANDARD if profile == "standard" else ALL
    require(set(attempted["cases"]) in (set(selected), set(ALL)), "wrong candidate case inventory")
    results = {}
    for key in selected:
        meta, trial = original["cases"][key], attempted["cases"][key]
        require(identity(key, meta) == identity(key, trial), f"{key} input mismatch")
        with np.errstate(over="raise", divide="raise", invalid="raise"):
            results[key] = errors.compare(key, fields(reference, key, meta), fields(candidate, key, trial),
                                          meta, trial, CONFIG["limits"])
    return {
        "status": "pass" if all(item["passed"] for item in results.values()) else "fail",
        "candidate_commit": attempted["commit"], "executable_sha256": attempted["executable_sha256"],
        "candidate_manifest_sha256": digest(candidate / "manifest.json"),
        "reference_manifest_sha256": pins["manifest_sha256"], "cases": results,
    }


def attempt(reference, candidate, pins, profile, target, precision):
    result = dict(profile=profile, target=target, precision=precision)
    try:
        require(profile in ("standard", "etendu"), "unknown profile")
        require(target in ("cpu", "gpu", "control") and precision in ("f32", "f64"), "unsupported backend")
        if target == "gpu":
            require(reference.resolve() != candidate.resolve(), "CPU reference cannot be a GPU run")
        result.update(evaluate(reference, candidate, pins, profile, target, precision))
    except (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError,
            ArithmeticError, EOFError) as e:
        result.update(status="refused", reason=str(e))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="action", required=True)
    build = modes.add_parser("reference")
    for option in ("cli", "xtask", "scaling", "output"):
        build.add_argument("--" + option, type=Path, required=True)
    score = modes.add_parser("compare")
    for option in ("target", "precision", "profile"):
        score.add_argument("--" + option, required=True)
    for option in ("reference", "candidate", "report"):
        score.add_argument("--" + option, type=Path, required=True)
    args = parser.parse_args()
    if args.action == "reference":
        generate(args)
        return 0
    try:
        report = attempt(args.reference, args.candidate, read(PINS), args.profile,
                         args.target, args.precision)
    except (ValueError, OSError) as exc:
        report = dict(profile=args.profile, target=args.target, precision=args.precision,
                      status="refused", reason=str(exc))
    write(args.report, report)
    return {"pass": 0, "fail": 1, "refused": 2}[report["status"]]


if __name__ == "__main__":
    sys.exit(main())

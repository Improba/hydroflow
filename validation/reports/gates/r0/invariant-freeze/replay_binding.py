"""Refresh and replay the final A11 binding in L08 without altering archived controls."""

import argparse
import hashlib
import json
import re
import runpy
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
L08_PATH = Path("validation/cases/l08-identite-fils/case.toml")
A11_PATH = Path("validation/cases/a11-thacker-plan/case.toml")
INITIALIZER = Path("validation/references/analytic/thacker_planar.py")
LOCK_PATH = Path("validation/cases.lock")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def file_digest(path):
    return hashlib.sha256((ROOT / path).read_bytes()).hexdigest()


def lock_digest(path):
    suffix = f"  {path.as_posix()}"
    matches = [
        line[:-len(suffix)]
        for line in (ROOT / LOCK_PATH).read_text(encoding="utf-8").splitlines()
        if line.endswith(suffix)
    ]
    require(len(matches) == 1, f"Expected exactly one lock entry for {path}")
    return matches[0]


def check_target(l08):
    setup = l08["setup"]
    require(setup["replayed_case"] == A11_PATH.parent.name, "Unexpected A11 replay ID")
    require(setup["replayed_case_path"] == A11_PATH.as_posix(), "Unexpected A11 replay path")
    require(setup["initializer_path"] == INITIALIZER.as_posix(), "Unexpected A11 initializer path")
    a11 = tomllib.loads((ROOT / A11_PATH).read_text(encoding="utf-8"))
    require(a11["id"] == setup["replayed_case"], "A11 case ID differs from the L08 target")
    require(a11["setup"]["reference_module"] == INITIALIZER.stem, "A11 setup uses a different initializer")
    return a11


def refresh(text, digests):
    for key, digest in digests.items():
        pattern = rf'^{key} = "[0-9a-f]{{64}}"$'
        text, count = re.subn(pattern, f'{key} = "{digest}"', text, flags=re.MULTILINE)
        require(count == 1, f"Expected exactly one existing digest in L08: {key}")
    require(
        all(tomllib.loads(text)["setup"][key] == digest for key, digest in digests.items()),
        "L08 digest fields are outside setup",
    )
    (ROOT / L08_PATH).write_text(text, encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--refresh", action="store_true", help="Refresh L08 digests before locking")
    mode.add_argument("--draft", action="store_true", help="Replay a draft L08 without an A11 lock entry")
    args = parser.parse_args()
    l08_text = (ROOT / L08_PATH).read_text(encoding="utf-8")
    l08 = tomllib.loads(l08_text)
    a11 = check_target(l08)
    digests = {
        "replayed_case_sha256": file_digest(A11_PATH),
        "initializer_sha256": file_digest(INITIALIZER),
    }
    for reference in a11["reference"].get("files", []):
        path = Path(reference["path"])
        require(path.is_relative_to("validation/references") and ".." not in path.parts,
                f"Unexpected A11 reference path: {path}")
        require(file_digest(path) == reference["sha256"], f"A11 reference digest mismatch: {path}")
    if args.refresh:
        refresh(l08_text, digests)
        print(digests["replayed_case_sha256"])
        return

    if args.draft:
        require(l08["status"] == "draft", "Draft mode requires a draft L08")
    else:
        require(a11["status"] == l08["status"] == "ready", "Both A11 and L08 must be ready")
        for path, digest in ((A11_PATH, digests["replayed_case_sha256"]), (L08_PATH, file_digest(L08_PATH))):
            require(lock_digest(path) == digest, f"Lock digest mismatch for {path}")

    archived = runpy.run_path(str(HERE.parent / "reproducibility/verify.py"))
    print(json.dumps({"lock_checked": not args.draft, "l08": archived["check_l08"]()}, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError) as exc:
        sys.exit(f"L08 binding rejected: {exc}")

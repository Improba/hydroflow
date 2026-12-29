"""Replay a status-only promotion on a disposable corpus. Emit diagnostic JSON on stdout."""

from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[5]
BIN = ROOT / ".work/readiness/target/debug/xtask"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(root):
    return subprocess.run(
        [BIN, "--root", root, "--no-git", "check"], text=True, capture_output=True, check=False
    )


def audit(root):
    for directory in ("docs", "data", "validation"):
        skip = shutil.ignore_patterns("cache") if directory == "data" else None
        shutil.copytree(ROOT / directory, root / directory, symlinks=True, ignore=skip)
    baseline = check(root)
    if baseline.returncode:
        raise RuntimeError(baseline.stderr)
    cases = {}
    subtotals = Counter()
    for path in sorted(root.glob("validation/cases/*/case.toml")):
        case = tomllib.loads(path.read_text())
        if case["status"] != "draft":
            raise ValueError(f"{path.parent.name} already {case['status']}")
        missing = [m["name"] for m in case["metric"]
                   if not any(t["config"] == "order1" for t in m.get("threshold", []))]
        cases[case["id"]] = dict(sha256=digest(path), family=case["family"], case_class=case["class"],
                                 missing_order1=missing, covers=case["verification"]["covers"], issues=[])
        subtotals[(case["family"], case["class"])] += 1
        updated, count = re.subn(r'^status = "draft"$', 'status = "ready"', path.read_text(), flags=re.M)
        if count != 1:
            raise ValueError(path)
        path.write_text(updated)
    promoted = check(root)
    if promoted.returncode != 1:
        raise RuntimeError(promoted.stderr)
    messages = []
    other = []
    lock = []
    for line in promoted.stderr.splitlines():
        match = re.fullmatch(r"validation/cases/([^/]+)/case.toml : (.+)", line)
        if match:
            name, detail = match.groups()
            if detail not in messages:
                messages.append(detail)
            cases[name]["issues"].append(messages.index(detail))
        elif line.startswith("validation/cases.lock : "):
            lock.append(line.removeprefix("validation/cases.lock : "))
        else:
            other.append(line)
    return dict(baseline_exit=baseline.returncode, hypothetical_exit=promoted.returncode,
                classes={"/".join(k): v for k, v in sorted(subtotals.items())}, cases=cases,
                issue_dictionary=messages, lock_messages=lock, other_messages=other)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        json.dump(audit(Path(temp)), sys.stdout, ensure_ascii=False, indent=1)
        print()

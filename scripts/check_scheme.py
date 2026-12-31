"""Run the smoke corpus with an optional scheme at the first-order thresholds.

The misses listed here are measured results, explained in the sheet of the scheme. Any other
miss fails the check. So does a listed one that now passes: update the list and the sheet.
"""
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
MISSES = {
    "staggered": {
        "a07-bosse-fluviale": {"l1-depth"},
        "a07-bosse-ressaut": {"l1-depth"},
        "a07-bosse-transcritique": {"l1-depth", "outlet-froude"},
        "a09-ecoulement-uniforme": {"velocity-relative-error"},
        "a10-mise-au-repos": {"discharge-relative-error"},
        "a10-mise-au-repos-invariants": {"sign-changes"},
    },
}


def main(scheme):
    expected = MISSES[scheme]
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / os.environ.get("CARGO_PROFILE", "ci")
    report = ROOT / f"validation/reports/partial/smoke--{scheme}.json"
    report.unlink(missing_ok=True)
    os.chdir(ROOT)
    subprocess.run([target / "xtask", "run", "smoke", "--cli", target / "hydroflow", "--scheme", scheme])
    cases = [c for c in json.loads(report.read_bytes())["cases"] if c["status"] == "ready"]
    if len(cases) < len(expected) or not expected.keys() <= {c["id"] for c in cases}:
        sys.exit("The report is incomplete.")
    wrong = 0
    for case in cases:
        missed = {m["name"] for m in case["metrics"] if not all(c["passed"] for c in m["comparisons"])}
        if case["verdict"] not in ("pass", "fail") or missed != expected.get(case["id"], set()):
            wrong += 1
            print(f"{case['id']}: {case['verdict']}, misses {sorted(missed)}. {case['reason'] or ''}")
    if wrong:
        sys.exit(f"{wrong} cases differ from the recorded results of {scheme}.")
    print(f"{len(cases) - len(expected)} of {len(cases)} cases pass with {scheme}. "
          f"{len(expected)} miss a first-order threshold as recorded.")


if __name__ == "__main__":
    if sys.argv[1:] not in [[name] for name in MISSES]:
        sys.exit(f"usage: check_scheme.py {'|'.join(MISSES)}")
    main(sys.argv[1])

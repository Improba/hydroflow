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
        "a09-ecoulement-uniforme": {"velocity-relative-error"},
        "a10-mise-au-repos": {"discharge-relative-error"},
        "a10-mise-au-repos-invariants": {"sign-changes"},
    },
}
# Cases that stop before any measurement, with the end of their recorded reason.
STOPS = {
    "staggered": {
        "a11-thacker-plan": "accepted steps outside 1..=450",
        "a11-thacker-plan-invariants": "accepted steps outside 1..=450",
    },
}


def main(scheme):
    expected, stops = MISSES[scheme], STOPS[scheme]
    recorded = expected.keys() | stops.keys()
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / os.environ.get("CARGO_PROFILE", "ci")
    report = ROOT / f"validation/reports/partial/smoke--{scheme}.json"
    report.unlink(missing_ok=True)
    os.chdir(ROOT)
    subprocess.run([target / "xtask", "run", "smoke", "--cli", target / "hydroflow", "--scheme", scheme])
    cases = [c for c in json.loads(report.read_bytes())["cases"] if c["status"] == "ready"]
    if not recorded <= {c["id"] for c in cases}:
        sys.exit("The report is incomplete.")
    wrong = 0
    for case in cases:
        if case["id"] in stops and case["verdict"] == "execution-error" and case["reason"].endswith(stops[case["id"]]):
            continue
        missed = {m["name"] for m in case["metrics"] if not all(c["passed"] for c in m["comparisons"])}
        if case["id"] in stops or case["verdict"] not in ("pass", "fail") or missed != expected.get(case["id"], set()):
            wrong += 1
            print(f"{case['id']}: {case['verdict']}, misses {sorted(missed)}. {case['reason'] or ''}")
    if wrong:
        sys.exit(f"{wrong} cases differ from the recorded results of {scheme}.")
    print(f"{len(cases) - len(recorded)} of {len(cases)} cases pass with {scheme}. "
          f"{len(expected)} miss a first-order threshold and {len(stops)} stop, as recorded.")


if __name__ == "__main__":
    if sys.argv[1:] not in [[name] for name in MISSES]:
        sys.exit(f"usage: check_scheme.py {'|'.join(MISSES)}")
    main(sys.argv[1])

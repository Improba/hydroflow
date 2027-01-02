"""Run the smoke corpus with an optional scheme at the first-order thresholds.

The misses listed here are measured results, explained in the sheet of the scheme. Any other
miss fails the check. So does a listed one that now passes, or exceeds the largest value given
here: update the list and the sheet.
"""
import json
import os
from pathlib import Path
import subprocess
import sys

from check_smoke import require, smoke_cases

ROOT = Path(__file__).resolve().parents[1]
MISSES = {
    "staggered": {
        "a09-ecoulement-uniforme": {"velocity-relative-error": 3e-3},
        "a10-mise-au-repos": {"discharge-relative-error": 1.3},
        "a10-mise-au-repos-invariants": {"sign-changes": 40},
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
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / os.environ.get("CARGO_PROFILE", "ci")
    report = ROOT / f"validation/reports/partial/smoke--{scheme}.json"
    report.unlink(missing_ok=True)
    os.chdir(ROOT)
    subprocess.run([target / "xtask", "run", "smoke", "--cli", target / "hydroflow", "--scheme", scheme])
    verify(scheme, json.loads(report.read_bytes()))


def verify(scheme, report):
    expected, stops = MISSES[scheme], STOPS[scheme]
    recorded = expected.keys() | stops.keys()
    registered = smoke_cases(report)
    require(recorded <= registered.keys(), "a recorded miss is not a smoke case")
    cases = [c for c in report["cases"] if c["status"] == "ready"]
    wrong = 0
    for case in cases:
        name, verdict, reason = case["id"], case["verdict"], case["reason"] or ""
        if name in stops and verdict == "execution-error" and reason.endswith(stops[name]):
            continue
        failed = [m for m in case["metrics"] if not all(c["passed"] for c in m["comparisons"])]
        missed = {m["name"]: m["value"] for m in failed}
        measured = sorted(m["name"] for m in case["metrics"] if m["comparisons"])
        complete = measured == sorted(m["name"] for m in registered[name]["metric"])
        bounds = expected.get(name, {})
        same = missed.keys() == bounds.keys() and all(missed[m] <= bounds[m] for m in bounds)
        if name in stops or verdict != ("fail" if bounds else "pass") or not (same and complete):
            wrong += 1
            print(f"{name}: {verdict}, misses {missed}. {reason}")
    require(not wrong, f"{wrong} cases differ from the recorded results of {scheme}")
    print(f"{len(cases) - len(recorded)} of {len(cases)} cases pass with {scheme}. "
          f"{len(expected)} miss a first-order threshold and {len(stops)} stop, as recorded.")


if __name__ == "__main__":
    if sys.argv[1:] not in [[name] for name in MISSES]:
        sys.exit(f"usage: check_scheme.py {'|'.join(MISSES)}")
    try:
        main(sys.argv[1])
    except (ValueError, KeyError, OSError) as error:
        sys.exit(f"Scheme verification failed: {error}")

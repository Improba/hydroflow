"""The check of an optional scheme refuses a report that lacks a case or a pass."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from check_scheme import MISSES, STOPS, smoke_cases, verify  # noqa: E402


def recorded(name, case):
    bounds, stop = MISSES["staggered"].get(name, {}), STOPS["staggered"].get(name)
    metrics = [{"name": m["name"], "value": bounds.get(m["name"], 0.0),
                "comparisons": [{"passed": m["name"] not in bounds}]} for m in case["metric"]]
    verdict = "execution-error" if stop else "fail" if bounds else "pass"
    return {"id": name, "status": "ready", "verdict": verdict, "reason": stop, "metrics": metrics}


class SchemeCheck(unittest.TestCase):
    def test_only_the_complete_recorded_report_is_accepted(self):
        good = [recorded(*item) for item in smoke_cases().items()]
        verify("staggered", {"cases": good})
        known = [case for case in good if case["verdict"] != "pass"]
        first, *others = sorted(good, key=lambda case: case["verdict"] != "pass")
        for name, cases, message in (
            ("known misses only", known, "missing or duplicated"),
            ("duplicate", [first, *good], "missing or duplicated"),
            ("duplicated draft", [first | {"status": "draft"}, *good], "missing or duplicated"),
            ("pass without a measurement", [first | {"metrics": []}, *others], "1 cases differ"),
            ("failure without a measurement", [first | {"verdict": "fail"}, *others], "1 cases differ"),
        ):
            with self.subTest(name), self.assertRaisesRegex(ValueError, message):
                verify("staggered", {"cases": cases})

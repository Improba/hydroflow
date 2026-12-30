"""Run from the root with python3 -B -m unittest validation.usage.scoring.test_scoring."""

import json
import tomllib
import unittest
from copy import deepcopy
from decimal import Decimal
from pathlib import Path

from . import PROTOCOL, aggregate, dry_fixture, preflight, score
from .evidence import pin, rounded

HERE = Path(__file__).resolve().parents[1]
PANEL = [{"tier": "small" if i == 2 else "main", "provider": "control", "model": str(i)}
         for i in range(3)]


def mission(name):
    return tomllib.loads((HERE / f"missions/{name}.toml").read_text())


def submit(task, answers, n=1):
    return {
        "actions": n, "gestures": [{"kind": "click", "screen": "example", "ineffective": False}] * n,
        "elapsed_seconds": 25, "status": "submitted", "tester": PANEL[0], "repeat": 1,
        "answers": answers, "mission_id": task["id"], "console_errors": 0, "failed_requests": 0,
    }


def replay(fixture, label):
    state = deepcopy(fixture["reference"])
    for run in state["runs"].values():
        run["id"] += label
        run["mask"]["run_id"] = run["id"]
    return state


class ScoreTests(unittest.TestCase):
    def setUp(self):
        self.fixture = dry_fixture()
        self.first = mission("first-study")
        self.attempt = submit(self.first, ["1.24 m", ["incoming_flow"], "original"])
        self.state = replay(self.fixture, "-new")

    def grade(self):
        return score(self.first, self.attempt, self.fixture, self.state)

    def test_broken_example_cannot_be_self_certified(self):
        self.state = {"example_exposed": False, "success": True}
        self.assertFalse(self.grade()["success"])
        self.assertEqual(self.grade()["reason"], "example_unavailable")
        self.state = dict(replay(self.fixture, "-new"), example_exposed=False)
        self.assertFalse(self.grade()["success"])
        self.state = {}
        self.assertTrue(self.grade()["unverified"])
        self.state = self.fixture["reference"]
        self.assertFalse(self.grade()["success"])

    def test_every_registered_rejection_on_both_runs(self):
        controls = HERE.parent / "reports/gates/r0/fixture-controls/fixtures.json"
        for item in json.loads(controls.read_text())["invalid"]:
            for name in ("copy", "original"):
                _, *keys = item["field"]
                self.state = replay(self.fixture, "-new")
                target = self.state["runs"][name]
                for key in keys[:-1]:
                    target = target[key]
                value = item["value"]
                if name == "original" and item["name"] == "tied rounded peaks":
                    value = [[0, 0.1], [10, 0.2], [20, 1.221]]
                target[keys[-1]] = value
                with self.subTest(case=item["name"], run=name):
                    self.assertFalse(self.grade()["success"])

    def test_shared_substitution_and_marker_failures(self):
        for run in self.state["runs"].values():
            run["inputs"]["bed"] = "wrong"
        self.assertIn("inputs_digest", self.grade()["reason"])
        for attr, value in (("schema_version", 2), ("inventory_verified", False), ("quality", "failed"),
                            ("state", "partial"), ("study_id", "other"),
                            ("series", [[0, 0], [10, float("nan")], [20, 1]])):
            self.state = replay(self.fixture, "-new")
            self.state["runs"]["copy"][attr] = value
            self.assertFalse(self.grade()["success"])
        self.state = replay(self.fixture, "-new")
        self.state["original_study"]["name"] = "changed"
        self.assertFalse(self.grade()["success"])

    def test_original_study_rehashed_after_copy(self):
        self.state["original_digest"] = self.fixture["original_document_digest"]
        self.state["original_study"] = {"name": "Modified after launch"}
        self.assertFalse(self.grade()["success"])

    def test_metric_boundaries(self):
        for n in (42, 43):
            self.attempt = submit(self.first, [], n)
            self.assertEqual(self.grade()["reason"], "budget_exhausted")
        self.attempt = submit(self.first, [], 28)
        self.attempt["elapsed_seconds"] = 600
        self.assertTrue(self.grade()["abandoned"])
        self.assertTrue(self.grade()["metrics"]["difficulty"])
        self.attempt["elapsed_seconds"] = 599.9
        self.assertEqual(self.grade()["wrong_readings"], 3)
        self.attempt["gestures"] = []
        with self.assertRaises(ValueError):
            self.grade()

    def test_decimal_units_and_missing_values(self):
        for value in (1.24, "1.24", "1.240 m", "1.24 cm", "NaN m", None, True, "1.23 m"):
            self.attempt["answers"][0] = value
            self.assertEqual(self.grade()["missed"], ["original_peak"])
        for text, rounded_text in (("1.235", "1.24"), ("-1.235", "-1.24"),
                                   ("0.005", "0.01"), ("-0.005", "-0.01")):
            self.assertEqual(str(rounded(Decimal(text))), rounded_text)

    def test_archive_not_display_drives_score(self):
        self.state["runs"]["original"]["series"][1][1] = 4.12
        self.state["displayed_depth_m"] = 1.24
        self.assertFalse(self.grade()["success"])
        self.attempt["answers"][0] = "4.12 m"
        self.assertTrue(self.grade()["success"])

    def test_named_probe_and_difference_before_rounding(self):
        self.assertEqual(preflight(mission("bridge-peak"), self.fixture), ["1.24 m"])
        self.assertEqual(preflight(mission("compare-depths"), self.fixture), ["original", "-0.01 m"])
        self.assertEqual(preflight(self.first, self.fixture), self.attempt["answers"])
        self.assertTrue(self.grade()["success"])

    def test_provenance_and_quality(self):
        f = self.fixture
        f["bed_origin"] = "assumed"
        self.assertEqual(preflight(mission("bed-source"), f), ["assumed"])
        task = mission("review-quality")
        state = f["reference"]
        f["failed_check"] = "convergence"
        state["runs"]["original"].update(quality="failed", failed_check="convergence")
        state["events"] = ["quality_viewed", "run_opened"]
        a = submit(task, [False, "convergence"])
        self.assertFalse(score(task, a, f, state)["success"])
        state["events"].reverse()
        self.assertTrue(score(task, a, f, state)["success"])
        a["answers"][0] = 0
        self.assertFalse(score(task, a, f, state)["success"])

    def test_terminal_unconverged_archive_is_only_eligible_for_the_quality_task(self):
        task = mission("review-quality")
        fixture = self.fixture
        fixture.update(synthetic=False, failed_check="accepted_step_limit")
        state = fixture["reference"]
        state["events"] = ["run_opened", "quality_viewed"]
        original = state["runs"]["original"]
        original.update(state="failed", quality="unconverged", raw_state="failed",
                        raw_quality="unconverged", step_count=100_000, step_limit=100_000,
                        failed_check="accepted_step_limit")
        attempt = submit(task, [False, "accepted_step_limit"])
        self.assertTrue(score(task, attempt, fixture, state)["success"])
        with self.assertRaises(ValueError):
            preflight(mission("bridge-peak"), fixture)
        for key, bad in [
            ("state", "completed"), ("raw_state", "cancelled"), ("quality", "failed"),
            ("raw_quality", "partial"), ("step_count", 99_999), ("step_limit", 100_001),
            ("step_count", 100_000.0), ("failed_check", "unrelated"), ("inventory_verified", False),
        ]:
            altered = deepcopy(state)
            altered["runs"]["original"][key] = bad
            with self.subTest(key=key):
                self.assertFalse(score(task, attempt, fixture, altered)["success"])
        fixture["failed_check"] = original["failed_check"] = "unrelated"
        with self.assertRaises(ValueError):
            preflight(task, fixture)

    def test_recovery_requires_all_events(self):
        f = self.fixture
        task = mission("recover-terrain")
        run = f["reference"]["runs"]["original"]
        run["terrain"] = {"file_name": "corrected.tif"}
        run["inputs"]["terrain"] = {"file_name": "first.tif", "sha256": "a" * 64}
        f.update(missing_field="vertical_datum", corrected_file="corrected.tif")
        f["reference"]["runs"] = {"corrected": run}
        f["reference"]["rejection"] = {"missing_field": f["missing_field"]}
        f["corrected_sha256"] = "b" * 64
        f["pins"]["corrected"] = pin(run)
        with self.assertRaises(ValueError):
            preflight(task, f)
        run["inputs"]["terrain"] = {"file_name": "corrected.tif", "sha256": "b" * 64}
        f["corrected_sha256"] = "b" * 64
        f["pins"]["corrected"] = pin(run)
        state = replay(f, "-recovered")
        state["events"] = task["checks"]["observed_in_order"][1:]
        a = submit(task, ["vertical_datum", "corrected.tif"])
        self.assertFalse(score(task, a, f, state)["success"])
        state["events"].insert(0, "first_file_rejected")
        self.assertTrue(score(task, a, f, state)["success"])

    def test_behavior_metrics(self):
        route = ["list", "review", "list", "edit", "list"]
        self.attempt["actions"] = len(route)
        self.attempt["gestures"] = [
            {"screen": s, "kind": "click", "ineffective": i == 2, "undo": i == 3}
            for i, s in enumerate(route)
        ]
        metrics = self.grade()["metrics"]
        self.assertEqual(metrics["backtracks"], 2)
        self.assertEqual(metrics["revisited_screens"], ["list"])
        self.assertEqual(metrics["undos"], 1)
        self.assertEqual(metrics["ineffective_clicks"], 1)

    def test_schedule_and_separate_model_thresholds(self):
        tasks = PROTOCOL["execution"]["public_batches"][0]
        template = self.grade()
        rows = [dict(template, mission_id=m, tester=t, repeat=i)
                for m in tasks for t in PANEL for i in (1, 2, 3)]

        def result():
            return aggregate(rows, tasks, PANEL)

        self.assertFalse(result()["passed"])
        with self.assertRaises(ValueError):
            aggregate(rows[:-1] + [rows[0]], tasks, PANEL)
        for row in rows:
            row["synthetic"] = False  # Unit exercise of aggregation only.
        rows[0].update(success=False, status="tester_abandoned", abandoned=True)
        rows[1].update(success=False, status="tester_abandoned", abandoned=True)
        self.assertFalse(result()["passed"])
        rows[1].update(success=True, status="submitted", abandoned=False)
        rows[7].update(success=False, status="tester_abandoned", abandoned=True)
        self.assertTrue(result()["passed"])
        self.assertEqual(result()["main_minus_small_successes"]["first-study"], [0, 1])
        rows[-1]["wrong_readings"] = 1
        self.assertFalse(result()["passed"])
        rows[-1].update(wrong_readings=0, console_errors=1)
        self.assertFalse(result()["passed"])


if __name__ == "__main__":
    unittest.main()

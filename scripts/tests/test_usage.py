"""Regression cases for README readability and the mission contract."""

import tomllib
import unittest
from pathlib import Path
from types import SimpleNamespace

from scripts.check_docs import usage

ROOT = Path(__file__).resolve().parents[2]


class UsageTests(unittest.TestCase):
    def setUp(self):
        self.rules = {"terms": {"variant": "a changed copy"}, "max_sentence_words": 8}

    def errors(self, text):
        return list(usage.prose_errors(text, self.rules))

    def test_requires_definition_at_first_mention(self):
        self.assertEqual(self.errors("A **variant** is a changed copy."), [])
        self.assertEqual(self.errors("A variant (a changed copy) is useful."), [])
        self.assertEqual(self.errors("Invariant [study](variant)."), [])
        for text in (
            "Try a variant. A variant is a changed copy.",
            "Variants matter.",
            "## Variant\n\nA variant is a changed copy.",
            "A [variant](guide.md) is unknown.",
            "A variant. <!-- A variant is a changed copy. -->",
        ):
            with self.subTest(text=text):
                self.assertIn("first use", self.errors(text)[0])

    def test_wrapped_sentence_counts_visible_words(self):
        self.assertEqual(self.errors("One two three four\nfive six seven eight."), [])
        self.assertIn("9 words", self.errors("One two three four\nfive six seven eight nine.")[0])
        self.assertEqual(self.errors("- One two three four five\n- Six seven eight nine"), [])
        self.assertEqual(self.errors("~~~\nvariant\n~~~\n[reference]: variant\n"), [])

    def test_valid_suite_and_missing_persona(self):
        files = {path.relative_to(ROOT): path.read_text() for path in (ROOT / usage.ROOT).rglob("*.toml")}
        files[usage.README] = "An example."
        repo = SimpleNamespace(files=files)
        self.assertEqual(list(usage.check(repo)), [])
        del files[usage.ROOT / "personas/reviewer.toml"]
        self.assertIn("roles", " ".join(usage.check(repo)))

    def test_only_the_readme_starts_the_reference_journey(self):
        path = ROOT / usage.ROOT / "missions/first-study.toml"
        data = tomllib.loads(path.read_text())
        data["start"] = "written_assignment"
        data["budget"]["actions"] = 1
        data["checks"]["archives_valid"] = ["original"]
        del data["checks"]["original_unchanged"]
        del data["questions"][0]["expected"]
        errors = " ".join(usage.mission_errors(data, path.stem))
        messages = ("starting point", "action budget", "both archives", "unchanged", "incomplete reading")
        for message in messages:
            self.assertIn(message, errors)

    def test_reference_checks_the_prescribed_inputs(self):
        path = ROOT / usage.ROOT / "missions/first-study.toml"
        for key in ("original", "copy"):
            data = tomllib.loads(path.read_text())
            data["checks"]["fixture_inputs"][key] = "unrelated.other"
            self.assertIn("both input digests", " ".join(usage.mission_errors(data, path.stem)))
        data = tomllib.loads(path.read_text())
        data["checks"]["changed_inputs"] = ["incoming_flow", "terrain"]
        self.assertIn("unchanged", " ".join(usage.mission_errors(data, path.stem)))

    def test_execution_cap_and_wrong_reading(self):
        data = tomllib.loads((ROOT / usage.PROTOCOL).read_text())
        names = [name for batch in data["execution"]["public_batches"] for name in batch]
        data["execution"]["public_batches"] = [names]
        data["mandatory"]["max_wrong_readings"] = 1
        errors = " ".join(usage.protocol_errors(data, names))
        self.assertIn("50 passes", errors)
        self.assertIn("thresholds", errors)

    def test_depth_and_difficulty_rules(self):
        data = tomllib.loads((ROOT / usage.PROTOCOL).read_text())
        names = [name for batch in data["execution"]["public_batches"] for name in batch]
        data["reading"]["missing_or_nonfinite"] = "ignore"
        data["observations"]["action_ratio"] = 5
        errors = " ".join(usage.protocol_errors(data, names))
        self.assertIn("depth comparison", errors)
        self.assertIn("difficulty", errors)

    def test_rejects_missing_or_incomplete_rubric(self):
        data = tomllib.loads((ROOT / usage.RUBRIC).read_text())
        data["questions"][0].pop("answer")
        self.assertIn("incomplete question", " ".join(usage.rubric_errors(data)))
        data["questions"].pop()
        self.assertIn("ten questions", " ".join(usage.rubric_errors(data)))

    def test_independent_contexts_preserve_reference_requirements(self):
        data = tomllib.loads((ROOT / usage.PROTOCOL).read_text())
        names = [name for batch in data["execution"]["public_batches"] for name in batch]
        self.assertEqual(list(usage.protocol_errors(data, names)), [])
        for key, value in (("main_models", 1), ("fresh_session", False), ("small_model_required", False)):
            changed = dict(data, execution={**data["execution"], key: value})
            self.assertIn("execution policy", " ".join(usage.protocol_errors(changed, names)))
        data["mandatory"]["reference_successes_per_main_model"] = 1
        self.assertIn("thresholds", " ".join(usage.protocol_errors(data, names)))

    def test_old_provider_policy_is_rejected(self):
        data = tomllib.loads((ROOT / usage.RUBRIC).read_text())
        data["providers"] = data.pop("main_models")
        self.assertIn("version 2", " ".join(usage.rubric_errors(data)))

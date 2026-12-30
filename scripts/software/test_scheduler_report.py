"""Refuse stale, failed and ambiguous local scheduler reports."""

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


spec = importlib.util.spec_from_file_location("software_profile", Path(__file__).with_name("profile.py"))
profile = importlib.util.module_from_spec(spec)
spec.loader.exec_module(profile)


class SchedulerProof(unittest.TestCase):
    def run_driver(self, reports):
        def simulate(args, **kwargs):
            parent = Path(args[args.index("--evidence-dir") + 1])
            for index, report in enumerate(reports):
                folder = parent / f"dispatch-{index}"
                folder.mkdir()
                (folder / "report.json").write_text(json.dumps(report), encoding="utf-8")

        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            with patch.object(profile, "ROOT", root), patch.object(profile, "capture", return_value="abc"):
                with patch.object(profile.subprocess, "run", side_effect=simulate):
                    with patch("builtins.print"):
                        return profile.local_scheduler(root, {})

    def test_require_exactly_one_passing_workflow_at_head(self):
        current = {
            "schema_version": 1, "commit": "abc", "mode": "workflow", "passed": True,
            "image": {"id": "local"}, "workflow": {"cap_verified": True},
        }
        for reports in [[], [current, current]]:
            with self.assertRaisesRegex(RuntimeError, "expected one"):
                self.run_driver(reports)
        for key, value in (("commit", "previous"), ("mode", "probe"), ("passed", False), ("workflow", {})):
            with self.subTest(key=key):
                with self.assertRaisesRegex(RuntimeError, "incomplete or stale"):
                    self.run_driver([{**current, key: value}])
        self.assertIn("Machine report SHA-256", self.run_driver([current]))

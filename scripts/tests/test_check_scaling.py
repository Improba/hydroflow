"""Synthetic timing reports paired with the checked-in D2 field references."""

import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from scripts.research import check_scaling

ROOT = Path(__file__).resolve().parents[2]
D2 = Path("validation/reports/gates/d2/examples")
COMMIT = "a" * 40
SECOND = 1_000_000_000


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def observation(name, label, request, workers, reference):
    estimate = request["estimate"]
    steps = reference["observed"]["steps"]
    fields = reference["field_hashes"]
    return {
        "case": name, "label": label, "run_id": f"{name}-{label}", "requested_workers": workers,
        "request_sha256": request["sha256"], "resolved_sha256": estimate["resolved_study_sha256"],
        "engine": {**reference["engine"], "commit": COMMIT, "threads": workers},
        "steps": steps, "nominal_cell_updates": steps * estimate["cells"], "field_hashes": fields,
        "archive_payload": {**fields, "quality.json": digest("quality")},
        "field_bytes": reference["observed"]["output_bytes"],
        "frames": estimate["frames"], "field_chunks": estimate["chunks"], "passed": True,
    }


def synthetic_series():
    cases = (
        ("bridge", "bridge", "original", 60, 24, 61, 1, None, 2),
        ("reduced-inflow", "bridge", "variant", 60, 24, 61, 1, None, 2),
        ("gorge", "gorge", "original", 400, 600, 31, 22, 60, 62),
        ("rougher", "gorge", "variant", 400, 600, 31, 22, 60, 60),
    )
    protocol = {
        "commit": COMMIT, "build_profile": "release", "frozen_at_utc": "2026-12-30T00:00:00+00:00",
        "binaries": {
            build: {name: {"path": f"/{build}/{name}", "sha256": digest(build + name)}
                    for name in ("hydroflow", "hydroflow-runner")}
            for build in ("plain", "measured")
        },
        "affinity": list(range(22)), "nice": 10, "sample_order": [1, 22, 22, 1], "timeout_s": 3600,
        "preflight_wall_s": 3.25, "case_order": [case[0] for case in cases], "cases": {},
    }
    report = {
        "commit": COMMIT, "kernel": "synthetic", "started_at_utc": "2026-12-30T00:01:00+00:00",
        "finished_at_utc": "2026-12-30T00:15:00+00:00", "affinity": list(range(22)), "nice": 10,
        "controls": {}, "runs": {}, "speedups_one_to_n": {}, "passed": True,
    }
    for name, group, variant, columns, rows, frames, delivered, target, plain_s in cases:
        path = D2 / f"{group}-replay.json"
        data = (ROOT / path).read_bytes()
        reference = json.loads(data)["runs"][variant]
        cells = columns * rows
        requests = {}
        for workers in (1, 22):
            canonical = workers == delivered
            requests[str(workers)] = {
                "path": "canonical.json" if canonical else f"{workers}-workers.json",
                "sha256": digest(f"{name}-{workers}"), "validate_s": 0.1, "estimate_s": 0.2,
                "estimate": {
                    "cells": cells, "requested_threads": workers, "frames": frames, "chunks": 3 * frames,
                    "resolved_study_sha256": reference["study"] if canonical else digest(f"{name}-alt"),
                },
            }
        protocol["cases"][name] = {
            "d2_reference": {"path": path.as_posix(), "label": variant,
                             "sha256": hashlib.sha256(data).hexdigest()},
            "canonical_requested_threads": delivered,
            "simulated_duration_s": reference["diagnostics"]["elapsed_s"],
            "canonical_request": {key: value for key, value in requests[str(delivered)].items()
                                  if key != "path"},
            "dimensions": {"columns": columns, "rows": rows}, "site_execution_target_s": target,
            "requests": requests,
        }
        plain = observation(name, "plain", requests[str(delivered)], delivered, reference)
        plain["cli_wall_s"] = plain_s
        if target is not None:
            plain["cli_wall_within_site_target"] = plain_s <= target
        report["controls"][name] = plain
        report["runs"][name] = []
        samples = ((1, 40, 49), (22, 10, 15), (22, 12, 21), (1, 60, 68))
        for index, (workers, solver, cli) in enumerate(samples, 1):
            row = observation(name, str(index), requests[str(workers)], workers, reference)
            row["stages_ns"] = {
                "hydraulic_preparation": SECOND, "setup": SECOND, "solver": solver * SECOND,
                "observer": SECOND // 2, "teardown": SECOND // 2, "final_diagnostics": SECOND // 2,
                "archive": SECOND, "archive_inside_observer": SECOND // 2, "other_worker": SECOND // 2,
                "worker": (solver + 5) * SECOND, "cli_wall": cli * SECOND,
                "cli_and_worker_completion": (cli + 1) * SECOND,
            }
            row.update(cli_wall_s=cli, effective_workers_source="Solver pool",
                       worker_peak_rss_bytes=1024 * index,
                       worker_peak_rss_bytes_per_cell=1024 * index / cells,
                       nominal_cell_updates_per_s_per_worker=row["nominal_cell_updates"] / solver / workers,
                       archive_share_of_cli_wall=1 / cli, archive_share_of_worker_wall=1 / (solver + 5))
            if target is not None:
                row["cli_wall_within_site_target"] = cli <= target
            if workers == delivered:
                row["cli_wall_ratio_to_plain"] = cli / plain_s
            report["runs"][name].append(row)
        report["speedups_one_to_n"][name] = [{"solver": 4, "cli": 49 / 15}, {"solver": 5, "cli": 68 / 21}]
    return protocol, report


class ScalingCheckTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.protocol_path = Path(directory.name) / "protocol.json"
        self.report_path = Path(directory.name) / "report.json"
        self.protocol, self.report = synthetic_series()
        self.freeze = self.write_series()

    def write_series(self):
        self.protocol_path.write_text(json.dumps(self.protocol) + "\n")
        freeze = hashlib.sha256(self.protocol_path.read_bytes()).hexdigest()
        self.report["protocol_sha256"] = freeze
        self.report_path.write_text(json.dumps(self.report) + "\n")
        return freeze

    def check(self):
        return check_scaling.check_scaling(self.protocol_path, self.report_path, self.freeze)

    def test_summarizes_speeds_stages_and_plain_targets(self):
        summary = self.check()
        gorge = summary["cases"]["gorge"]
        rates = gorge["instrumented"]["22"]["metrics"]
        self.assertEqual(gorge["instrumented"]["22"]["sample_labels"], ["2", "3"])
        self.assertEqual(gorge["instrumented"]["1"]["sample_labels"], ["1", "4"])
        self.assertEqual(rates["solver_ns"], {"samples": [10 * SECOND, 12 * SECOND], "median": 11 * SECOND})
        self.assertEqual(rates["other_worker_ns"]["median"], SECOND // 2)
        self.assertEqual(rates["worker_peak_rss_bytes"], {"samples": [2048, 3072], "median": 2560})
        self.assertAlmostEqual(rates["worker_peak_rss_bytes_per_cell"]["median"], 2560 / 240_000)
        self.assertAlmostEqual(rates["nominal_cell_updates_per_s_per_worker"]["samples"][0],
                               30383 * 240000 / 220)
        self.assertAlmostEqual(rates["archive_share_of_cli_wall"]["median"], (1 / 15 + 1 / 21) / 2)
        self.assertEqual(gorge["speedup_one_to_22"]["solver"], {"samples": [4, 5], "median": 4.5})
        self.assertAlmostEqual(rates["cli_wall_ratio_to_plain"]["median"], 18 / 62)
        self.assertFalse(gorge["plain"]["within_site_target"])
        self.assertTrue(summary["cases"]["rougher"]["plain"]["within_site_target"])
        self.assertIsNone(summary["cases"]["bridge"]["plain"]["within_site_target"])
        self.assertNotIn("cli_wall_ratio_to_plain", gorge["instrumented"]["1"]["metrics"])
        self.assertNotIn("path", summary["binaries_sha256"]["plain"])

    def test_cli_is_deterministic_and_emits_only_json(self):
        command = [sys.executable, "-B", ROOT / "scripts/research/check_scaling.py", self.protocol_path,
                   self.report_path, "--expected-protocol-sha256", self.freeze]
        outputs = [subprocess.check_output(command) for _ in range(2)]
        self.assertEqual(outputs[0], outputs[1])
        self.assertEqual(len(outputs[0].splitlines()), 1)
        self.assertEqual(json.loads(outputs[0]), self.check())

    def test_rejects_replaced_protocol_and_self_reported_digest(self):
        self.protocol["case_order"].reverse()
        self.write_series()
        with self.assertRaisesRegex(ValueError, "Protocol freeze digest mismatch"):
            self.check()

    def test_rejects_nonconforming_freezes(self):
        for key, value, error in (("sample_order", [1, 8, 8, 1], "frozen order"),
                                  ("nice", 0, "affinity or niceness"),
                                  ("timeout_s", 3601, "timeout")):
            with self.subTest(key=key):
                original = self.protocol[key]
                self.protocol[key] = value
                self.freeze = self.write_series()
                with self.assertRaisesRegex(ValueError, error):
                    self.check()
                self.protocol[key] = original

    def test_rejects_tampered_measurements(self):
        original = copy.deepcopy(self.report)
        cases = (
            (("passed",), False, "Incomplete measurement"),
            (("protocol_sha256",), "f" * 64, "Report protocol digest"),
            (("runs", "bridge"), [], "four instrumented samples"),
            (("runs", "bridge", 1, "label"), "3", "sample order"),
            (("runs", "bridge", 1, "request_sha256"), "b" * 64, "request digest"),
            (("runs", "bridge", 1, "field_hashes"), {}, "Field inventory"),
            (("runs", "bridge", 1, "archive_payload", "quality.json"), "b" * 64, "Archive differs"),
            (("runs", "bridge", 1, "steps"), 2, "Accepted steps"),
            (("runs", "bridge", 1, "nominal_cell_updates"), 7, "nominal_cell_updates"),
            (("runs", "bridge", 1, "stages_ns", "observer"), SECOND, "timing accounting"),
            (("runs", "bridge", 1, "stages_ns", "archive_inside_observer"), 2 * SECOND, "timing accounting"),
            (("runs", "bridge", 1, "worker_peak_rss_bytes"), 1000, "peak RSS"),
            (("runs", "bridge", 1, "nominal_cell_updates_per_s_per_worker"), 1, "nominal_cell_updates_per_s"),
            (("runs", "bridge", 1, "cli_wall_s"), 16, "Incorrect cli_wall_s"),
            (("controls", "gorge", "cli_wall_within_site_target"), True, "Incorrect site target"),
            (("speedups_one_to_n", "bridge", 1, "cli"), 1, "paired cli speedup"),
        )
        for path, value, error in cases:
            with self.subTest(path=path):
                changed = copy.deepcopy(original)
                parent = changed
                for key in path[:-1]:
                    parent = parent[key]
                parent[path[-1]] = value
                self.report_path.write_text(json.dumps(changed))
                with self.assertRaisesRegex(ValueError, error):
                    self.check()


if __name__ == "__main__":
    unittest.main()

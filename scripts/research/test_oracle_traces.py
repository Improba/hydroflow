"""Exercise the synthetic oracle exporter with byte-level verification CLI fixtures."""

import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import oracle_traces as oracle


class OracleTraces(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.output = self.root / "output"
        self.output.mkdir()
        self.calls = []
        self.mutate = None
        self.interval_steps = 3
        cli = patch.object(oracle.subprocess, "run", side_effect=self.stub)
        cli.start()
        self.addCleanup(cli.stop)

    def stub(self, args, *, capture_output, check):
        cli, command, input_path, run, *options = args
        self.assertEqual(cli, self.root / "cli")
        self.assertTrue(capture_output)
        self.assertFalse(check)
        endpoints = command == "verify-2d-final"
        self.assertEqual(options, [] if endpoints else ["--threads", "1"])
        study = json.loads(input_path.read_bytes())
        self.calls.append((command, study))
        stop = study["stop"]
        steps = stop.get("steps", self.interval_steps)
        elapsed = stop.get("time", 0.125 * steps)
        summary = {"steps": steps, "elapsed_s": elapsed}
        if not endpoints:
            summary.update(requested_threads=1, effective_threads=1)
        if "boundaries" in study:
            summary["boundary_balance"] = dict(inflow_m3=3.0, outflow_m3=2.0, backflow_m3=0.25,
                                               first_backflow_s=0.0, first_approximate_outflow_s=None)
        fields = [study[field].copy() for field in ("h", "qx", "qy")]
        for cell, depth in enumerate(fields[0]):
            if depth <= study["dry_depth"]:
                fields[1][cell] = fields[2][cell] = 0.0
        records = bytearray()
        for step in (0, steps) if endpoints else range(steps + 1):
            fields[0][0] = study["h"][0] + step / 8.0
            time = elapsed if step == steps else step * (elapsed / steps)
            records.extend(struct.pack("<Qd12d", step, time, *(value for field in fields for value in field)))
        if self.mutate:
            self.mutate(summary, records)
        run.mkdir()
        (run / "trace.bin").write_bytes(records)
        return subprocess.CompletedProcess(args, 0, stdout=json.dumps(summary).encode(), stderr=b"")

    def write_study(self, key, stop, **changes):
        study = dict(schema_version=1, nx=2, ny=2, dx=2.5, dy=2.5, cfl=0.9, gravity=9.81, dry_depth=1e-6,
                     bed=[0.0] * 4, h=[1.0, 0.0, 2.0, 3.0], qx=[0.1, 0.2, 0.3, 0.4],
                     qy=[0.5, -0.6, 0.7, 0.8], stop=stop, **changes)
        raw = json.dumps(study).encode()
        (self.root / f"{key}.json").write_bytes(raw)
        return raw

    def export(self, *keys):
        return oracle.export(self.root / "cli", self.root, self.output, list(keys))

    def frames(self, key):
        frames = np.load(self.output / f"{key}.npy", allow_pickle=False)
        self.assertEqual(frames.dtype, np.dtype("<f8"))
        return frames

    def test_all_steps_and_boundary_balance(self):
        raw = self.write_study("a09-x", {"steps": 3}, boundaries={
            "west": {"discharge": {"inflow_m2_s": {"constant": 0.2}}},
            "east": "outflow", "south": "wall", "north": "wall",
        })
        result = self.export("a09-x")["a09-x"]
        self.assertEqual(result["input_sha256"], hashlib.sha256(raw).hexdigest())
        self.assertEqual(result["workers"], 1)
        self.assertEqual(result["nx"], 2)
        self.assertEqual(result["ny"], 2)
        self.assertEqual(result["dx"], 2.5)
        self.assertEqual(result["gravity"], 9.81)
        self.assertEqual(result["dry_depth"], 1e-6)
        self.assertEqual(result["times"], [0.0, 0.125, 0.25, 0.375])
        self.assertEqual(result["steps"], 3)
        self.assertEqual(result["balance"], dict(inflow_m3=3.0, outflow_m3=2.0, backflow_m3=0.25,
                                                 first_backflow_s=0.0, first_approximate_outflow_s=None))
        frames = self.frames("a09-x")
        self.assertEqual(frames.shape, (4, 3, 2, 2))
        np.testing.assert_array_equal(frames[0], [[[1, 0], [2, 3]], [[0.1, 0], [0.3, 0.4]],
                                                  [[0.5, 0], [0.7, 0.8]]])
        np.testing.assert_array_equal(frames[:, 0, 0, 0], [1.0, 1.125, 1.25, 1.375])
        self.assertEqual(list(self.output.iterdir()), [self.output / "a09-x.npy"])

    def test_final_stop(self):
        self.write_study("r02-y", {"time": 6.0})
        result = self.export("r02-y")["r02-y"]
        self.assertEqual(self.calls[0][0], "verify-2d-final")
        self.assertEqual(result["steps"], 3)
        self.assertEqual(result["times"], [0.0, 6.0])
        self.assertIsNone(result["balance"])
        self.assertEqual(self.frames("r02-y").shape, (2, 3, 2, 2))

    def basin_study(self):
        times = [tick / 10 + tick**2 / 10_000 for tick in range(101)]
        self.write_study("l02-radial", {"time": times[1]})
        raw = json.dumps(times).encode()
        (self.root / "l02-radial-times.json").write_bytes(raw)
        return times, hashlib.sha256(raw).hexdigest()

    def test_chains_each_interval_and_keeps_absolute_times(self):
        times, schedule_digest = self.basin_study()
        result = self.export("l02-radial")["l02-radial"]
        self.assertEqual(result["times"], times)
        self.assertEqual(result["steps"], 300)
        self.assertEqual(result["provenance"]["schedule_sha256"], schedule_digest)
        self.assertEqual(len(result["provenance"]["interval_trace_sha256"]), 100)
        self.assertEqual(len(self.calls), 100)
        frames = self.frames("l02-radial")
        self.assertEqual(frames.shape, (101, 3, 2, 2))
        for tick, (command, study) in enumerate(self.calls):
            self.assertEqual(command, "verify-2d-final")
            self.assertEqual(study["stop"], {"time": times[tick + 1] - times[tick]})
            self.assertEqual(study["h"], frames[tick, 0].ravel().tolist())
            if tick > 0:
                self.assertEqual(study["qx"], frames[tick, 1].ravel().tolist())
                self.assertEqual(study["qy"], frames[tick, 2].ravel().tolist())
        np.testing.assert_array_equal(frames[:, 0, 0, 0], np.arange(101) * 0.375 + 1.0)

    def test_rejects_bad_sampling_schedule_before_the_cli_runs(self):
        times, _ = self.basin_study()
        times[23] = times[22]
        (self.root / "l02-radial-times.json").write_text(json.dumps(times), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "sampling times must increase"):
            self.export("l02-radial")
        self.assertEqual(self.calls, [])

    def test_enforces_cumulative_d1_cap(self):
        self.basin_study()
        self.interval_steps = 45
        self.export("l02-radial")
        self.interval_steps = 46
        self.calls.clear()
        with self.assertRaisesRegex(ValueError, "interval 98.*budget of 41"):
            self.export("l02-radial")
        self.assertEqual(len(self.calls), 98)
        np.testing.assert_array_equal(self.frames("l02-radial")[:, 0, 0, 0], np.arange(101) * 5.625 + 1.0)

    def test_rejects_corrupted_cli_artifacts(self):
        self.write_study("a02", {"steps": 3})
        size = struct.calcsize("<Qd12d")
        corruptions = (
            ("trace size", lambda s, r: r.pop()),
            ("trace size", lambda s, r: r.extend(r[-size:])),
            ("expected trace step 1", lambda s, r: struct.pack_into("<Q", r, size, 2)),
            ("positive zero", lambda s, r: struct.pack_into("<d", r, 8, -0.0)),
            ("non-increasing trace time", lambda s, r: struct.pack_into("<d", r, 2 * size + 8, 0.125)),
            ("final time", lambda s, r: struct.pack_into("<d", r, 3 * size + 8, 0.29)),
            ("expected initial fields", lambda s, r: struct.pack_into("<d", r, 16, 1.1)),
            ("nonfinite field", lambda s, r: struct.pack_into("<d", r, size + 16, float("nan"))),
            ("negative depth", lambda s, r: struct.pack_into("<d", r, size + 16, -0.0001)),
            ("nonzero inactive discharge", lambda s, r: struct.pack_into("<d", r, size + 56, 1.0)),
            ("effective_threads", lambda s, r: s.update(effective_threads=2)),
            ("accepted-step stop", lambda s, r: s.update(steps=2)),
        )
        for message, self.mutate in corruptions:
            with self.subTest(message=message):
                with self.assertRaisesRegex(ValueError, message):
                    self.export("a02")
                self.assertEqual(list(self.output.iterdir()), [])

    def test_rejects_bad_balance_and_endpoint_stop(self):
        self.write_study("a09-x", {"steps": 2}, boundaries={"east": "outflow"})
        self.mutate = lambda s, r: s["boundary_balance"].update(first_backflow_s=s["elapsed_s"])
        with self.assertRaisesRegex(ValueError, "warning time first_backflow_s"):
            self.export("a09-x")
        self.write_study("r02-x", {"time": 7.0})
        with self.assertRaisesRegex(ValueError, "time stop at 6.0 s"):
            self.export("r02-x")
        self.assertEqual(len(self.calls), 1)
        self.assertEqual(list(self.output.iterdir()), [])


if __name__ == "__main__":
    unittest.main()

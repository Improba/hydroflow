"""Small offline adverse controls for the D5 archive comparison."""

import gzip
import hashlib
from pathlib import Path
import struct
import tempfile
import unittest

from scripts.research import valley_capacity as trial


class ValleyTrial(unittest.TestCase):
    def test_isolated_limits(self):
        # The safeguards at the pinned trial commit. The application has since raised them.
        source = ("const MAX_DUMMY_CELLS: u64 = 240_000;\n"
                  "const MAX_HYDRAULIC_CELLS: u64 = 240_000;\n"
                  "const MAX_CELL_INTERVALS: u64 = 24_000_000;\n")
        changed = trial.candidate(source)
        self.assertIn("MAX_DUMMY_CELLS: u64 = 240_000", changed)
        with self.assertRaises(ValueError):
            trial.candidate(changed)

    def test_rejects_mismatched_comparison(self):
        row = dict(outcome="complete", fields_sha256="a", maxima_sha256="b", diagnostics={})
        for key in row:
            with self.subTest(key=key), self.assertRaises(ValueError):
                trial.parity(row, {**row, key: "changed"})
        trial.parity(row, row)

    def test_rejects_wrong_orientation_and_lake_values(self):
        with tempfile.TemporaryDirectory() as folder:
            data = Path(folder) / "fields"
            data.mkdir()
            values = struct.pack("<dd", 1, 1)
            request = dict(columns=1, rows=2, duration_s=1, period_s=1,
                           initial_depth_sha256=hashlib.sha256(values).hexdigest())
            grid = dict(columns=1, rows=2, row_order="south_to_north")
            meta = dict(attributes=dict(grid=grid, time=dict(frame_count=2, period_s=1)))
            trial.save(data / "zarr.json", meta)
            with self.assertRaisesRegex(ValueError, "layout"):
                trial.check_fields(data.parent, request, True)
            grid["row_order"] = "north_to_south"
            trial.save(data / "zarr.json", meta)
            for name in ("depth", "velocity_east", "velocity_north"):
                array = data / name
                array.mkdir()
                trial.save(array / "zarr.json", dict(
                    shape=[2, 2, 1], data_type="float64",
                    chunk_grid=dict(configuration=dict(chunk_shape=[1, 2, 1]))))
                for i in range(2):
                    path = array / f"c/{i}/0/0"
                    path.parent.mkdir(parents=True)
                    path.write_bytes(gzip.compress(values if name == "depth" else bytes(16)))
            path.write_bytes(gzip.compress(values))
            with self.assertRaisesRegex(ValueError, "nonstationary"):
                trial.check_fields(data.parent, request, True)
            path.write_bytes(gzip.compress(bytes(16)))
            self.assertEqual(trial.check_fields(data.parent, request, True)["raw_bytes"], 96)

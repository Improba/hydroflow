"""Focused controls for lossless archive decoding and derived oracle fields."""

import gzip
from hashlib import sha256
from pathlib import Path
import tempfile
import unittest

import numpy as np

import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import oracle_examples as examples


class ExampleFrames(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.paths = ("h", "u", "v")
        self.grid = (
            [[1, 2, 3], [0.125, 0, 4]],
            [[2, -3, 5], [0, 0, -4]],
            [[-4, 6, 8], [0, 0, 9]],
        )

    def write(self, grid):
        for path, values in zip(self.paths, grid, strict=True):
            raw = np.asarray(values, dtype="<f8").tobytes()
            (self.root / path).write_bytes(gzip.compress(raw))

    def test_south_first_and_discharge(self):
        self.write(self.grid)
        frame = examples._frame(self.root, self.paths, nx=3, ny=2, dry_depth=0.125)
        expected = [
            [[0.125, 0, 4], [1, 2, 3]],
            [[0, 0, -16], [2, -6, 15]],
            [[0, 0, 36], [-4, 12, 24]],
        ]
        self.assertEqual(frame.dtype, np.dtype("float64"))
        np.testing.assert_array_equal(frame, expected)

    def test_dry_velocity_must_be_zero(self):
        depth, east, north = self.grid
        east[1][0] = 1
        self.write((depth, east, north))
        with self.assertRaisesRegex(ValueError, "Nonzero velocity in dry cells"):
            examples._frame(self.root, self.paths, nx=3, ny=2, dry_depth=0.125)

    def test_unwritten_and_truncated_frames_fail(self):
        depth, east, north = self.grid
        depth[1][0] = np.nan
        self.write((depth, east, north))
        with self.assertRaisesRegex(ValueError, "missing or non-finite value"):
            examples._frame(self.root, self.paths, nx=3, ny=2, dry_depth=0.125)
        self.write((depth[:-1], east, north))
        with self.assertRaisesRegex(ValueError, "decoded chunk size"):
            examples._frame(self.root, self.paths, nx=3, ny=2, dry_depth=0.125)

    def test_pinned_input_rejects_changed_bytes(self):
        path = self.root / "canonical.json"
        data = b'{"value":1}'
        digest = sha256(data).hexdigest()
        path.write_bytes(data)
        self.assertEqual(examples._pinned(path, digest), data)
        path.write_bytes(b'{"value":2}')
        with self.assertRaisesRegex(ValueError, "Digest mismatch"):
            examples._pinned(path, digest)


class ExampleBalance(unittest.TestCase):
    def test_warning_times_are_reported_exactly(self):
        diagnostics = {"elapsed_s": 50, "inflow_m3": 14.0, "backflow_m3": 5.0, "outflow_m3": 7.5}
        warnings = [
            "Free outflow used approximate critical or subcritical extrapolation "
            "from t=2.375e-1 s. Review the outlet prescription.",
            "Free outflow admitted backflow from t=3.625e1 s. "
            "Review the outlet prescription and diagnostics.backflow_m3.",
        ]
        self.assertEqual(examples._balance(diagnostics, warnings), {
            "inflow_m3": 14.0, "outflow_m3": 7.5, "backflow_m3": 5.0,
            "first_backflow_s": 36.25, "first_approximate_outflow_s": 0.2375,
        })
        advice = "The result may depend on the initial water. Review it."
        recent = warnings[0].replace(examples.FORMER_ADVICE, advice)
        balance = examples._balance(diagnostics, [recent, warnings[1]])
        self.assertEqual(balance["first_approximate_outflow_s"], 0.2375)
        with self.assertRaisesRegex(ValueError, "Backflow budget and first warning disagree"):
            examples._balance(diagnostics, warnings[:1])

    def test_absence_has_no_warning_times(self):
        diagnostics = {"elapsed_s": 30, "inflow_m3": 5.0, "backflow_m3": 0.0, "outflow_m3": 2.0}
        balance = examples._balance(diagnostics, [])
        self.assertIsNone(balance["first_backflow_s"])
        self.assertIsNone(balance["first_approximate_outflow_s"])


if __name__ == "__main__":
    unittest.main()

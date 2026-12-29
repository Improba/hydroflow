"""Helper controls. No hydraulic executable is called."""
import unittest

import replay


class Controls(unittest.TestCase):
    def test_signed_changes_and_spread(self):
        self.assertEqual(replay.spread([3., 2., 0.]), 1.)
        self.assertEqual(replay.spread([2., 2., 2.]), 0.)

    def test_invalid_baseline(self):
        for baseline in (None, float("nan"), float("inf"), float("-inf"), 0., -1.):
            self.assertIsNone(replay.spread([2., baseline, 1.]))

    def test_missing_and_nonfinite_observations(self):
        self.assertIsNone(replay.spread([2., 1.]))
        for invalid in (None, float("nan"), float("inf"), float("-inf")):
            self.assertIsNone(replay.spread([invalid, 1., 2.]))
            self.assertIsNone(replay.spread([2., 1., invalid]))

    def test_projection(self):
        self.assertEqual([x["masked"] for x in replay.fixtures()], [2] * 4)

    def test_input_bindings(self):
        self.assertEqual(len(replay.bindings()), 7)


if __name__ == "__main__":
    unittest.main()

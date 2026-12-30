"""Small algebraic controls for the frozen trajectory comparison (run locally with NumPy)."""

import copy
import json
from pathlib import Path
import sys
import unittest

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from oracle_errors import compare


class Trajectories(unittest.TestCase):
    def setUp(self):
        self.cpu = np.zeros((3, 3, 2, 4))
        self.cpu[:, 0] = 2.
        self.target = self.cpu.copy()
        self.meta = dict(nx=4, ny=2, dx=2., gravity=8., dry_depth=.001,
                         times=[0., .25, 1.], steps=2, balance=None)
        self.trial = copy.deepcopy(self.meta)
        self.limits = dict(mean=1e-5, maximum=1e-4, depth_cap_m=.001,
                           lake_speed_m_s=.01, volume=1e-5, clock=1e-5)

    def report(self, case="a03"):
        result = compare(case, self.cpu, self.target, self.meta, self.trial, self.limits)
        json.dumps(result, allow_nan=False)
        return result

    def open(self):
        self.meta["balance"] = dict(inflow_m3=16., outflow_m3=16., backflow_m3=1.,
                                    first_backflow_s=.1, first_approximate_outflow_s=None)
        self.trial["balance"] = self.meta["balance"].copy()

    def test_exact_and_field_units(self):
        result = self.report("a02")
        self.assertTrue(result["passed"])
        self.assertEqual(result["scales"]["discharge_m2_s"], 8.)
        self.target[1, 2, 0, 3] = .0007
        result = self.report()
        self.assertFalse(result["gates"]["qy_mean"])
        self.assertTrue(result["gates"]["qy_maximum"])
        peak = result["metrics"]["qy_maximum"]
        self.assertEqual((peak["frame"], peak["cell"], peak["unit"]),
                         (1, {"x": 3, "y": 0}, "m2/s"))

    def test_depth_cap_and_worst_cell(self):
        self.cpu[:, 0] *= 100.
        self.target = self.cpu.copy()
        self.target[2, 0, 1, 3] += .0011
        result = self.report("high-lake")
        self.assertFalse(result["gates"]["h_maximum"])
        self.assertFalse(result["gates"]["lake_depth_change"])
        self.assertTrue(result["gates"]["h_mean"])
        self.assertEqual(result["metrics"]["h_maximum"]["cell"], {"x": 3, "y": 1})

    def test_empty_volume_requires_exact_zero(self):
        self.cpu.fill(0.)
        self.target.fill(0.)
        self.assertTrue(self.report()["passed"])
        self.target[1, 0, 0, 0] = 1e-12
        self.assertFalse(self.report()["gates"]["empty_volume_difference"])

    def test_invalid_states(self):
        for value, channel, gate in ((np.inf, 1, "nonfinite_cells"), (np.nan, 0, "nonfinite_cells"),
                                     (-1., 0, "negative_depth")):
            with self.subTest(value=value):
                self.target = self.cpu.copy()
                self.target[1, channel, 0, 1] = value
                result = self.report()
                self.assertFalse(result["passed"])
                self.assertFalse(result["gates"][gate])
        self.cpu[:, 0, 1, 1] = self.meta["dry_depth"]
        self.target = self.cpu.copy()
        self.target[0, 2, 1, 1] = 1e-20
        self.assertFalse(self.report()["gates"]["inactive_discharge"])

    def test_dry_mask_tolerance_and_lake(self):
        self.cpu[:, 0, 0, 1] = .001
        self.target = self.cpu.copy()
        self.target[1, 0, 0, 1] = .001001
        self.assertTrue(self.report()["passed"])
        result = self.report("a02")
        self.assertFalse(result["gates"]["lake_mask_change"])
        self.assertEqual(result["dry_mask_disagreements"], 1)
        self.target[1, 0, 0, 1] = .002
        self.assertTrue(self.report()["gates"]["dry_mask_disagreement_depth"])
        self.target[1, 0, 0, 1] = .0020000001
        self.assertFalse(self.report()["gates"]["dry_mask_disagreement_depth"])

    def test_lake_speed_vector(self):
        self.cpu[1, 1:, 0, 0] = .016
        self.target = self.cpu.copy()
        result = self.report("a02")
        self.assertFalse(result["gates"]["lake_speed"])
        self.assertEqual(result["metrics"]["lake_speed"]["frame"], 1)

    def test_volume_at_middle_and_independent_closed_drift(self):
        self.cpu[1, 0, 1, 1] += .125
        self.target = self.cpu.copy()
        result = self.report("l02-planar")
        self.assertTrue(result["gates"]["volume_difference"])
        self.assertFalse(result["gates"]["reference_volume_drift"])
        self.assertEqual(result["metrics"]["candidate_volume_drift"]["value"], .5)
        self.target[1, 0, 1, 1] -= .125
        result = self.report()
        metric = result["metrics"]["volume_difference"]
        self.assertEqual((metric["frame"], metric["error_m3"], metric["volume_scale_m3"]), (1, .5, 64.5))

    def test_open_residual_flow_terms_and_warning_parity(self):
        self.open()
        self.assertTrue(self.report("a09-x")["passed"])
        self.trial["balance"].update(inflow_m3=16.5, outflow_m3=16.5, backflow_m3=1.5,
                                     first_backflow_s=None, first_approximate_outflow_s=0.)
        result = self.report("a09-x")
        self.assertTrue(result["gates"]["candidate_balance_residual"])
        for gate in self.meta["balance"]:
            self.assertFalse(result["gates"][gate])
        self.trial["balance"].update(inflow_m3=16., first_backflow_s=.10002)
        result = self.report("a09-x")
        self.assertFalse(result["gates"]["candidate_balance_residual"])
        self.assertFalse(result["gates"]["first_backflow_s"])

    def test_step_count_clock_vs_exact_schedule(self):
        self.trial["times"][1] += .000003
        result = self.report()
        self.assertFalse(result["gates"]["clock_relative"])
        self.assertTrue(result["gates"]["steps"])
        self.trial["times"][1] = .250001
        self.assertTrue(self.report()["passed"])
        self.assertFalse(self.report("l02-radial")["gates"]["clock_exact"])
        self.trial["times"][1] = .25
        self.trial["steps"] = 9
        self.assertFalse(self.report()["gates"]["steps"])
        self.assertTrue(self.report("l02-radial")["passed"])

    def test_input_errors(self):
        for change in (dict(times=[0., 0., 0.]), dict(times=[0., .5]), dict(nx=2), dict(gravity=0.)):
            self.trial = dict(self.meta, **change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.report()
        self.trial = self.meta.copy()
        with self.assertRaisesRegex(ValueError, "boundary balances"):
            self.report("a09-y")
        self.open()
        del self.trial["balance"]["first_backflow_s"]
        with self.assertRaisesRegex(ValueError, "Missing warning"):
            self.report("a09-y")
        self.target = self.target.astype(np.float32)
        with self.assertRaisesRegex(ValueError, "float64"):
            self.report()


if __name__ == "__main__":
    unittest.main()

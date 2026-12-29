"""Tests de Thacker, surface plane dans un paraboloïde (SWASHES 4.2.2)."""
import unittest

import numpy as np

from analytic import thacker_planar as mod
from analytic.tests._thacker_common import ThackerChecks


class ThackerPlanarTest(ThackerChecks, unittest.TestCase):
    m = mod
    TIMES = (0.0, 0.37 * mod.period(), 0.81 * mod.period(), mod.period())

    def test_disk_inside_domain(self):
        cx, cy, R, _ = mod.disk(0.3)
        self.assertTrue(R + mod.PARAMS["eta"] < mod.PARAMS["L"] / 2)
        self.assertAlmostEqual(np.hypot(cx - 2, cy - 2), mod.PARAMS["eta"], delta=1e-15)


if __name__ == "__main__":
    unittest.main()

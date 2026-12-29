"""Tests de Thacker, solution radialement symétrique (SWASHES 4.2.2)."""
import unittest

import numpy as np

from analytic import thacker_radial as mod
from analytic.tests._thacker_common import ThackerChecks


class ThackerRadialTest(ThackerChecks, unittest.TestCase):
    m = mod
    TIMES = (0.0, 0.37 * mod.period(), 0.81 * mod.period(), 3 * mod.period())

    def test_initial_shoreline_radius(self):
        p = mod.PARAMS
        self.assertAlmostEqual(mod.disk(0.0)[2], np.sqrt(p["a"] * p["r0"]), delta=1e-15)

    def test_radius_stays_inside_domain(self):
        p = mod.PARAMS
        rmax = max(mod.disk(t)[2] for t in np.linspace(0, mod.period(), 101))
        self.assertLess(rmax, p["L"] / 2)


if __name__ == "__main__":
    unittest.main()

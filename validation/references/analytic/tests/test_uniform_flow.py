"""Tests de l'écoulement uniforme de Manning."""
import unittest

import numpy as np

from analytic import uniform_flow as m


class UniformFlowTest(unittest.TestCase):
    def test_normal_depth_value(self):
        p = m.PARAMS
        self.assertAlmostEqual(m.normal_depth(), (p["n"] * p["q"] / p["S"] ** 0.5) ** 0.6, delta=1e-15)
        self.assertAlmostEqual(m.normal_depth(q=2.0), 2.0**0.6 * m.normal_depth(), delta=1e-14)

    def test_uniform_and_steady(self):
        x = np.linspace(0, 100, 33)
        h0, u0 = m.exact(x, 0.0)
        h1, u1 = m.exact(x, 50.0)
        self.assertTrue(np.all(h0 == h1) and np.all(u0 == u1))
        self.assertEqual(np.ptp(h0), 0.0)
        np.testing.assert_allclose(h0 * u0, m.PARAMS["q"], rtol=1e-15)

    def test_cell_average_equals_point_value(self):
        e = np.linspace(0, 100, 401)
        h, q = m.cell_average(e, 0.0)
        self.assertTrue(np.all(h == m.normal_depth()) and np.all(q == m.PARAMS["q"]))

    def test_bed_slope(self):
        z = m.bed(np.array([0.0, 100.0]))
        self.assertAlmostEqual((z[0] - z[1]) / 100.0, m.PARAMS["S"], delta=1e-17)
        self.assertEqual(z[1], 0.0)


if __name__ == "__main__":
    unittest.main()

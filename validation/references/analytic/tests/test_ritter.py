"""Tests de la solution de Ritter (SWASHES 4.1.2)."""
import unittest

import numpy as np

from analytic import ritter as m
from analytic.tests._helpers import max_rel_split_gap, second_order_ratio

T = m.PARAMS["T"]


class RitterTest(unittest.TestCase):
    def test_limits(self):
        xa, xb = m.fronts(T)
        h, u = m.exact(np.array([0.0, xa, xb, 10.0]), T)
        self.assertEqual(h[0], m.PARAMS["hl"])
        self.assertAlmostEqual(h[1], m.PARAMS["hl"], delta=1e-17)
        self.assertEqual(h[2], 0.0)
        self.assertEqual(h[3], 0.0)
        self.assertEqual(u[3], 0.0)

    def test_continuity(self):
        xa, xb = m.fronts(T)
        for x in (xa, xb):
            h, u = m.exact(np.array([x - 1e-12, x + 1e-12]), T)
            self.assertAlmostEqual(h[0], h[1], delta=1e-14)
        h, u = m.exact(np.array([xa - 1e-12, xa + 1e-12]), T)
        self.assertAlmostEqual(u[0], u[1], delta=1e-12)

    def test_mass_conservation(self):
        edges = np.linspace(0.0, 10.0, 401)
        for t in (0.0, 2.0, T):
            h, _ = m.cell_average(edges, t)
            self.assertAlmostEqual(np.sum(h * np.diff(edges)), 0.025, delta=1e-15)

    def test_quadrature_consistency(self):
        edges = np.linspace(0.0, 10.0, 401)
        gap = max_rel_split_gap(lambda e: m.cell_average(e, T), edges, [m.PARAMS["hl"], 4e-4])
        self.assertLess(gap, 1e-12)

    def test_cell_average_second_order(self):
        xa, xb = m.fronts(T)
        ratio, _ = second_order_ratio(lambda e: m.cell_average(e, T),
                                      lambda x: (m.exact(x, T)[0], np.prod(m.exact(x, T), axis=0)),
                                      xa + 0.3 * (xb - xa), 0.2)
        np.testing.assert_allclose(ratio, 4.0, rtol=0.05)


if __name__ == "__main__":
    unittest.main()

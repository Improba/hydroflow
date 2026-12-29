"""Tests de la solution de Stoker (SWASHES 4.1.1)."""
import unittest

import numpy as np

from analytic import stoker as m
from analytic.tests._helpers import max_rel_split_gap, second_order_ratio

T = m.PARAMS["T"]
G = m.PARAMS["g"]


class StokerTest(unittest.TestCase):
    def test_far_states(self):
        h, u = m.exact(np.array([0.0, 10.0]), T)
        self.assertEqual(h[0], m.PARAMS["hl"])
        self.assertEqual(h[1], m.PARAMS["hr"])
        self.assertTrue(np.all(u == 0.0))

    def test_cm_between_states(self):
        c = m.cm()
        self.assertTrue(np.sqrt(G * m.PARAMS["hr"]) < c < np.sqrt(G * m.PARAMS["hl"]))

    def test_continuity_at_rarefaction_edges(self):
        xa, xb, _ = m.fronts(T)
        for x in (xa, xb):
            eps = 1e-12
            h, u = m.exact(np.array([x - eps, x + eps]), T)
            self.assertAlmostEqual(h[0], h[1], delta=1e-14)
            self.assertAlmostEqual(u[0], u[1], delta=1e-12)

    def test_rankine_hugoniot_at_shock(self):
        _, _, xc = m.fronts(T)
        s = (xc - m.PARAMS["x0"]) / T
        (hm, hr), (um, ur) = m.exact(np.array([xc - 1e-9, xc + 1e-9]), T)
        mass = s * (hm - hr) - (hm * um - hr * ur)
        mom = s * (hm * um - hr * ur) - (hm * um**2 + G * hm**2 / 2 - hr * ur**2 - G * hr**2 / 2)
        self.assertLess(abs(mass) / (hm * um), 1e-12)
        self.assertLess(abs(mom) / (G * hm**2 / 2), 1e-12)

    def test_mass_conservation(self):
        edges = np.linspace(0.0, 10.0, 401)
        h0 = m.PARAMS["hl"] * 5 + m.PARAMS["hr"] * 5
        for t in (0.0, 1.0, T):
            h, _ = m.cell_average(edges, t)
            self.assertAlmostEqual(np.sum(h * np.diff(edges)), h0, delta=1e-15)

    def test_quadrature_consistency(self):
        edges = np.linspace(0.0, 10.0, 401)
        gap = max_rel_split_gap(lambda e: m.cell_average(e, T), edges, [m.PARAMS["hl"], 4e-4])
        self.assertLess(gap, 1e-12)

    def test_cell_average_second_order(self):
        xa, xb, _ = m.fronts(T)
        ratio, _ = second_order_ratio(lambda e: m.cell_average(e, T),
                                      lambda x: (m.exact(x, T)[0], np.prod(m.exact(x, T), axis=0)),
                                      0.5 * (xa + xb), 0.2)
        np.testing.assert_allclose(ratio, 4.0, rtol=0.05)


if __name__ == "__main__":
    unittest.main()

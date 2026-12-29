"""Tests de l'onde simple lisse."""
import unittest

import numpy as np

from analytic import simple_wave as m
from analytic.tests._helpers import max_rel_split_gap, second_order_ratio

P = m.PARAMS
EDGES = np.linspace(0.0, P["L"], 401)


class SimpleWaveTest(unittest.TestCase):
    def test_initial_profile(self):
        x = np.linspace(0, P["L"], 101)
        h, u = m.exact(x, 0.0)
        ref = P["h0"] * (1 + P["a"] * np.exp(-((x - P["xc"]) / P["w"]) ** 2))
        np.testing.assert_allclose(h, ref, rtol=1e-15)

    def test_riemann_invariant_constant(self):
        x = np.linspace(0, P["L"], 501)
        c0 = np.sqrt(P["g"] * P["h0"])
        for t in (0.0, 0.3 * m.breaking_time(), 0.9 * m.breaking_time()):
            h, u = m.exact(x, t)
            np.testing.assert_allclose(u - 2 * np.sqrt(P["g"] * h), -2 * c0, rtol=1e-14)

    def test_characteristics_are_followed(self):
        t = 0.6 * m.breaking_time()
        x0 = np.linspace(4.0, 10.0, 41)
        h0, u0 = m.exact(x0, 0.0)
        x = x0 + (u0 + np.sqrt(P["g"] * h0)) * t
        h, u = m.exact(x, t)
        np.testing.assert_allclose(h, h0, rtol=1e-13)

    def test_breaking_time_and_refusal(self):
        tb = m.breaking_time()
        g = np.linspace(P["xc"] - 5, P["xc"] + 5, 200001)
        jac = 1 + m._dspeed(g) * tb
        self.assertLess(abs(jac.min()), 1e-8)
        with self.assertRaises(ValueError):
            m.exact(np.array([7.0]), tb)
        with self.assertRaises(ValueError):
            m.cell_average(EDGES, 1.5 * tb)

    def test_mass_conservation(self):
        ref = P["L"] * P["h0"] + P["h0"] * P["a"] * P["w"] * np.sqrt(np.pi)
        for t in (0.0, 0.5 * m.breaking_time(), 0.95 * m.breaking_time()):
            h, _ = m.cell_average(EDGES, t)
            self.assertAlmostEqual(np.sum(h * np.diff(EDGES)), ref, delta=1e-12)

    def test_quadrature_consistency(self):
        t = 0.5 * m.breaking_time()
        gap = max_rel_split_gap(lambda e: m.cell_average(e, t), EDGES, [1.0, 1.0])
        self.assertLess(gap, 1e-12)

    def test_cell_average_second_order(self):
        t = 0.5 * m.breaking_time()
        ratio, _ = second_order_ratio(lambda e: m.cell_average(e, t),
                                      lambda x: (m.exact(x, t)[0], np.prod(m.exact(x, t), axis=0)),
                                      8.3, 0.1)
        np.testing.assert_allclose(ratio, 4.0, rtol=0.05)


if __name__ == "__main__":
    unittest.main()

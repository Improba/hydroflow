"""Tests des écoulements sur une bosse (SWASHES 3.1)."""
import unittest

import numpy as np

from analytic import bump as m
from analytic.tests._helpers import max_rel_split_gap, second_order_ratio

EDGES = np.linspace(0.0, 25.0, 401)


def cubic(h, x, case, const_h):
    """Cubique de l'article, constante prise en (hL, 0) ou (hc, zM)."""
    p = m.params(case)
    q, g = p["q0"], p["g"]
    hk, zk = const_h
    return h**3 + (m.bed(x) - q**2 / (2 * g * hk**2) - hk - zk) * h**2 + q**2 / (2 * g)


class BumpTest(unittest.TestCase):
    def test_downstream_value_subcritical(self):
        self.assertAlmostEqual(float(m.height(25.0, "subcritical")), 2.0, delta=1e-14)

    def test_article_cubic_is_satisfied(self):
        x = np.linspace(0.0, 25.0, 1001)
        for case in m.CASES:
            p = m.params(case)
            hc = (p["q0"] ** 2 / p["g"]) ** (1 / 3)
            h = m.height(x, case)
            if case == "subcritical":
                ref = [(p["hL"], 0.0)] * x.size
            elif case == "transcritical":
                ref = [(hc, 0.2)] * x.size
            else:
                xs = m.shock_position()
                ref = [(hc, 0.2) if xi < xs else (p["hL"], 0.0) for xi in x]
            res = np.array([cubic(hi, xi, case, r) for hi, xi, r in zip(h, x, ref)])
            self.assertLess(np.max(np.abs(res)) / np.max(h**3), 1e-13, case)

    def test_critical_point_and_regimes(self):
        p = m.params("transcritical")
        hc = (p["q0"] ** 2 / p["g"]) ** (1 / 3)
        self.assertAlmostEqual(float(m.height(10.0, "transcritical")), hc, delta=1e-15)
        h = m.height(np.array([5.0, 20.0]), "transcritical")
        self.assertTrue(h[0] > hc > h[1])

    def test_continuity(self):
        for case in m.CASES:
            for x in (8.0, 10.0, 12.0):
                h = m.height(np.array([x - 1e-12, x + 1e-12]), case)
                self.assertAlmostEqual(h[0], h[1], delta=1e-11, msg=case)

    def test_rankine_hugoniot_at_jump(self):
        p = m.params("shock")
        h1, h2 = m.shock_states()
        q, g = p["q0"], p["g"]
        rh = q**2 * (1 / h1 - 1 / h2) + g / 2 * (h1**2 - h2**2)
        self.assertLess(abs(rh) / (g / 2 * h2**2), 1e-12)
        self.assertTrue(10.0 < m.shock_position() < 12.0)
        self.assertTrue(h1 < h2)

    def test_uniform_discharge(self):
        for case in m.CASES:
            _, q = m.cell_average(EDGES, 0.0, case)
            self.assertTrue(np.all(q == m.params(case)["q0"]))
            h, u = m.exact(np.linspace(0, 25, 50), 0.0, case)
            np.testing.assert_allclose(h * u, m.params(case)["q0"], rtol=1e-15)

    def test_quadrature_consistency(self):
        for case in m.CASES:
            gap = max_rel_split_gap(lambda e: m.cell_average(e, 0.0, case), EDGES, [1.0, 1.0])
            self.assertLess(gap, 1e-12, case)

    def test_cell_average_second_order(self):
        for case, x0 in (("subcritical", 9.3), ("transcritical", 10.4), ("shock", 11.0)):
            ratio, errs = second_order_ratio(lambda e: m.cell_average(e, 0.0, case),
                                             lambda x: (m.height(x, case),), x0, 0.4)
            self.assertGreater(errs[0][0], 1e-10, case)
            np.testing.assert_allclose(ratio, 4.0, rtol=0.05, err_msg=case)


if __name__ == "__main__":
    unittest.main()

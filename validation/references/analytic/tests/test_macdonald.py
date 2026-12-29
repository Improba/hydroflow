"""Tests des solutions de Mac Donald (SWASHES 3.2)."""
import unittest

import numpy as np
from scipy.integrate import quad

from analytic import macdonald as m
from analytic.tests._helpers import max_rel_split_gap, second_order_ratio


class MacDonaldTest(unittest.TestCase):
    def test_bed_datum_and_continuity(self):
        for case in m.CASES:
            L = m.CASES[case]["L"]
            self.assertEqual(float(m.bed(np.array([L]), case)[0]), 0.0)
            xs = np.array([0.3 * L, 0.7 * L])
            z = m.bed(np.concatenate([xs - 1e-9, xs + 1e-9]), case)
            np.testing.assert_allclose(z[:2], z[2:], atol=1e-8)
        xj = m.CASES["jump_100"]["x_jump"]
        z = m.bed(np.array([xj - 1e-10, xj, xj + 1e-10]), "jump_100")
        self.assertLess(np.ptp(z), 1e-9)

    def test_friction_quadrature_against_scipy(self):
        for case in ("subcritical_1000", "transcritical_100"):
            p = m.params(case)
            L = p["L"]
            x = 0.37 * L
            hs = lambda s: float(m.height(s, case))
            e = lambda s: p["q"] ** 2 / (2 * p["g"] * hs(s) ** 2) + hs(s)
            sf = lambda s: p["n"] ** 2 * p["q"] ** 2 / float(m.height(s, case)) ** (10 / 3)
            ref = e(L) - e(x) + quad(sf, x, L, epsabs=1e-14, epsrel=1e-13, limit=200)[0]
            self.assertAlmostEqual(float(m.bed(np.array([x]), case)[0]), ref, delta=1e-12)

    def test_published_a4_close_to_rankine_hugoniot(self):
        p = m.params("jump_100")
        self.assertLess(abs(p["a4"] - p["a4_published"]) / p["a4_published"], 1e-6)

    def test_rankine_hugoniot_at_jump(self):
        p = m.params("jump_100")
        xj, q, g = p["x_jump"], p["q"], p["g"]
        h1 = float(m.height(xj, "jump_100"))
        h2 = float(m.height(xj + 1e-13, "jump_100"))
        rh = q**2 * (1 / h1 - 1 / h2) + g / 2 * (h1**2 - h2**2)
        self.assertLess(abs(rh) / (g / 2 * h2**2), 1e-11)
        self.assertTrue(h1 < (q**2 / g) ** (1 / 3) < h2)

    def test_uniform_discharge(self):
        for case in m.CASES:
            e = np.linspace(0.0, m.CASES[case]["L"], 401)
            _, q = m.cell_average(e, 0.0, case)
            self.assertTrue(np.all(q == m.CASES[case]["q"]))

    def test_quadrature_consistency(self):
        for case in m.CASES:
            e = np.linspace(0.0, m.CASES[case]["L"], 401)
            gap = max_rel_split_gap(lambda ed: m.cell_average(ed, 0.0, case), e, [1.0, 1.0])
            self.assertLess(gap, 1e-12, case)

    def test_cell_average_second_order(self):
        for case in m.CASES:
            L = m.CASES[case]["L"]
            ratio, errs = second_order_ratio(lambda ed: m.cell_average(ed, 0.0, case),
                                             lambda x: (m.height(x, case),), 0.3 * L, L / 50)
            np.testing.assert_allclose(ratio, 4.0, rtol=0.05, err_msg=case)


if __name__ == "__main__":
    unittest.main()

"""Tests de la mise au repos par frottement de Manning."""
import unittest

import numpy as np
from scipy.integrate import solve_ivp

from analytic import friction_decay as m


class FrictionDecayTest(unittest.TestCase):
    def test_initial_value_and_limit(self):
        self.assertEqual(float(m.discharge(0.0)), m.PARAMS["q0"])
        self.assertLess(float(m.discharge(1e12)), 1e-12)

    def test_half_time(self):
        t_half = 1.0 / (m.decay_rate() * m.PARAMS["q0"])
        self.assertAlmostEqual(float(m.discharge(t_half)), m.PARAMS["q0"] / 2, delta=1e-16)

    def test_against_independent_ode_integration(self):
        p = m.PARAMS
        rhs = lambda t, q: -p["g"] * p["n"] ** 2 * q * np.abs(q) / p["h"] ** (7 / 3)
        ts = np.linspace(0, p["T"], 11)
        sol = solve_ivp(rhs, (0, p["T"]), [p["q0"]], t_eval=ts, rtol=1e-12, atol=1e-16, method="DOP853")
        np.testing.assert_allclose(sol.y[0], m.discharge(ts), rtol=1e-9)

    def test_sign_symmetry(self):
        q0 = m.PARAMS["q0"]
        try:
            m.PARAMS["q0"] = -q0
            neg = float(m.discharge(3.0))
        finally:
            m.PARAMS["q0"] = q0
        self.assertEqual(neg, -float(m.discharge(3.0)))

    def test_uniform_cell_average(self):
        e = np.linspace(0, 10, 401)
        h, q = m.cell_average(e, 4.0)
        self.assertTrue(np.all(h == m.PARAMS["h"]) and np.all(q == float(m.discharge(4.0))))
        hp, up = m.exact(0.5 * (e[1:] + e[:-1]), 4.0)
        np.testing.assert_allclose(hp * up, q, rtol=1e-15)


if __name__ == "__main__":
    unittest.main()

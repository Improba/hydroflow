"""Contrôles communs aux deux solutions de Thacker 2D (mixin unittest)."""
import numpy as np

from analytic.tests._helpers import refine


class ThackerChecks:
    m = None  # module testé
    TIMES = ()

    def edges(self, n=100):
        return np.linspace(0.0, self.m.PARAMS["L"], n + 1)

    def test_volume_constant(self):
        p = self.m.PARAMS
        e = self.edges()
        dA = (e[1] - e[0]) ** 2
        for t in self.TIMES:
            h, _, _ = self.m.cell_average(e, e, t)
            self.assertAlmostEqual(h.sum() * dA, np.pi * p["h0"] * p["a"] ** 2 / 2, delta=1e-14)

    def test_momentum_total(self):
        e = self.edges(60)
        dA = (e[1] - e[0]) ** 2
        for t in self.TIMES:
            h, qx, qy = self.m.cell_average(e, e, t)
            x = np.linspace(0, self.m.PARAMS["L"], 801)
            X, Y = np.meshgrid(0.5 * (x[1:] + x[:-1]), 0.5 * (x[1:] + x[:-1]))
            hp, up, vp = self.m.exact(X, Y, t)
            d = (x[1] - x[0]) ** 2
            self.assertAlmostEqual(qx.sum() * dA, (hp * up).sum() * d, delta=1e-5)
            self.assertAlmostEqual(qy.sum() * dA, (hp * vp).sum() * d, delta=1e-5)

    def test_periodicity(self):
        e = self.edges(40)
        a = self.m.cell_average(e, e, 0.0)
        b = self.m.cell_average(e, e, self.m.period())
        for u, v in zip(a, b):
            np.testing.assert_allclose(u, v, atol=1e-13)

    def test_exact_matches_disk_form(self):
        rng = np.random.default_rng(1)
        L = self.m.PARAMS["L"]
        x, y = rng.uniform(0, L, 4000), rng.uniform(0, L, 4000)
        for t in self.TIMES:
            h, u, v = self.m.exact(x, y, t)
            f = self.m._fields(x, y, t)
            wet = f[0] > 0
            np.testing.assert_allclose(h[wet], f[0][wet], rtol=1e-12, atol=1e-15)
            np.testing.assert_allclose((h * u)[wet], f[1][wet], rtol=1e-12, atol=1e-15)
            np.testing.assert_allclose((h * v)[wet], f[2][wet], rtol=1e-12, atol=1e-15)
            self.assertTrue(np.all(h[~wet] == 0.0) and np.all(h >= 0.0))

    def test_shoreline_continuity(self):
        for t in self.TIMES:
            cx, cy, R, _ = self.m.disk(t)
            ang = np.linspace(0, 2 * np.pi, 17)
            for r in (R * (1 - 1e-9), R * (1 + 1e-9)):
                h, _, _ = self.m.exact(cx + r * np.cos(ang), cy + r * np.sin(ang), t)
                self.assertLess(np.max(h), 1e-9 * self.m.PARAMS["h0"] * 3)

    def test_quadrature_consistency(self):
        e = self.edges(40)
        t = self.TIMES[1]
        coarse = self.m.cell_average(e, e, t)
        f = refine(e)
        fine = self.m.cell_average(f, f, t)
        for c, g in zip(coarse, fine):
            g = g.reshape(80, 80)
            g = 0.25 * (g[0::2, 0::2] + g[1::2, 0::2] + g[0::2, 1::2] + g[1::2, 1::2])
            self.assertLess(np.max(np.abs(c - g.ravel())) / self.m.PARAMS["h0"], 1e-12)

    def test_cell_average_second_order(self):
        t = self.TIMES[1]
        cx, cy, R, _ = self.m.disk(t)
        x0, y0 = cx + 0.3 * R, cy - 0.2 * R
        errs = []
        for d in (0.1, 0.05):
            avg = self.m.cell_average([x0 - d / 2, x0 + d / 2], [y0 - d / 2, y0 + d / 2], t)
            pt = self.m.exact(np.array([x0]), np.array([y0]), t)
            pq = (pt[0], pt[0] * pt[1], pt[0] * pt[2])
            errs.append(np.array([abs(a[0] - b[0]) for a, b in zip(avg, pq)]))
        mask = errs[0] > 1e-13
        np.testing.assert_allclose(errs[0][mask] / errs[1][mask], 4.0, rtol=0.05)

    def test_shoreline_cell_against_scipy(self):
        from scipy.integrate import quad
        t = self.TIMES[1]
        cx, cy, R, _ = self.m.disk(t)
        x0, y0, d = cx + R * np.cos(0.7) - 0.03, cy + R * np.sin(0.7) - 0.02, 0.08
        avg = self.m.cell_average([x0, x0 + d], [y0, y0 + d], t)

        def inner(x, k):
            def f(y):
                h, u, v = self.m.exact(np.array([x]), np.array([y]), t)
                return float((h, h * u, h * v)[k][0])
            s = np.sqrt(max(R**2 - (x - cx) ** 2, 0.0))
            pts = [p for p in (cy - s, cy + s) if y0 < p < y0 + d]
            return quad(f, y0, y0 + d, points=pts or None, epsabs=1e-15, epsrel=1e-13)[0]

        for k in range(3):
            ref = quad(inner, x0, x0 + d, args=(k,), epsabs=1e-15, epsrel=1e-12, limit=200)[0] / d**2
            self.assertAlmostEqual(avg[k][0], ref, delta=1e-10 * self.m.PARAMS["h0"])

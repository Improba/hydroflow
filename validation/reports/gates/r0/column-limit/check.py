"""Run exact, local column-flux checks with Python's standard library."""

from fractions import Fraction as Q
import unittest


GRAVITY = Q(10)


def integrate(layers, excess_slope=Q(0)):
    """Integrate from the free surface down. Each layer holds (thickness, u, v)."""
    h = qx = qy = xx = xy = yy = Q(0)
    for dz, u, v in layers:
        if dz < 0:
            raise ValueError("negative layer thickness")
        # Specific gauge pressure is linear in depth below the common free surface.
        midpoint_depth = h + dz * Q(1, 2)
        pressure = (GRAVITY + excess_slope) * midpoint_depth
        qx += dz * u
        qy += dz * v
        xx += dz * (u * u + pressure)
        xy += dz * u * v
        yy += dz * (v * v + pressure)
        h += dz
    return (h, qx, qy), (xx, xy, yy)


def shallow_flux(state):
    h, qx, qy = state
    if h == 0 and qx == qy == 0:
        return (Q(0), Q(0), Q(0))
    pressure = GRAVITY * h**2 / 2
    return (qx**2 / h + pressure, qx * qy / h, qy**2 / h + pressure)


class ColumnLimit(unittest.TestCase):
    def test_uniform_with_different_partitions(self):
        for thicknesses in [(2,), (1, 1), (Q(1, 3), Q(5, 4), Q(5, 12))]:
            with self.subTest(thicknesses=thicknesses):
                state, tensor = integrate([(dz, 2, -1) for dz in thicknesses])
                self.assertEqual(state, (2, 4, -2))
                self.assertEqual(tensor, shallow_flux(state))

    def test_oblique_face(self):
        state, (xx, xy, yy) = integrate([(Q(3, 5), 2, -1), (Q(7, 5), 2, -1)])
        nx, ny = Q(3, 5), Q(4, 5)
        _, qx, qy = state
        flux = (qx * nx + qy * ny, xx * nx + xy * ny, xy * nx + yy * ny)
        # Independent face balance: normal discharge 4/5 carries velocity (2,-1)
        # and a pressure integral of 20 acts in direction (3/5,4/5).
        self.assertEqual(flux, (Q(4, 5), Q(68, 5), Q(76, 5)))

    def test_dry(self):
        state, tensor = integrate([(0, 3, 4), (0, -2, 1)])
        self.assertEqual(state, (0, 0, 0))
        self.assertEqual(tensor, (0, 0, 0))
        self.assertEqual(tensor, shallow_flux(state))

    def test_hydrostatic_shear(self):
        state, tensor = integrate([(1, 3, 1), (1, 1, -3)])
        self.assertEqual(state, (2, 4, -2))
        residual = tuple(a - b for a, b in zip(tensor, shallow_flux(state)))
        self.assertEqual(residual, (2, 4, 8))

    def test_uniform_with_excess_pressure(self):
        state, tensor = integrate([(2, 2, -1)], excess_slope=3)
        self.assertEqual(state, (2, 4, -2))
        residual = tuple(a - b for a, b in zip(tensor, shallow_flux(state)))
        self.assertEqual(residual, (6, 0, 6))


if __name__ == "__main__":
    unittest.main(verbosity=2)

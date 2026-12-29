"""Témoins de la comparaison des sites, avec les dépendances de data/tools/requirements.txt."""

import unittest

import numpy as np
from site_estimates import connected, estimates, on_river, passage


class PassageTests(unittest.TestCase):
    site = {"id": "test", "x_km": [0, 1], "y_km": [0, 1], "upstream": [-1, 1001], "downstream": [36, 999]}

    def test_new_larger_component_never_hides_the_original_path(self):
        height = np.full((8, 8), np.nan)
        height[0] = 0.0
        height[2:, :6] = 1.0
        river = height == 0.0
        for level in (0.0, 1.0, 2.0):
            self.assertTrue(connected(height, level, (0, 0))[0, -1])
            self.assertFalse(connected(height, level, (0, 0))[2, 0])
        self.assertEqual(passage(self.site, height, river)["hauteur_de_passage_m"], 0.0)

    def test_seeds_at_grid_edge_ignore_no_data(self):
        height = np.full((2, 8), np.nan)
        height[0, 1:] = 0.0
        height[0, 4] = 2.0
        river = np.isfinite(height)
        river[0, 0] = True
        self.assertEqual(on_river(self.site, river, height, self.site["upstream"]), (0, 1))
        self.assertAlmostEqual(passage(self.site, height, river)["hauteur_de_passage_m"], 2.0, delta=0.1)
        height[0, 4] = np.nan
        self.assertIsNone(passage(self.site, height, river)["hauteur_de_passage_m"])


class CostTests(unittest.TestCase):
    def test_step_count_includes_last_fractional_step_and_uses_configured_cfl(self):
        site = {"simulated_hours": 1.0, "output_minutes": 15, "steps_m": [10]}
        engine = {"cfl": 0.5, "bytes_per_cell_per_output": 12}
        args = (1000, 30_000, 10.001, {"entier": 1.0})
        full = estimates(site, engine, *args)[0]
        half = estimates(site, {**engine, "cfl": 0.25}, *args)[0]
        self.assertEqual(full["pas_de_temps"], 7201)
        self.assertEqual(half["pas_de_temps"], 14402)


if __name__ == "__main__":
    unittest.main()

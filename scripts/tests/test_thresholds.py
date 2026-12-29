"""Contrôle du calcul autonome des ordres en amont de toute écriture de seuil."""
import math
import runpy
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
AUDIT = runpy.run_path(str(ROOT / "validation/references/thresholds/apply_thresholds.py"))


def estimate(grids, counts, errors):
    metric = {"norm": "l1", "quantity": "depth", "grids": grids}
    records = [{"nx_longitudinal": n, "l1-depth": e} for n, e in zip(counts, errors, strict=True)]
    return AUDIT["series_order"](metric, records)


class ThresholdAudit(unittest.TestCase):
    def test_bad_grid_sizes_are_rejected_before_division(self):
        for size in (0, -1, True, 1.0, "1"):
            with self.subTest(size=size):
                grids = [size, 2, 4]
                with self.assertRaises(AUDIT["Refus"]):
                    estimate(grids, grids, [1, 0.5, 0.25])
                with self.assertRaises(AUDIT["Refus"]):
                    estimate([1, 2, 4], grids, [1, 0.5, 0.25])

    def test_good_last_pair_does_not_hide_first_divergence(self):
        grids = [10, 20, 40]
        self.assertAlmostEqual(estimate(grids, grids, [0.01, 1, 0.25]), -math.log2(100))

"""Test migration safeguards and the scope of synthetic diagnostic witnesses."""

import math
import unittest

import check


class PreviewTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.records, cls.changes = check.preview(check.FOLDER.parents[4])

    def pair(self, case):
        source, parent = self.changes[f"validation/cases/{case}/case.toml"]
        record = self.records[case]
        exact_id = record["companion"]
        _, exact = self.changes[f"validation/cases/{exact_id}/case.toml"]
        return source, parent, exact, exact_id, record["exact_checks"]

    def test_inventory(self):
        self.assertEqual(len(self.records), 5)
        self.assertEqual(sum(len(record["exact_checks"]) for record in self.records.values()), 8)
        self.assertEqual(self.records["a11-thacker-plan"]["accuracy_class"], "pre-registered")
        self.assertEqual(self.records["l02-thacker-dix-periodes"]["accuracy_class"], "pre-registered")

    def test_setup_changed(self):
        source, parent, exact, exact_id, bounds = self.pair("a06-rupture-fond-sec")
        modified = exact.replace("cfl = 0.9", "cfl = 0.8")
        with self.assertRaisesRegex(ValueError, "setup"):
            check.verify_pair(source, parent, modified, exact_id, bounds)

    def test_apply_weaker_cap(self):
        source, parent, exact, exact_id, bounds = self.pair("a11-thacker-plan")
        weaker = exact.replace("value = 1e-12", "value = 1e-11")
        with self.assertRaisesRegex(ValueError, "Changed historical cap"):
            check.verify_pair(source, parent, weaker, exact_id, bounds)

    def test_make_invariants_optional(self):
        source, parent, exact, exact_id, bounds = self.pair("a11-thacker-plan")
        modified = exact.replace('class = "non-negotiable"', 'class = "pre-registered"')
        with self.assertRaisesRegex(ValueError, "Exact class"):
            check.verify_pair(source, parent, modified, exact_id, bounds)

    def test_remove_control(self):
        source, parent, exact, exact_id, bounds = self.pair("a11-thacker-plan")
        blocks = exact.partition('[[metric]]\nname = "min-depth"')
        modified = blocks[0] + "[verification]" + blocks[2].partition("[verification]")[2]
        with self.assertRaisesRegex(ValueError, "removed an invariant"):
            check.verify_pair(source, parent, modified, exact_id, bounds)

    def test_apply_unqualified_tolerance(self):
        source, parent, exact, exact_id, bounds = self.pair("l02-thacker-dix-periodes")
        threshold = (
            '[[metric.threshold]]\nconfig = "order1"\nkind = "max"\n'
            'value = 0.0\nbasis = "floating-point"\njustification = "Fault fixture."\n\n'
        )
        with self.assertRaisesRegex(ValueError, "Unqualified cap"):
            check.verify_pair(source, parent, exact.replace("[verification]", threshold + "[verification]"),
                              exact_id, bounds)
        with self.assertRaisesRegex(ValueError, "accuracy metric"):
            check.verify_pair(source, parent.replace("[verification]", threshold + "[verification]"),
                              exact, exact_id, bounds)

    def test_promote_before_ratification(self):
        source, parent, exact, exact_id, bounds = self.pair("a11-thacker-plan")
        with self.assertRaisesRegex(ValueError, "stay draft"):
            check.verify_pair(source, parent, exact.replace('status = "draft"', 'status = "ready"'),
                              exact_id, bounds)


def trajectory(frames, steps, width):
    check.require(len(frames) == steps + 1 and width > 0, "Incomplete trajectory")
    for frame in frames:
        check.require(len(frame) == width, "Incomplete snapshot")
    return [[check.finite(value) for value in frame] for frame in frames]


def depth_part(frames):
    return max(0, -min(map(min, frames)))


def sign_reversals(frames):
    reversals = 0
    for cell in zip(*frames, strict=True):
        signs = [math.copysign(1, value) for value in cell if value != 0]
        reversals += sum(a != b for a, b in zip(signs, signs[1:]))
    return reversals


def volume_drift(frames, area):
    volumes = [check.finite(math.fsum(frame) * area) for frame in frames]
    initial = volumes[0]
    check.require(initial > 0, "Nonpositive initial volume")
    return max(abs(volume - initial) / initial for volume in volumes)


def transposition_gap(x, y):
    return max(abs(a - b) for row_x, row_y in zip(x, zip(*y, strict=True), strict=True)
               for a, b in zip(row_x, row_y, strict=True))


class WitnessTest(unittest.TestCase):
    def test_depth_and_volume_monitor_every_step(self):
        clean = trajectory([[1.0, 0.0], [1.0, 0.0], [1.0, 0.0]], 2, 2)
        balanced = trajectory([[1.0, 0.0], [1.125, -0.125], [1.0, 0.0]], 2, 2)
        loss = trajectory([[1.0, 0.0], [0.875, 0.0], [1.0, 0.0]], 2, 2)
        self.assertTrue(check.below(depth_part(clean), 0.0))
        self.assertFalse(check.below(depth_part(balanced), 0.0))
        self.assertEqual(volume_drift(balanced, 0.5), 0.0)
        self.assertTrue(check.below(depth_part(loss), 0.0))
        self.assertTrue(check.below(volume_drift(clean, 0.5), 1e-12))
        self.assertFalse(check.below(volume_drift(loss, 0.5), 1e-12))
        for initial in (3.0, 5.0):  # Distinct L02-style normalization, without proposing a cap.
            frames = trajectory([[initial], [initial - 0.125], [initial]], 2, 1)
            self.assertEqual(volume_drift(frames, 0.5), 0.125 / initial)

    def test_sign_through_zero_and_mid_step_reversal(self):
        clean = trajectory([[0.5, 0.5], [-0.0, 0.25], [0.125, 0.0]], 2, 2)
        faulty = trajectory([[0.5, 0.5], [-0.0, -0.25], [-0.125, 0.25]], 2, 2)
        self.assertTrue(check.below(sign_reversals(clean), 0))
        self.assertEqual(sign_reversals(faulty), 3)
        self.assertFalse(check.below(sign_reversals(faulty), 0))

    def test_rectangular_transposition(self):
        x = trajectory([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], 1, 3)
        y = trajectory([[1.0, 4.0], [2.0, 5.0], [3.0, 6.0]], 2, 2)
        faulty = trajectory([[1.0, 4.0], [2.0, 6.0], [3.0, 5.0]], 2, 2)
        self.assertTrue(check.below(transposition_gap(x, y), 1e-14))
        self.assertFalse(check.below(transposition_gap(x, faulty), 1e-14))

    def test_missing_and_nonfinite_observations(self):
        for value in (None, float("nan"), float("inf"), -float("inf")):
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, "Missing or nonfinite"):
                trajectory([[0.0], [value], [0.0]], 2, 1)
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, "Missing or nonfinite"):
                check.below(value, 0.0)
        with self.assertRaisesRegex(ValueError, "Incomplete trajectory"):
            trajectory([[0.0], [0.0]], 2, 1)
        with self.assertRaisesRegex(ValueError, "Incomplete snapshot"):
            trajectory([[0.0], [], [0.0]], 2, 1)
        with self.assertRaisesRegex(ValueError, "Nonpositive initial volume"):
            volume_drift([[0.0], [0.0]], 0.5)


if __name__ == "__main__":
    unittest.main()

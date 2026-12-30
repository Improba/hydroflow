"""Small analytical and scoring fixtures. No solver, archive or performance run."""

import hashlib
import json
import sys
import unittest
from copy import deepcopy
from math import fsum
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import zoom_reference as exact
import zoom_scores as scores


class Protocol(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ref = exact.reference()

    def test_controls(self):
        self.assertTrue(scores.controls(self.ref)["passed"])
        self.assertFalse(any(exact.residuals().values()))
        self.assertTrue(all(exact.residuals(1).values()))

    def test_exact_inputs(self):
        h, q = exact.initial(0, 1)
        fine_h, fine_q = exact.initial(0, .25)
        for coarse, fine in ((h, fine_h), (q, fine_q)):
            for i, v in enumerate(coarse):
                self.assertAlmostEqual(v, fsum(fine[4*i:4*i+4])/4, places=12)
        for cut in exact.CUTS:
            self.assertEqual(exact.initial(cut, .25), (fine_h[4*cut:], fine_q[4*cut:]))
            v = self.ref["volumes"][str(cut)]
            self.assertAlmostEqual(v[0], 0, places=11)
            self.assertAlmostEqual(v[-1]-40*36, self.ref["dose"], places=11)
        self.assertGreater(self.ref["checks"]["jacobian_lower"], 0)

    def test_jump(self):
        result = exact.wall()
        for cut in exact.CUTS:
            t = result["arrival_s"][str(cut)]
            for dx in (1, .25):
                self.assertEqual(exact.arrival(cut, dx, t, .01)["error_s"], 0)
                with self.assertRaisesRegex(ValueError, "mistimed"):
                    exact.arrival(cut, dx, t - 8/result["speed"], .01)
        self.assertLess(self.ref["checks"]["speeds"]["counterexample_speed"], 0)

    def test_north_first_and_velocity_weighting(self):
        h = [1., 2., 3., 4., 5., 6., 7., 8.]
        u = list(reversed(h))
        self.assertEqual(scores._sample(0, 0, 1, 1, h, u),
                         {"stage": 4., "depth": 4., "discharge": 120.})
        h4 = [v for v in h for _ in range(16)]
        u4 = [v for v in u for _ in range(16)]
        self.assertEqual(scores._sample(0, 0, .25, 1, h4, u4),
                         scores._sample(0, 0, 1, 1, h, u))

    def test_cut_provenance(self):
        def grid(origin, dx, value):
            n = int((448-origin)*8/dx**2)
            h, u = [value]*n, [1.]*n
            return {"origin": origin, "dx": dx,
                    "frames": ((i, h, u) for i in exact.TIMES),
                    "volumes": {x: [value]*37 for x in exact.CUTS if x >= origin}}

        for name, cut, other, expected in (("A", 128, 160, 2.), ("B", 160, 128, 1.)):
            record = scores.outputs(name, [grid(0, 1, 1.), grid(cut, .25, 2.)])
            self.assertEqual(record["volumes"][f"{cut}:donor"], [1.]*37)
            self.assertEqual(record["volumes"][f"{cut}:inlet"], [2.]*37)
            self.assertEqual(record["volumes"][f"{other}:interior"], [expected]*37)
            self.assertEqual(record["gauges"]["96"]["depth"], [1.]*37)
            self.assertEqual(record["gauges"]["224"]["depth"], [2.]*37)

    def test_decision(self):
        examples, rows = scores._fixtures(self.ref)
        report = scores.compare(json.loads(json.dumps(examples)), self.ref)
        decision = scores.decision(rows, report, True)
        self.assertEqual(decision["baseline"], "C")
        self.assertTrue(decision["passed"])
        self.assertFalse(scores.decision(rows, report, False)["passed"])
        report["C"]["passed"] = False
        self.assertEqual(scores.decision(rows, report, True)["baseline"], "F")
        report["F"]["passed"] = False
        self.assertFalse(scores.decision(rows, report, True)["passed"])
        report["F"]["passed"] = True
        rows[0]["valid"] = False
        self.assertFalse(scores.decision(rows, report, True)["passed"])

    def test_every_timed_publication_is_scored(self):
        def fresh_digest(out):
            payload = json.dumps(out, sort_keys=True, separators=(",", ":"), allow_nan=False)
            return hashlib.sha256((payload + "\n").encode()).hexdigest()

        examples, rows = scores._fixtures(self.ref)
        report = scores.compare(examples, self.ref)
        for i, row in enumerate(rows):
            with self.subTest(request=i+1):
                name = row["name"]
                edited = deepcopy(examples[name])
                self.assertEqual(fresh_digest(edited), report[name]["output_sha256"])
                if name in "AB":
                    # Exercise both sides of the interface as well as the second section.
                    role = list(edited["volumes"])[(i//4) % 3]
                    edited["volumes"][role][18] += 0.11*self.ref["dose"]
                else:
                    v = edited["gauges"]["288"]["discharge"]
                    v[v.index(max(v))] += 2.
                    edited["peaks"] = scores._peaks(edited["gauges"])
                replay = deepcopy(rows)
                replay[i]["output_sha256"] = fresh_digest(edited)
                with self.assertRaisesRegex(ValueError, f"unscored publication at request {i+1}$"):
                    scores.decision(replay, report, True)

    def test_missing_and_invalid_publication_hash(self):
        examples, rows = scores._fixtures(self.ref)
        report = scores.compare(examples, self.ref)
        del rows[-1]["output_sha256"]
        with self.assertRaisesRegex(ValueError, "unscored publication"):
            scores.decision(rows, report, True)
        report["C"]["output_sha256"] = "bad"
        for row in rows:
            if row["name"] == "C":
                row["output_sha256"] = "bad"
        with self.assertRaisesRegex(ValueError, "unscored publication"):
            scores.decision(rows, report, True)

if __name__ == "__main__":
    unittest.main()

"""Short analytic records for fixed horizontal zoom post-processing, no solver run."""

from types import SimpleNamespace as Record
import unittest

if __package__:
    from . import zoom_ledger as ledger
else:
    import zoom_ledger as ledger


def uniform(origin=0, intervals=1):
    """Trivial flow through a test strip with a coarser clock than the physical runs."""
    dx = .25 if origin else 1.
    nx, ny = int((208-origin)/dx), int(8/dx)
    row = Record(h=(1.,)*nx, qx=(5.,)*nx, qy=(0.,)*nx)
    wall = Record(mass=row.qy, normal_left=(4.905,)*nx, normal_right=(4.905,)*nx, tangent=row.qy)
    cuts = tuple(c for c in (128, 160) if c > origin)
    state = (1., 5., 0.)

    def side(key, final=False):
        left = state if key != "west" else None
        right = state if key != "east" else None
        values = (5., 29.905, 29.905, 0.) if not final else None
        return tuple(Record(lo=j*dx, hi=(j+1)*dx, left=left, right=right,
                            trace_left=right, trace_right=left, source=(0., 0.), flux=values)
                     for j in range(ny))

    keys = ("west", *cuts, "east")
    faces = {k: side(k) for k in keys}
    steps = tuple(Record(index=i+1, start=i/intervals, end=(i+1)/intervals,
                         dt=1/intervals, rows=1, faces=faces.copy(), state=(row,),
                         wall_fluxes=dict(north=wall, south=wall), outflow_headroom=.5,
                         outflow_cell=0) for i in range(36*intervals))
    final = Record(index=len(steps), time=36., rows=1, state=(row,),
                   faces={k: side(k, True) for k in keys})
    return Record(x0=origin, y0=0., nx=nx, ny=ny, dx=dx, dy=dx, cuts=cuts,
                  boundaries=dict(west="supercritical_inflow", east="outflow"),
                  gravity=9.81, dry_depth=1e-6, steps=steps, final=final, refusal=None)


class LedgerTests(unittest.TestCase):
    def test_controls(self):
        report = ledger.controls()
        self.assertEqual(report["hidden_face"]["affected_face_intervals"], 1)
        self.assertIn("advection", report["mean"])

    def test_two_rates(self):
        full = uniform()
        self.assertTrue(ledger.audit(full)["eligible"])
        for x in (128, 160):
            local = uniform(x, 2)
            signal = ledger.replay(full, x)["supercritical_inflow"]
            self.assertEqual(signal["inflow_m2_s"]["series"]["samples"][-1],
                             {"time_s": 35., "value": 5.})
            self.assertTrue(ledger.audit(local)["eligible"])
            self.assertEqual(ledger.volumes(local)[x], [40*t for t in range(37)])
            calls = []
            result = ledger.transfer(full, local, x, lambda *entry: calls.append(entry))
            self.assertEqual(len(calls), 72*3)
            self.assertEqual(calls[-1][-1][0], ("mass", 20., 20., 0., 0.))
            self.assertEqual(result["composite"]["final_m3"], 208*8)

    def test_one_sided_limits(self):
        full = uniform()
        local = uniform(160, 2)
        local.final.faces["west"][-1].trace_left = (1., 5.01, 0.)
        with self.assertRaisesRegex(ValueError, "nonuniform face"):
            ledger.transfer(full, local, 160)
        local = uniform(160, 2)
        for f in local.final.faces["west"]:
            f.trace_left = (1., 5.01, 0.)
        with self.assertRaisesRegex(ValueError, "projected trace"):
            ledger.transfer(full, local, 160)
        with self.assertRaisesRegex(ValueError, "missed donor knot"):
            ledger.transfer(uniform(intervals=2), uniform(160), 160)

    def test_challenges(self):
        donor = uniform()
        for x in (128, 160):
            faces = uniform().steps[0].faces[x]
            for f in faces:
                f.flux = (5.2, 31.945, 31.945, 0.)
            donor.steps[3].faces[x] = faces
            result = ledger.mutations(donor, x)
            self.assertEqual(result["first_peak_step"], 4)
            self.assertEqual(result["rotated_volume_difference_m3"], 0.)
            self.assertEqual(result["shifted"]["duration_s"], 2.)
            self.assertEqual(result["raised"]["duration_s"], 1.)

    def test_replay_discharge_only(self):
        full = uniform()
        self.assertEqual(set(ledger.replay(full, 128, True)["discharge"]),
                         {"inflow_m2_s", "tangent_m_s"})
        local = uniform(128, 2)
        full.boundaries = local.boundaries = dict(west="discharge", east="level")
        self.assertEqual(ledger.discharge(full, local, 128)["intervals"], 72)

    def test_outflow_and_storage(self):
        tr = uniform()
        tr.steps[3].outflow_headroom = -.1
        with self.assertRaisesRegex(ValueError, "D1 outflow"):
            ledger.audit(tr)
        tr = uniform()
        row = tr.steps[5].state[0]
        tr.steps[5].state = (Record(h=(1., 1.01, *row.h[2:]), qx=row.qx, qy=row.qy),)
        with self.assertRaisesRegex(ValueError, "wall pressure"):
            ledger.audit(tr)

    def test_inlet_refusal(self):
        tr = uniform(160)
        tr.boundaries["east"] = "wall"
        tr.steps = tr.steps[:20]
        tr.final.index, tr.final.time = 20, 20.
        bad = (2., 2., 0.)
        tr.final.faces["west"][0].right = bad
        tr.final.faces["west"][0].trace_left = None
        tr.refusal = Record(index=21, time=20., side="west", cell=0, state=bad)
        result = ledger.local_loss(tr, uniform())
        self.assertTrue(result["lower_bound"])
        self.assertEqual(result["first_margin"]["time_s"], 20.)
        self.assertEqual(result["absolute_volume_m3"], 0.)
        tr.refusal.side = "east"
        with self.assertRaisesRegex(ValueError, "unrelated abort"):
            ledger.local_loss(tr, uniform())


if __name__ == "__main__":
    unittest.main()

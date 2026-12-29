# Inlets, outlets and periodic boundaries

[Model and equations](../../../../../docs/science/models/shallow-water-2d.md)
· [Input contract](../../../../../docs/contracts/hydraulic-study.md)
· [Interpret the volume ledger](../../../../../docs/guides/cli.md#record-a-hydraulic-verification-trace)

See the [subsequent replay](replay/README.md) for the hosted timeout,
stronger repeated-budget guard and updated profile evidence.
The [latest replay](transpose/README.md) records the second timeout,
the still-water transverse flux guard and the revised CI build.

## Evidence

HydroFlow evaluated both grid orientations and all four rows for each
strip. The criteria come from the frozen cases. No reference or threshold
changed. The CLI writes elapsed time, depth and both discharges for each
accepted step. The verifier checks the records and retains the trajectory
digests, input digests, volumes and first warning times.

- [Smoke](smoke.json) covers a bump with subcritical flow, a hydraulic
  jump and a transcritical outlet (A07). A08 starts from registered cell
  averages on the [MacDonald bed](../channel-bed/README.md). Independent
  regeneration from the analytical function matched all 200 bed elevations.
  The measured jump locations differ from their targets by about 0.041 m
  on the bump and 0.167 m in the frictional channel.
- A09 checks steady uniform Manning flow through the end cells. A10 checks
  decay through free outlets. Its final relative discharge error is about
  8.44%. The full traces show no sign reversal.
- [Rapid](rapide.json) adds five L03 grids on a steep bed. Depth error
  decreases at every refinement. L04 checks the shifted periodic seam at
  eight ratios and compares each step with the independent implicit
  velocity recurrence. L08 still requires worker-count control.
- [Standard](standard.json) retains the longer conservation, oscillation and
  robustness checks. Skips and drafts are excluded from the pass count.

The [CLI tests](../../../../../crates/hydroflow-cli/tests/verification/boundaries.rs)
check the volume of a time-varying input through its knots, distinguish
return flow from net flow and reject an incompatible stage after the first
update without publishing a partial trace. At a free outlet the solver
copies the adjacent state. The transcritical test records approximate use
during startup. No general transient stability guarantee follows from
these steady comparisons.

## Computation and replay

In the `1266ffe` build, the single-threaded solver reused identical face
evaluations on wall-bounded grids when bed, coefficients and conserved
arrays repeated bit for bit along one axis. That build evaluated the
budget separately for every cell. The [updated guard](replay/README.md)
also permits shared updates when both walls and the transverse interior
have bitwise identical fluxes. A difference restores individual budget
checks and requires rechecking symmetry before reuse. Every open face
is still evaluated separately. The [equivalence tests](../../../../../crates/hydroflow-engine/src/solver2d/tests/repeat.rs)
include signed zeros, partial blocks, tangential forcing and periodic seams.

| Archived run | Revision | Scope |
|---|---|---|
| [Initial smoke](first.json) | `9b1a633` | Sequential release build before reuse. Sum of case durations 30.71 s |
| [Concurrent smoke](parallel.json) | `f9e707d` | Independent cases scheduled together. The [negative control](parallel-control.json) stays separate |
| [Initial rapid](before.json) | `4cd5ac7` | Full grids before reuse, including both slopes |
| [Two-core check](timed.json) | `1266ffe` | CI profile with CPU affinity limited to two physical cores on the reference machine, including the [negative control](timed-control.json) in the [timing](timed.log) |

Prepare the [basin inputs](../basins/README.md) at the source revision
identified by each final report. Use a single local profile at a time.

```sh
export CARGO_PROFILE=release
scripts/validate.sh smoke
scripts/validate.sh rapide
scripts/validate.sh standard
```

Report times can overlap for independent smoke cases. Each trajectory
still has one solver thread. Timing comparisons include different builds
and CPU scheduling, so they cannot isolate a single optimization.

At clean source `1266ffeea87dbd35b5fbd348b1f9edece45627ec`, 19 smoke,
23 rapid and 26 standard cases passed. Standard case durations total
274.47 s. Only L08 remains skipped in rapid and standard. L05 and L06
are unscored. The 17 previously passing [friction cases](../friction/README.md)
match the new standard results for all metrics and trajectory hashes.
All 23 rapid cases also match their full-grid results before reuse,
including the volumes and first warning times.

The two-core check used `taskset -c 0,1 python3 -B scripts/check_smoke.py`
after a CI build. The clock included the separate fault check, giving
17.03 s. A separate single sample on the unrestricted host took 10.53 s
for the [wrapper](smoke-1.json), 10.10 s for the [executable](xtask-1.json)
and 0.72 s for the [negative control](control-1.json). Only these profile
times in the [measurement log](../../../measurements.jsonl) cover real
hydraulic calculations. The worker throughput sample is synthetic.

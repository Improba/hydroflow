# Two transitions on the higher-band packet

**Reject both fixed placements for this packet.** One shared state crosses
the two changes in vertical degree. Both placements pass the outward
journey. On the way back both miss the histories of directional elevation
and bed pressure at both probes. All peak, travel and spurious reflection
checks pass on both layouts. The signal miss is already present at D,
before the returning packet centre enters the region again.

The [protocol](region-protocol.md) was frozen at
`b938be16c79c45d7e7af673e6961a6624d679820`. The two regions contain 319
quintic faces each. Their endpoints and all other faces are cubic. They
are mirror placements about the midpoint of the two probes. The launch,
probes, boundaries and packet direction stay fixed.

## Observations

The [complete report](../../validation/reports/research/region-results.json)
includes every comparison. The table pairs relative L2 history errors in
directional elevation and raw bed pressure. Each must be at most 0.35.
Lag is the signed time of maximum correlation in each prescribed window.
The two layouts have the same discrete lag at each passage.

| Journey | Probe | 26 to 46 m | 22 to 42 m | Lag (s) |
|---|---|---:|---:|---:|
| Periodic outward | U | 0.08172, 0.08802 | 0.08172, 0.08870 | 0 |
| Periodic outward | D | 0.20281, 0.19925 | 0.20284, 0.19932 | 0.125 |
| Walls outward | U | 0.08158, 0.08815 | 0.08158, 0.08868 | 0 |
| Walls outward | D | 0.20267, 0.20005 | 0.20272, 0.19984 | 0.125 |
| Walls return | D | 0.43839, 0.41920 | 0.43846, 0.41871 | 0.250 |
| Walls return | U | 0.56716, 0.55504 | 0.56730, 0.55574 | 0.375 |

At U on return the uniform cubic gives 0.72804 and 0.69886, the
uniform quintic 0.31860 and 0.31309. The regions improve both histories
over the cubic. Moving the region by four metres changes neither decision.
The largest spurious directional errors are 0.02316 A and 0.02340 A,
below 0.03 A. These are differences from the reference, not isolated
[junction reflection coefficients](wave-junction.md).

## Checks and reproduction

The [native evolution](../../scripts/research/region_motion.py) solves
for midpoint acceleration after eliminating elevation and pressure.
With `s = dt/2` the matrix is `M + s² BᵀB` and the load is
`Bᵀ(η − s Bψ)` at the start of each step. Reconstruct the eliminated
pressure from that acceleration. A separate mass solve gives the
instantaneous bed pressure at each save. The mixed faces share their
whole active profile with the adjoining cells.

The [checker](../../scripts/research/check_region.py) independently
integrates the weak equations in monomial coordinates. Over the eight
trajectories the largest scaled check is below `5.08e-13`. The
uniform controls agree with the [higher-band calculation](detail-results.md)
to within `1.04e-12` on all saved cells and `4.89e-13` on all archived
probe signals in their respective scales. All are below `1e-10`.
The [preflight](../../validation/reports/research/region-controls.json)
accepts eight clean controls and rejects 32 physical and eight structural
faults. The driver also rejects unsupported shear.

The first comparisons stopped at the uniform cubic wall control.
The JSON baseline sorts gate names and the live scorer iterates in
declaration order. Both contained the same six failures. Comparing
sorted pairs of passage and gate names fixed the bookkeeping before
any mixed packet ran. No scores, limits or layouts changed.

Independent review reproduced the first report at `0e156a6` and found
two missing details. The checker originally kept only the larger force
residual across the two faces of each transition and omitted the test
index on stationarity. The final replay keeps the two individual face
records as well. A third entry in a force index identifies the test
`y`, `y³` or `y⁵` by 0, 1 or 2. In a stationarity index, 1 and 2 identify
`y³ − y` and `y⁵ − y`. The control manifest records the updated checker
digest. The physical checks, controls and thresholds are unchanged.

Run the [driver](../../scripts/research/measure_region.py) from the
repository root with Python 3.12.3, NumPy 2.6.0 and SciPy 1.18.1.
Use a new archive directory. A failed signal is evidence. A failed
verification stops the run before the final report.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
mkdir -p .work
python -I -B scripts/research/measure_region.py --archive .work/traces > .work/result.json
cmp .work/result.json validation/reports/research/region-results.json
```

The archive holds the probe streams and individual records. Native
fields are checked and hashed as they stream. Regenerate them by
iterating the solver blocks in the protocol order.

## Decision boundary

These measurements concern linear waves on a flat bed at known zero
shear. No structural, timing or physical qualification follows. Keep
the [failed U4 decision](patch-trial.md) and defer U5. The useful next
question is whether accumulated propagation error in the cubic portions
can explain the deficit without invoking a large interface loss. Use
the recorded fields and uniform dispersion laws before testing another
layout. Do not select placements from these observations.

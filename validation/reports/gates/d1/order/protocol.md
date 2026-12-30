# Cost and accuracy of coarsening with a limited reconstruction

Agent-designed research protocol for [O8](../../../../../docs/plans/d1.md#d1-10-second-order-trial),
30 December 2026. Can a coarser wet-bed calculation reduce error without
increasing time to solution? Use the D1 solver and evidence at `1c12d26`
as the baseline. The [D1 results](../evidence/README.md) were known
when choosing the comparisons.
Freeze this protocol and obtain written independent review before the
first trial calculation, including warm-ups. Preserve its digest with
the results. The [case lock](../../../../cases.lock), scientific verdicts
and [validation protocol](../../../../../docs/science/protocol.md)
stay unchanged. The two-day cap includes analysis.

## Comparisons

Run both methods on every analytical grid. Compare each fine first-order
run (O1) with the next coarser prototype run (O2). Compare physical
observables on their own exact cell averages at the same time. Include
both adjacent pairs even if the decision is already negative.

| Problem | O1 fine to O2 coarse | End time | Error or diagnostic |
|---|---|---|---|
| [A12](../../../../cases/a12-onde-simple/case.toml) | 400 to 200, 800 to 400 | 0.6564282340950668 s | Worst strip depth integral |
| [L10](../../../../cases/l10-manufactured-vortex/case.toml) | 32 to 16, 64 to 32 per side | 1 s | Area integrals for depth and each discharge |
| [Córdoba](../../../../cases/m01-ressauts-obstacle/case.toml), experiment 1 startup | 996 by 27 to 332 by 9 | 1 s | Bed representation, volume closure and field differences only |

Use the linked physical setups, binary64, `g = 9.81`, dry cutoff
`1e-6 m`, CFL ceiling 0.9 and one worker. Shorten the last step
to the prescribed time with no intermediate stops.

* A12 uses the 20 m flat strip with four rows of squares in each
  orientation. Its width changes with spacing. Only the longitudinal
  solution is compared. Initialize with the D1 eight-point Gauss rule
  for depth perturbation and discharge. Use the three locked simple-wave
  CSVs at half breaking time. Take the maximum of
  `sum(abs(h - h_ref) * dx)` across every row along the wave in x and y.
* L10 uses the 20 m square with cell-center bed. Initialize and compare
  to the steady solution in the case file, including both sinc factors
  for the discharge means. Sum `abs(U - U_ref) * dx * dy` over all
  cells separately for each of `h`, `qx` and `qy`. Both problems use
  reflecting walls and zero friction.

## Schemes

O1 uses the unchanged [D1 model](../../../../../docs/science/models/shallow-water-2d.md),
including Xia reconstruction, HLLC, forward Euler and implicit Manning.
O2 is a disposable wet-bed prototype. Limit stage and both velocity
components separately in each direction. For backward and forward
differences `a,b`, take the monotonized central increment
`minmod(2a, (a+b)/2, 2b)`, zero at a sign change and otherwise the
signed smallest magnitude. Add or subtract half the increment. For
wall stencils reflect normal velocity and extend other quantities
evenly, then mirror the reconstructed trace. At open ends copy the
center for limiting and use the D1 physical face closure, including
the one-sided source and strict subcritical checks.

At interior faces subtract the arithmetic mean bed from the two
reconstructed stages. Use D1 HLLC on the wet traces. For each adjacent
cell add `g (h_cell + h_trace) (z_face - z_cell) / 2` to the normal
momentum flux on its side. At rest this restores cell pressure in
exact arithmetic. Include the explicit Manning source from the
current stage in each Euler evaluation. For that full operator L use
SSPRK2 with `A = U + dt L(U)` then `U_new = (U + A + dt L(A))/2`.
Use equal weights for the two boundary volume increments.

Compute the O2 bound `0.9 / (ax/dx + ay/dy)` over centers and traces,
using the maximum absolute velocity plus gravity wave speed in each
direction. Start at the first-stage bound subject to the time target.
If the next stage requires a shorter step, halve the step, recompute
A and reassess. Reuse unchanged first-stage fluxes. Count retries,
stop after eight halvings if still inadmissible. Check outgoing volume
against available depth at each Euler update. Abort on nonfinite data,
dry cells or traces, overdraw or incompatible boundaries. Preserve the
failure. There is no dry-front fallback, positivity theorem or claim
of second order at a limiter switch, open boundary or jump.

## What the measured problem can establish

The [D1 finding](../evidence/steady.md) stands. Experiments 1 to 7
did not settle and experiment 8 lost its admissible outlet condition.
M01 remains `execution-error` with no score. The
[locked rule](../../r0/cordoba-score/README.md) requires all eight
experiments and the first qualifying steady observations. Never
compare an unsettled surface with measured steady stage. Never use
the 0.2 mm target for another quantity.

Use the first numbered experiment for a separate, bounded startup
diagnostic. One simulated second exercises terrain, friction and both
open boundaries within a fraction of the first 10 s sampling window.
The numerical initial state has no corresponding observed transient.
Obtain it from the [verified input generator](../../../../../scripts/cordoba.py).
Preserve the outlet coordinate and measured stage, 14.94 m reach,
0.405 m width, imposed `0.0741 / 0.405` discharge per unit width,
zero transverse velocity, side walls and Manning coefficient 0.01.
Use 0.015 m squares for O1. Three is the smallest nontrivial common
integer coarsening of the two dimensions. The 0.045 m squares share
the same outer faces. Take the center sample of each three-column
group for bed and initial depth, at zero-based index `3k + 1`.

Add one untimed O1 run at 1992 by 54 with 0.0075 m squares. Use
the same inlet and outlet faces. Evaluate the original bed formula
and starting stage at its own centers with the same analytical
crest and transition. This extra refinement supplies a common
numerical comparison while keeping the experiment bounded.

1. Quantify how the grid represents the laboratory bed. Use corrected
   coordinates M and bed values O on rows 4 through 177, excluding
   the entire outlet row 178. At every M interpolate the model bed
   between adjacent cell centers. Reject missing or unbracketed points.
   Report the mean and maximum absolute difference in metres across
   all 174 stations for each grid. These discrepancies include the
   [bed fit](../../r0/steady-profiles/README.md) and sampling. They
   cannot establish a hydraulic improvement.
2. Record the signed volume residual for each calculation. Compare
   final conserved fields separately for depth (m) and both unit
   discharges (m²/s). Restrict by arithmetic averaging of aligned
   equal-area cells. Report maximum absolute differences on the
   following supports.

   | Grid for differences | Pairs |
   |---|---|
   | 996 by 27 | Timed O1 against two-by-two means of the untimed O1 |
   | 332 by 9 | O2 and three-by-three means of timed O1, each against six-by-six means of untimed O1, and against each other |

   Use the latter support to compare the two discrepancies. The
   common finer solution shares O1 biases. Differences mix resolution,
   initialization, source discretization and integration effects.
   They supply no truth standard, measurement score or threshold.

Credit for the derived bed comparison and forcing goes to Francisco
Nicolás Cantero-Chinchilla and Óscar Castro-Orgaz,
[ROLLER v.2](https://doi.org/10.5281/zenodo.10581318),
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Execution and controls

1. Verify the lock, case and reference digests, including the offline
   workbook and the [D1 smoke archive](../evidence/smoke.json) baseline
   provenance. Record the base, trial source and executable digests,
   toolchain, CPU, worker count, date and input identities.
2. Before hydraulic runs, exercise the checks on deliberately faulty
   fixtures. Reject a bad digest, missing or duplicate orientation,
   altered initial datum, wrong final time, false volume balance,
   zero or nonfinite error and a fabricated steady score. Require a
   first-order slope to fail the O2 screen. Separately fail a series
   with adequate slope but worse paired error and one with slower
   paired time. Keep control outcomes. Stop on an undetected fault.
3. Use a single local release build at low priority, with no concurrent
   long run. Warm each of the 20 timed configurations once and make
   the extra untimed Córdoba calculation once. Verify the initial
   state, contiguous accepted steps, full time coverage, finite wet
   fields and minimum depth, including accepted O2 Euler outputs and
   final averages. Record accepted steps and retry counts. Recheck
   volume from the fields and net integrated boundary inflow B in m³.
   Require
   `abs(V_end - V_start - B) <= 32 * 2^-52 * (nx*ny + 2*steps + 1) * (V_start + abs(B))`.
   This gross fault check budgets binary64 roundoff for cell summation
   and two stage contributions per step with headroom for flux and
   update arithmetic. It provides no bound on solution error.
4. Time five fresh integrations per timed configuration, sequentially in
   pairs. Start with O1 then O2 and reverse on alternate repetitions.
   Pair the remaining smallest O1 and largest O2 grids for scheduling
   only. Use the same monotonic timer scope for both methods. Include
   solver work, stages and retries. Exclude input generation, parsing,
   reference comparisons and serialization. Verify repeatable final
   fields against the warm run. Keep every positive elapsed time in ns.
   For A12 add x and y times by repetition before taking the median.
   Use medians for decisions. Timings describe these implementations,
   including any reuse on repeated rows, on this machine only.

## Decision fixed before execution

* Report all three positive finite errors and both `log2(E_N / E_2N)`
  slopes for each smooth metric and method. O1 must reproduce D1 step
  counts exactly and errors within `1e-10` relative. This implementation
  check allows for independent elementary
  functions and reductions over up to 4096 cells. The frozen O1 minimum
  slope of 0.8 applies to both pairs.
* For O2 require both slopes at least **1.8** for every metric. This
  research target uses the formal smooth order two minus the same
  two tenths as the [R0 smooth criterion](../../r0/order-minima/README.md).
  The centered linear reconstruction has quadratic face error on
  smooth unlimited stencils and SSPRK2 matches the time expansion
  through the quadratic term. Finite grids and limiting can lower
  observed order. The R0 proof covers O1 alone. A product threshold
  would need independent justification.
* Require each coarse O2 analytical error to be at most the corresponding
  fine O1 error. Require the O2 median time to be at most the O1 median
  in every comparison, including Córdoba startup. Report each ratio
  separately. A gain in one component cannot offset a loss in another.
  At least one analytical error must strictly decrease.
* A positive numerical recommendation requires all controls, complete
  valid runs and every criterion above. Record failures or missing
  evidence separately and retain unaffected comparisons. A failed
  or inconclusive trial leaves F-2D-004 under consideration and D1-11
  closed. Even a positive numerical result would need independent
  review of the missing hydraulic measurement evidence, a catalogue
  decision and a separate cap before implementation.

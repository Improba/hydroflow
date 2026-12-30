# Fixed horizontal zoom verification

[Q7](../../../../../docs/PRODUCT.md#6-open-questions) asks whether one
coarse calculation can drive a cheaper, more accurate local study.
Freeze this technical experiment and obtain independent V4 agreement
**before trial code**. Use D1 at `e29862f`. Keep production uniform.
This tests horizontal transfer on a synthetic strip only. It cannot
qualify laboratory accuracy, vertical closure, a reach or an adaptive mesh.

## One request, four runs

Use the [D1 CPU study](../../../../../docs/contracts/resume.md) with
binary64 HLLC, gravity 9.81 m/s², CFL 0.9, dry depth 1e-6 m and no friction.
The bed is zero, 0 to 448 m east by 0 to 8 m north. Use mirror side walls,
west supercritical inflow (depth 1 m, inward discharge 5 m²/s, zero tangent)
and east free outflow. Save depth and both velocities on the native grid
at every integer second from 0 through 36 inclusive. Keep D1 diagnostics
and caps. The largest grid has 1,792 by 32 cells and 36 output intervals.

| Run | Square cells | Coverage |
|---|---|---|
| C | 1 m | Full coarse study |
| F | 0.25 m | Full fine study |
| A | 1 m then 0.25 m | New complete C then full width from x = 128 m to 448 m |
| B | 1 m then 0.25 m | New complete C then full width from x = 160 m to 448 m |

Each comparison uses the same initial water and forcing. Let `a` denote
initial easting in metres. Advect this compact simple wave on a current,
using the homogeneous Saint-Venant equations in Delestre et al., SWASHES
§2.2 ([sources](../../../../../docs/science/bibliography.md), keys
`delestre2013swashes` and `projet2026solutions`).

```text
r = (a - 80)/40                 b = max(0, 1-r²)²
c0 = sqrt(g)                    c = c0 + b/8
h = c²/g                        u = 5 + 2(c-c0)
qx = h u                        qy = 0
x = a + (u+c)t
```

The invariant `u-2c` is constant. The minimum Jacobian through 36 s is
bounded below by `1 - (3/8)(36/40)·8/(3 sqrt(3)) > 0`. Verify this,
strictly outgoing characteristics, support inside the channel and passage
of the crest beyond the last gauge. An independent reviewer derives and
checks the reference and residuals from the equations. Initialise **cell
averages** of h and qx. For both inputs and scoring, invert the increasing
map by bracketed bisection, split at a = 40 and 120, integrate against
`dx/da` (degree at most 15 in r, eight-point Gauss suffices). Cross-check
against polynomial primitives or a higher order rule to 1e-11 absolute
SI per mean (allowing roughly 100 binary64 rounding units at channel
length scale). Check zero symbolic continuity and momentum residuals,
initial projection and constant excess volume. Alter the propagation
speed by 1 m/s and require a failed residual. An unresolved reference
blocks scoring.

## Outputs and decision limits

Read the published fields. At x = 96, 224, 288 and 352 m, use the square
`[x,x+1] × [4,5]` m for point depth and stage and the same 1 m longitudinal
average across all 8 m for section discharge (sum face widths times
depth times east velocity **before** averaging along x). Weight by overlap.
For A and B use their own donor strictly upstream and local fields downstream.
Compare each run directly to the exact averages. Also report A and B
against F. No interpolation, continuous peak or arrival claim.

All four requests include cumulative volume across **both** sections
at every save. Integrate actual eastward numerical fluxes from the
indicated run and grid. Score each listed history separately.

| Request | x = 128 m | x = 160 m |
|---|---|---|
| C or F | Own interior | Own interior |
| A | A donor interior and A receiver inlet | A receiver interior |
| B | B donor interior | B donor interior and B receiver inlet |

At the active interface retain both removed and admitted histories.
Never add them together or substitute a discarded overlap or a different
run, even if its numerical values agree.

* At **each** gauge require the sum of absolute errors over all 37 times
  divided by the sum of absolute exact departures from ambient to be at
  most 0.10 for depth, stage (ambient 1 m) and discharge (40 m³/s).
  For each series bound absolute sampled peak error by 0.10 times its
  exact sampled peak rise. Reject zero denominators. Retain the series,
  SI errors and peak times. This requests resolution of a tenth of each
  pulse, without letting base flow dilute the error.
* At each cut compare each cumulative volume in m³ to
  `40 t + D - 8 ∫[0,cut] (h(x,t)-1) dx`, where
  `D = 8 ∫[40,120] (h(a,0)-1) da`. Limit absolute error to
  0.10 D at every save and 0.01 D at completion, when all excess has
  crossed and timing no longer explains a dose error.
* The primary local error E is the arithmetic mean of the three downstream
  normalised depth history errors. For **each** placement require
  `E_C - E_zoom >= max(0.01, 0.20 E_C)`. Require both an absolute gain
  of one tenth of the allowed error and removal of a fifth of coarse
  error. A tie, small denominator or a win on only one placement cannot
  establish the benefit.

These are prospective output requirements for this Q7 cost comparison,
separate from the locked validation matrix and its error-level calibration.

## Transfer audit

Instrument a disposable build without changing the stepping arithmetic.
Record from the update itself every applied cut and boundary flux, actual
dt, start and end, step, face spans, both adjacent states and traces,
including the final states. Verify contiguous coverage and positive dt.
Do not infer a numerical flux from saved fields. Lossless repeated-row
storage requires proof of equality for every row at every step. Bind
each history to its study, run, cut and digest. Finish and publish the
donor first. Read its history back. For flat outgoing flow use upstream
depth, **applied** east mass flux per width and zero tangent as a held
supercritical inlet on four aligned subfaces. Use a single full-side
signal only after checking uniformity. Clip receiver steps at every donor
knot. Never smooth, renormalise or feed changes back.

1. Check both one-sided limits at each change, including the first and last
   applicable states. For each space-time intersection compare downstream
   signed removed and admitted amounts from actual fluxes. Multiply by
   overlap width and each update's dt times its fraction of elapsed clock
   covered. Keep interval and prefix residuals by face and in total.
   Separately audit mass, normal advection, pressure `g h²/2`, tangential
   transport and bed source (zero). Match advection plus pressure plus
   source to applied normal momentum per unit density and check the
   tangent separately. On this flat outgoing branch compare to
   the upwind physical flux. Require complete disjoint coverage, matching
   projected traces and widths.
2. Independently sum stored water and applied external volumes initially
   and after each accepted step. Close full, donor, upstream-only donor
   and receiver budgets. At every donor endpoint close the composite
   using upstream-only storage plus receiver storage and only physical
   exterior fluxes. Require finite states, nonnegative depth and D1 outflow
   guards throughout. Reject incomplete archives, unexpected warnings,
   nonfinite quantities, missing intervals and any unverified bound.
3. For each equality use absolute tolerance `128 ε N S` in SI,
   `ε = 2^-52`. S is the maximum of 1, initial storage if applicable,
   and sums of absolute amounts on either side of that equality. N is
   one plus the number of contributing updates on both clocks. For a
   single overlap include in S the largest absolute compared flux density
   times width times max(1 s, end time) to cover dt versus clock subtraction.
   Use compensated sums. The factor budgets arithmetic, clock subtraction
   and reduction roundoff per step, including an absolute test at zero.
   Check exact knot coverage and identifiers separately.
4. In all outgoing runs require `u-c > 0.1 c` at each cut, inlet, outlet,
   projected trace and adjacent state, every face and common interval.
   The 10% buffer excludes near-critical data. Also check every wet cell
   and trace initially and at every update for the outgoing envelope
   `0.95 ≤ h ≤ 1.15` m, `4.8 ≤ u ≤ 5.5` m/s, zero transverse flow.
   This encloses the exact wave and rules out incoming finite jumps.
   The two wet Riemann wave curves at depth 1.5 m have combined velocity
   drop at least `2(1.5-1.15) sqrt(g(1.5+1.15)/(2·1.5·1.15)) > 0.7`.
   Hence intermediate depth is smaller and even a left shock travels at
   least `4.8 - sqrt(g·1.5(1.5+0.95)/(2·0.95)) > 0`. Verify the bounds
   independently. Reject dry, reversed, subcritical, unbounded and
   backwater states. No hydraulic control is represented or admissible.

## Attempts to falsify the checks

First require each guard to reject a faulty fixture for the intended
reason. Include a missing bound, a gap or duplicate, wrong width, dry
mismatch, reversal, one subcritical subface for one interval hidden by
the mean, a drowned control (downstream h = 2 m at q = 5 m²/s),
negative depth and perturbed storage. Challenge the finite-jump screen
even with both endpoints supercritical. Join (h,u) = (1,5) by a left
shock to (4,U), `U = 5 - 3 sqrt(5g/8)`, then by a right rarefaction to
`(36,U + 8 sqrt(g))`. Check the negative shock speed independently.
Test zero flow with equal depth and balanced pressure at rest as an
operator check only. Change one datum. Substitute time-mean discharge
at constant depth for two equal intervals with 5 and 6 m²/s. Mass sums
agree but advective impulse must fail independently. Reject a missing
frame, missing second cut, wrong source grid, changed peak, shifted
reference, unchanged coarse copy, wrong digest, reused donor, omitted
donor time or publication, noisy pairs and an inaccurate faster candidate.

Run these physical and history challenges at **both** cuts outside timing.

* On the real donor history increase the first maximum mass flux by 1%
  for one donor interval.
  Separately rotate the complete held trace by 1 s modulo 36 s, splitting
  intervals as needed. Verify the second mutation preserves total volume.
  Require rejection against the original per-interval ledger in both
  cases even with refreshed file hashes.
* Shorten the east end to 208 m. Start at uniform h = 1 m, u = 5 m/s
  without the pulse. Close the east wall at time zero. In full C and F
  require the reflected shock to cross each cut by 36 s. Independently
  solve `5 = (H-1) sqrt(g(H+1)/(2H))` for H > 1, check both jump balances,
  and set shock speed magnitude `s = 5/(H-1)`. For every row compare
  predicted cut arrival `(208-cut)/s` with the first accepted time when
  the adjacent downstream depth exceeds `(1+H)/2`. Require absolute
  timing error at most `4 dx/s + dt`, using that grid's spacing and
  crossing step. This gross timing screen allows one cell for the
  footprint, three for a smeared front and one sample interval. The
  spatial allowance is at most one eighth of the distance between cuts.
  Reject a synthetic arrival shifted by 8 m of travel. Require detection
  and ineligibility of the reflected runs even when timing passes.
  Separately drive each local wall run with the actual uniform trace
  from an unobstructed C run so the donor remains supercritical. Require
  loss of local margin at the inlet or D1 refusal there with the offending
  state. An earlier unrelated abort proves nothing.
* Separately on the shortened channel use h = 1 m, u = 1 m/s, prescribe
  west discharge alone (1 m²/s) and east stage 1.1 m from time zero.
  Replay C discharge alone at each local inlet. Require exclusion from
  time zero. Report the stage histories and maximum absolute discrepancy
  against full F over the first metre downstream of each cut.

Preserve each refusal, first affected face and time, duration and affected
absolute volume summed over offending face intervals once. Mark truncated
observations as lower bounds. Never publish an adverse run as eligible.

## Execution and cost

Planned command from the root, outside CI, after protocol review.

```sh
python3 scripts/research/measure_nesting.py zoom
```

Use a fresh labelled directory under `.work/`, the reference laptop,
niceness 10, one fixed physical core and one CPU worker, no concurrent
builds or other loads. Record affinity, effective workers and environment.
Pin inputs, reference, scripts, patch, locked release CLI and runner by
SHA-256 before measurements. Verify generated replay inputs against the
warm-up hashes. Use `hydroflow --root STORE run STUDY` with
fresh stores. Check instrumented uniform outputs against stock D1 for
identical fields and hydraulic diagnostics. Validate manifests, hashes,
all frames, diagnostic maps and step counts. Require repeatable numerical
outputs. Include the same observations and diagnostic policy in every run.

Warm each once separately. Time four blocks in order `C F A B`,
`B A F C`, `C F A B`, `B A F C`. No discarded samples. Use monotonic wall
time from request launch before preparation through final publication,
including all CLI processes, diagnostics, history writes and reads,
projection, both solves and both archives for each zoom. In every request
include extraction and publication of all series at four gauges, sampled
peaks and both cut volumes, including both sides at an active interface.
Exclude compilation and independent post-run verification in every case.
Record stage boundaries, all totals and ratios, steps, peak process-tree
memory and bytes by archive and history. Limit each request to 300 wall
seconds.

Qualify a uniform grid only if it passes every output, archive and safety
requirement in every run. Choose the qualifying uniform run with lowest
median time (C wins ties).
Require complete evidence from both uniform grids and both placements.
Pair by block. For each zoom require median time ratio to that baseline
at most 0.80, every ratio below 1 and median absolute deviation at most
0.05 in ratio units. The saving must clear four times the allowed typical
scatter and survive both orders. No eligible comparator or excessive
noise leaves cost benefit unproven.

Stop after two calendar days from D3 entry. Keep failures and blocked
requests. Apply the [D3 correction rule](../../../../../docs/plans/d3.md#7-technical-handoff-and-final-gate)
to mandatory failures without changing limits. Claim benefit only if
both placements satisfy every requirement and all controls discriminate.
Otherwise retain a negative or unresolved Q7 decision. Archive commands,
source and input digests, raw verdicts, series, ledgers or lossless
regeneration instructions and costs here before retiring trial builds
and fields. Obtain independent review of the decision.

## Review before implementation

An independent reviewer (GPT-6.2-Astra, fresh context, V4) withheld
approval at `814849d`. The two placements had different volume requests
from the uniform comparator. At `eecb8c0` the reviewer verified both
sections in every request, separate sides at the transfer and the
reflected front timing control. The predicted arrivals were 31.218 s
at 128 m and 18.731 s at 160 m. The reviewer approved the trial on D1
`e29862f` before implementation. This approval concerns the protocol only.
The approved file before this note has SHA-256
`f3b939d10d10226e2d67f022393236a3b7b47d53560ca9078bc7ccc2a8b29185`.

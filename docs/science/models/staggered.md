# Explicit staggered scheme

**Experimental. For [every new study](../../architecture/adr/0016-one-calculation.md).** A scheme for the
[2D model](shallow-water-2d.md), chosen with `"scheme": {"kind": "staggered"}` in a study.
Without it the first-order scheme runs, as in earlier studies.

## 1. Scope

| Supported | Refused at validation |
|---|---|
| Square cells, gravity 9.81 m/s², `cfl` up to 0.9 | Other cells, gravity or Courant numbers |
| Manning, uniform or by zone | Enrichment |
| `wall`, `outflow`, `level`, `discharge`, `river_inflow` and `normal_depth`, on a side or on [segments](../../contracts/resume.md#organize-the-input) of it | `river_level`, supercritical inflow, periodic sides, a nonzero `tangent_m_s` |
| Constant or sampled signals, output times, restart, hazard maps, worker count | CUDA |
| [Structures](#7-structures): steps, weirs, dykes, gates, bridges | Pumps, long culverts, breaches |

Rain, infiltration and a moving bed do not exist in a study.

## 2. Equations

Depth `h ≥ 0` and bed `b` in cells of width `Δ`, normal speeds `u`, `v` on faces.
`λ = δt/Δ`, and `θ` is the mean depth of the two cells of a face. One pass goes from
`(h, u, v)` to `(h*, u*, v*)`. Along `x`, and likewise along `y`:

```text
F  = ĥ_upwind u                                      0 where θ = 0
h* = h - λ (ΔFx + ΔFy)
R  = θ u - λ (change of the momentum carried by the mean discharges, with û taken upwind)
M  = θ* + δt g n² |V| θ*^(-1/3)
P  = λ g (difference of h + b across the face)
u* = (R - max(θ, h of the lower cell) P) / M         if it has the sign of P
   = (R - min(θ, h of the higher cell) P) / M        otherwise, if it has the opposite sign
   = 0                                               otherwise
```

`ĥ` and `û` are extended to the face or edge that the water crosses: the value plus or minus half
the smaller of the two differences with its neighbours, or the value itself where these differences
have opposite signs or a neighbour is missing (minmod). Neighbours of a depth are cells of the domain,
those of a speed are faces of the domain, sides included. Walls and imposed discharges count as zero speed
there, and have no slope of their own: a wall between two levels stays at zero.

Lower and higher refer to the water levels. Only `θ*` comes from the end
of the pass. A step makes three passes of the same `δt` (Shu and Osher). Depth and momentum are averaged
with the start, which weighs 3/4 after the second pass and 1/3 after the third. `δt` is `cfl` times the
largest step that keeps, at the start of each pass:

- the outflow of each cell within the water it holds, and 3/2 of that of each face volume;
- `λ (max|u| + max|v| + 2√(d/3) √(gh)) ≤ 1` in wet cells, `d` being the number of directions in which a pressure acts
  somewhere in the grid: between two cells, or between a cell and a `level` side. The weight of the water at a `normal_depth` side counts too, since
  it can start water at rest. So `d` is 2, except on a grid one cell wide without `level` or `normal_depth` along it. Until 2027-01-01 such a grid always counted one direction, and lost a lake at rest between two levels:
  0.14 m/s after 500 steps on a row of 16 cells.

If a later pass asks for less, the step starts again. There is no physical depth threshold. Once the
speeds are known, depths below 1e-100 m are written as zero: far below any rounding, they only slow the processor.

**Sides.** At a side, the bed brakes only over the real half cell. `discharge` gives `F`, the mean `q` of the signal over the step. Water enters at `min(q/h, (gq)^(1/3))`. `level` acts through
an outer cell with the bed of the inner one, and accepts dry cells. The water of that outer cell is calm and has a flat surface, so the friction term
of the face is `δt g n² |V| / (2 θ*^(1/3))`, whether water enters or leaves. Until 2027-01-01 it was twice that: the outer half was braked as a river bed. `outflow` lets water leave
at its own speed, without pressure, and lets none in. Its face moves half the water of the cell, `θ = h/2`, but that water is `h` deep,
so its friction term is `δt g n² |V| / (2 h*^(1/3))`. Until 2027-01-01 it used `h/2` as a depth, a brake `2^(4/3)` = 2.52 times too
strong. Figures marked "before correction" come from runs with friction beside a free side that were made with that brake.

`normal_depth` is the free side with the weight of its water on the slope `S` given, the one after the side: the face gains
`δt g S h / 2`. Water never enters by it. `river_inflow` gives each of its faces a discharge from the total `Q`, the beds and the friction, **never from the water
present**. All faces share one level `L`, the one that carries `Q`, and a face whose bed stands `d` below it carries per metre

```text
√S d^(5/3) / n      if the study gives S, the slope of the river before the side
√g d^(3/2)          otherwise: L is the critical level, and the run warns
```

Shares of `river_inflow` stay constant while `Q` does. `Q` is the mean of the signal over the step. A step that this mean makes too long starts again, shorter.

The condition belongs to each face of the side, so a side may hold several. Its kind is fixed for the whole run, its values for one
step. A `discharge` on a segment brings `q` times the length of the segment. It also enters over a dry bank, so limit the segment to
the bed of the river. A face that runs along a side exchanges with the outside the sum of what its two cells lose through that side,
each multiplied by the share of its water that the cell gives to the face: one half on a whole grid, `α` of [section 8](#8-grid-divided-in-places) on a divided one.
Segments do not matter: at the speed of the face if water leaves, at zero if it enters. Two different sides are never added together.

## 3. Exchange with a study

- The initial speed of a face is the mean discharge of its cells over their mean depth. It is
  zero on dry faces and walls, and where dry ground stands above the water beside it.
- The discharge of a cell is the mean of its two faces over the last step. It is zero at or
  below `dry_depth`, which has no other effect here.
- `discharge` and `river_inflow` take the mean of their signal over the step. A `level` keeps its value at the start: it imposes no volume, but lags by half a step on average. The largest value that a `level` or a
  `discharge` takes during the step counts in the limit above: a step that it makes too long starts again, shorter. Until 2027-01-01 a step over dry ground could pass a whole rise. Steps end at samples and output times.
- Boundary volumes add the face discharges, and agree with the change of water to rounding.
- A checkpoint also stores the face speeds. Resuming gives the same bits.
- A run that asks for a number of steps moves dry ground by at most one second at a time.

## 4. Proven

Depths stay nonnegative and mass is conserved. Each face has one speed. A lake at rest stays at
rest beside dry banks for any step. With the factor 3/2 above, transport gives weighted means of
neighbouring speeds: it creates no new extreme. Kinetic energy may still rise with extended values.
Averaging adds no energy. Mirrored and transposed problems have mirrored and transposed solutions.

**Volume of a `discharge`.** Steps end at samples, so the signal of a step is a line `q + r t`. Its three passes take the same
`q̄ = q + r δt/2`, and weigh 1/6, 1/6 and 2/3: `q̄ δt` enters per metre, the exact integral, wherever steps end. The other proofs hold:
`q̄` never passes the larger end of the line, which the limit on waves reads, and the limits on the water that leaves are checked with
the `q̄` of the step tried. A step that starts again takes the `q̄` of its new length, from the same water. An entry speed changes the
momentum brought, not the volume. Fine cells take the same `q̄` per metre, and a restart begins where a step ended.
Until 2027-01-02 a `discharge` kept its value at the start, and the volume was off by `-r δt²/2` per metre at each step: 200 m³ for 400 on a
cell of 100 m whose inflow rises from 1 to 3 m²/s in 2 s, or 300 with an output each second. A constant discharge gives the same bits as before.

## 5. Observed

A linear analysis on a flat bed, with extended values, found no growing mode up to 0.8 of the largest step,
for nine pairs of speeds and Froude numbers up to 10. **At 0.9, the usual share, one
choice of slopes (upstream for both depth and speed) grows by up to 18% per step at Froude 3**, with the flow
aligned or oblique to the grid. At 0.85 the largest growth found is 0.02%. These waves are two to three cells
long, where the limiter should remove most slopes: noise and smooth waves on such flows decayed in the trials.
That is an observation, not a proof.
**Energy may rise.** On 1,200 random closed grounds it rose on 2 single steps out of 360,000. **Both miss
the trial's limit of 1e-12**, and the trial passes only because it records them. One is 1.3e-6 of the initial
energy; at 0.6 of the largest step it remains, at 4.6e-7. The other is 0.32%, on the first step from random
speeds of up to 5 m/s, and is gone at 0.6.
Except where noted, the [acceptance trials](../../../crates/hydroflow-engine/tests/base.rs) hold these and the following.

| Trial | Result |
|---|---|
| Smooth bump 0.2 m high and 2 m long | Head upstream 3.3, 0.96, 0.23 and 0.05 mm low with 10, 20, 40 and 80 cells over the bump |
| Thick plate, 10 cells long with vertical faces | Level over the plate 111.8 mm for 105.0 mm in theory, 6.5% high. The Python prototype gives the same with 40 cells |
| Oblique crest of a ring, 20 cells wide | Axis and diagonal differ by 0.5%, each within 0.4% of a fine radial solution |
| Channel at normal depth | Depth 0.08% high after two hours, 0.15% before the correction of `level`, discharge even to 1e-12 |
| Circular dam break, 0.05 m cells | Mean depth error 2.3 mm on dry ground and 2.4 mm on wet ground |
| Mostly dry valley of 48,000 cells | 0.7 times the time of first order on one worker, 2.3 to 2.6 times on six |

### Laboratory flume

Córdoba flume (ROLLER v.2, doi 10.5281/zenodo.10581318, CC BY 4.0), without calibration, against first order on
equal cells. The criterion was fixed beforehand: no test worse by more than 10% and 2 mm. Dam breaks 1 to 3 end at a free side. Run again after the
correction of its friction, their errors change by about 0.001 mm at most.

- **Dam breaks: met** in all 8 tests at 5, 2.5 and 1.25 cm. Root mean square errors are 11 to 27 mm, as with first order.
- **Steady flows, at 5 and 2.5 cm only: not met.** Test 5, level upstream of the bump at 2.5 cm: 3.2 mm off against
  0.3 mm. Test 7, whole profile: 30.5 against 22.2 mm at 5 cm, and 32.3 against 28.2 mm at 2.5 cm.
- In test 8 at 2.5 cm first order stops with an error, so there is no comparison.

Second order gives 34.1 and 32.5 mm on the profile of test 7. A hypothesis, not checked: the hydrostatic model
misplaces the jump, and first order hides part of it by smearing.

### Registered cases

The cases ran with the first-order thresholds unchanged. Bold values miss them.
Staggered values of `a11` come from a run with a higher limit on the number of steps.

| Case, metric | First order | Second order | Staggered | Threshold |
|---|---:|---:|---:|---:|
| `a05` wet dam break, depth | 1.64e-4 | 3.16e-5 | 2.43e-5 | 2.5e-4 |
| `a06` dry dam break, depth | 1.86e-4 | 4.51e-5 | 5.05e-5 | 2.8e-4 |
| `a07` subcritical bump, depth | 0.0364 | 0.0019 | 0.0060 | 0.055 |
| `a07` bump with a jump, depth | 0.0341 | 0.0073 | 0.0050 | 0.052 |
| `a07` transcritical bump, depth | 0.0442 | 0.0061 | 0.0052 | 0.067 |
| `a07` transcritical bump, Froude number at the outlet | 0.0089 | 0.0002 | 0.0015 | 0.014 |
| `a07` transcritical bump, discharge | 0.0179 | 0.0028 | 1.3e-11 | 0.027 |
| `a08` channel with a jump, depth | 0.303 | 0.037 | 0.104 | 0.46 |
| `a09` uniform flow, speed | 6.7e-15 | 3.4e-15 | **2.5e-3**, 5.0e-3 before the correction of `level` | 1e-12 |
| `a10` decay between two free sides, discharge | 0.084 | 0.012 | **1.27**, 1.26 before correction | 0.13 |
| `a10` changes of sign | 0 | 0 | **40**, 48 before correction | 0 |
| `a11` planar basin, depth | 0.0179 | 0.0034 | 0.0071 | 0.027 |
| `a11` planar basin, steps at most | | | **611** | 450 |
| `a12` simple wave, order at least | 0.88 | 1.81 | 1.91 | 0.8 |
| `l01` wet and dry dam breaks, order at least | 0.74, 0.63 | **0.62, 0.24** | 0.73, 1.00 | 0.7, 0.6 |
| `l02` radial basin, amplitude after ten periods | 0.592 | 0.174 | 0.408 | 0.77 |
| `l10` vortex, order of depth at least | 0.99 | 2.34 | 1.96 | 0.8 |

`a01` to `a04`, `l02` in full and `l07` also pass, as do the invariants of the cases above except `a10` and,
for its number of steps, `a11`.

- `a11` stops on the registered limit of 450 steps. The thin shoreline sets the step, mostly
  through the factor 3/2 on face volumes: without it the same basin takes about 440 steps. With a higher limit every other check passes. `l08`
  replays the same run with the same limit, and then gives the same bits on 1, 2 and 8 workers.
- `a09` compares with a slope that goes on past the sides. The outer cell of a `level` is flat.
- `a10` needs water to enter through a free side. This scheme lets none in, so the strip drains.
- `l03` and `l04` need supercritical inflow and periodic sides, and are refused. In `l09` the
  building stays dry and the only miss is the comparison with a single Euler step, as at second order.
- `r01` and `r02` compare with archived first-order results, so they differ. `m01` was not run.

`scripts/check_scheme.py staggered` repeats the smoke cases in CI. It fails if any case changes side.
For another profile use `xtask run <profile> --cli <path> --scheme staggered`.

## 6. Limits

- Extended values reduce to first order at extremes, jumps and shores. Every wave and crest needs several cells.
- Levels are too high upstream of an abrupt step of the ground, whatever the cells. Declare it as a structure.
- **Maximum levels can be too high where a steep front reflects or meets slow water**, and finer cells do not help: S-24 in the [limits](../limits.md).
- At 0.9 of the largest step the linear analysis finds growing short waves above Froude 1, and energy can rise for
  a step in violent flow. A `cfl` of 0.8 or less removes the first and reduces the second.
- A free side imposes a horizontal water surface on subcritical outflow: no pressure acts on it. That is a condition, which the study did not choose. Use it where the outflow is supercritical, and
  `level` elsewhere. The run reports the first step that starts with subcritical use. The depth and the speed are those of that instant. The thin front that first
  reaches a dry free side is often that slow, so a dry start can raise it too, even if the flow leaves faster later. In such flow one wave comes back from
  downstream, and nothing says what it brings. Several steady states are then possible and **the initial water can decide which one the run keeps.**
  Before correction, a steep bed that leaves at Froude 1.7 and 0.55 m, if started dry or moving, kept a standing jump at the exit when its
  water started at rest, 2.8 m deep in its last cell. One row of this bed, from 0.5 m at rest, ends with 2.588 m there before correction and
  0.532 m after, with no cell above the critical depth. The jump came from the brake. Try two initial states where the run gives this warning.
- **An inflow beside an outflow on one side.** The face between them sees their net discharge only. A brake is missing there, of half the smaller
  discharge times the speed along the side, per metre: all of it where the inflow is at least as large. How far this reaches has no bound.
  In a trial with equal discharges, the speed along the side was off by at most 14%, 13% and 6.8% of the mean speed on cells of 1, 0.5 and
  0.25 m, for 5% allowed. That is at one place, against the side 10 m downstream. The mean gap beyond 10 m is 1.5%, 1.2% and 1.1%.
  Closer than 10 m, the worst gap grows with finer cells: 62%, 84%, 100%. The trial mixes two causes: the missing brake, and an inflow given as
  0.50 m²/s everywhere where the longer channel brings 0.08 to 1.19. The water of the cut grid is even the slower one, the opposite of a missing brake.
  The run warns from the first step where water enters through a face and leaves through the next one on the same side, whatever their
  conditions, one `level` in a single piece included. It reads the discharges that the boundary volumes add up: the mean of each face over
  the three passes. A face whose water turns within a step counts once, by its mean. Only the first place on each side is named. No amount is too small to
  count, so rounding can raise the warning on a lake at rest over uneven ground beside a `level`.
  The warning gives the volumes that entered and left by those two faces in that step: a reader sees there whether it is rounding. Nothing is said before the run.
- **The level of an entering river is not computed from the water.** Without a slope the critical level stands too low for a slow river: too much water
  enters by the bed, too little over flooded banks. In a valley with sloping banks the axis then gets 54% of the discharge instead of 36%. A river held
  back from downstream has the same fault, slope or not. The run warns when no slope is given. It never takes the slope of an outlet instead.
- **A steep river does not enter as a torrent by `river_inflow`**, since this condition does not give a depth. Its speed is the discharge per metre over the depth
  inside, capped at the critical speed: it is lower where the water inside is deeper than the critical depth. The estimate and the run say so beforehand when the slope given makes a torrent.
  The summary gives the first and last steps that start with a cell below the critical depth of what enters it, as `torrential_inflow_s`.
- **The estimate of the number of steps starts from the water initially inside.** It knows neither what enters later nor the faster flow that follows.
- **`normal_depth` is exact in uniform flow only.** Too gentle a slope can keep a standing jump on a steep bed.
- **`river_level` and supercritical inflow with a given depth are refused.** Both were programmed and tried on 2027-01-01. In a dry steep channel with a `river_level` 2 m above the bed
  at the low end, the water rose up to 2.9 m above that level and drowned the torrent at its inlet after 23.9 s. Use `level` for a known downstream level, `river_inflow` for a known
  discharge, `normal_depth` for a river that leaves.
- **A `level` is meant at the side itself.** Until 2027-01-01 it acted half a cell outside: on a slope `S` the water before it stood too high by about `SΔ/2`, 4.1 cm for 1%, 1 m of water and cells of 10 m.
  It is now 1.4 mm, and 0.1 mm on cells of 2.5 m. Give the true level, and restore one that was lowered to make up for this. What remains:
  - in uniform flow that leaves, the last cell is too high by about `S²Δ²/(6h)`. This balance exists only while `SΔ ≤ 0.81 h`: use smaller cells on a steeper bed;
  - in flow that is not uniform, an error of first order in the cell can remain at the exit. In a slow backwater the worst error is 0.42, 0.20 and 0.10 mm on cells of 10, 5 and 2.5 m, for 1.43, 0.71 and 0.36 mm before;
  - **a river that enters through a `level` starts too low in a study**, where the water outside always stands still. In uniform flow at a Froude number of 0.64, on cells of 10 m, the first cell is 158 mm low (170 before)
    and the discharge is 1.35 m²/s instead of 2. Finer cells do not help: 173 mm on cells of 2.5 m. Use `river_inflow` for a river that enters.
    With the exact speed outside, which a study cannot give, the first cell would be 20, 10 and 5 mm too high on cells of 10, 5 and 2.5 m, about `Fr² SΔ/2`. It was about 1 mm too low before: two errors hid each other;
  - **one trial failed**: in a channel 60 m long between two levels, beside a drowned structure, the discharge on cells of 10 m is 2.82% above that on 2.5 m, for 1.5% allowed (3.13% before).
    The error at the entry may explain it: the gap moved from the outlet end of the structure to the inlet end. This is a hypothesis, not checked;
  - the water outside still has inertia. While the flow changes, the level at the side is held to about `(Δ/2g) du/dt`.
- **A river that enters through a `level` loses about `u²/g` of level**, 10 cm at 1 m/s and 40 cm at 2 m/s: the water outside stands still. **A `level` is not validated for water that leaves as a torrent.**
- **Trials of `river_inflow` and `normal_depth`**, run once on 2027-01-01 with limits fixed beforehand. On a steep bed they forget the initial water within 1.2e-10 m.
  A gentle channel cut by `normal_depth` has the depths of one five times longer within 3e-13 m, and within 1.1 cm of it during a flood for 3 cm allowed. In a valley the uniform flow is kept within 2.2e-11 m,
  with or without fine cells; without a slope for the inlet, the discharge of the axis is within 5% again after 150 m.
- Friction is implicit but weighs only the end of each pass.

**Trials of sides with several conditions** (2027-01-01), limits fixed beforehand. Where two figures are given, the first was measured
before correction of the free side and the second after:

| Trial | Measured | Limit |
|---|---|---|
| A side against the same side cut in equal segments, and whole sides against the engine before segments, 200 steps, divided or not | Same bits in 2,096 comparisons. After correction the free sides no longer match the older engine where there is friction: there the cut side is compared with the whole one only, and the engines are compared directly without friction. Same bits in 2,096 | Same bits |
| 270 lakes with islands, four kinds of faces mixed, 500 steps | 9.97e-13 m/s, 3.3e-14 m, then the same: the worst face is an inner one, and friction vanishes with the speed. **No margin**: outside the trial, before correction, rounding reaches 2.5e-12 m/s and 1.26e-12 m after 20,000 steps | 1e-12 |
| 400 random grounds, segments and values, 100 steps: water; eight images; divided program against the other | 9e-15; 1.3e-12; 2.7e-15, then 8e-15; 6.8e-13; 2.7e-15 | 1e-12; 1e-10; 1e-12 |
| Two valleys apart, one emptied, 240 pairs of 200 steps | The other keeps its bits | Same bits |
| A steep bed beside a reservoir behind a wall, against a grid 40 cells longer: depth beyond 5 cells of the exit; discharge of each face, whole then divided | Before correction 0.003%; 0.02%, divided 1.0%. After 0.002%; 0.006%, divided 0.28% | 1%; 2% |
| The same, depth in the last 5 cells | 5.8%, then 2.3% | Published |
| A current along a side with an inlet and an outlet next to each other, against channels 40 m longer: largest gap in the speed along the side beyond 10 m, cells of 1, 0.5 and 0.25 m. Equal discharges | **Missed**: 14.1%, 12.9%, 6.8% | 5%, smaller each time |
| The same, outflow twice the inflow | 5.0%, 3.7%, 4.1%. **Missed**: it grows at the last refinement | 5%, smaller each time |

Verification: Claude Opus wrote the engine, its connection to the product and this sheet. A different model
(Claude Sonnet, fresh context, 2026-12-31) compared the code with the specification, repeated the stability
analysis and asked for the corrections made here. It did not rerun the registered cases.
No hydraulic engineer has reviewed the scheme.

## 7. Structures

An ordinary face conserves momentum. An opening conserves energy, in steady flow, from the upstream cell to
its narrowest section. Behind it the jet enters the next cell as an ordinary current, and the loss comes from the
balance of that cell. A step, a dyke, a weir, a gate and a bridge differ only by their data. The engine detects
none of them: a study [declares](../../contracts/hydraulic-study.md#structures) each one.

**Data.** An opening has a bottom `z`, not below the higher bed of its two cells, a useful height `D`, a coefficient
`c` and the direction `n` of its jet. Without a top `D` is infinite. With one, the useful ceiling `z + D` is the given bottom plus the
contraction times the height from there to the top. It is fixed before the ground counts: ground above the given bottom raises `z`, never
the ceiling, and closes the opening where it reaches it. Without a given bottom, the ground is the bottom.
A face of a structure without opening is a wall. In a study every opening starts at `U = 0`, even inside a moving initial flow,
so it passes almost nothing at first and holds that flow back until the speed has grown. The trial of a uniform flow through oblique lines,
below, starts its openings at the speed of the current instead.

**Law.** The unknown is the speed `U` in the upstream cell, of depth `h`. The unit discharge is `q = c h U`. A face across axis `a`
passes `|n_a| q`, so an oblique line passes `q` times its true length. With `H` the height of the upstream level above `z`,
`A` that of the downstream level, `K` half the difference of the squared approach speeds and `H_t = H + K/g`:

```text
y = max(A, min(2/3 H_t, D))        level at the section
t = min(y, D)                      thickness of the jet
a = g (H - y) + K                  what drives the jet
dU/dt = (a - (h/t)² U²/2) / Δ      taken implicitly in U
```

| Steady regime | Discharge per unit width |
|---|---|
| Free, without top | `c (2/3)^(3/2) √g H_t^(3/2)` |
| Free, under a gate | `c D √(2g (H_t - D))` |
| Drowned, without top | `c A √(2g (H_t - A))` |
| Drowned, under a gate | `c D √(2g (H_t - A))` |

Supercritical flow that the opening can pass goes through with the discharge that arrives. A cell wave speed
grows where the coefficients of a face add up to more than one, and the step shortens accordingly.

**Proven.** A lake at rest stays at rest. Water below the bottom does not pass. Mass is conserved and depths stay
nonnegative. At fixed levels the speed tends to its steady value without passing it, for any step.
The jet never carries more than the available head.

**From the line to the grid.** A link joins the centres of two neighbouring cells. Their common face belongs to the structure if the line
crosses the link an odd number of times. So no water can go round a line that is closed or ends on the sides of the domain, and a line
walked backwards gives the same faces with opposite signs. Coordinates are rounded once to 2^-40 cell, finer than any survey, then the comparisons are exact.
A point within 1e-6 m of a side of the domain lies on it.
A centre that lies on the line counts as an infinitesimal step nearer to the middle of the grid. Mirrored lines therefore have mirrored faces,
unless a coordinate falls on the edge of that rounding, and except on an odd grid if the line passes through a centre of its middle row or column, or has a point on that row or column.

A link crossed twice has no face: the line goes round no centre there. That is accepted only where the line goes forward, that is where no two of its
segments in between turn by more than a right angle from each other, a ring along either of its two parts, and where nothing comes within 1 mm of it
in between: no side of the domain, no other part of the line, no other structure. Such a contact could close a compartment that the grid would lose,
and a thinner gap is not surveyed. The line itself goes on from the link, which is no contact until it has first gone 2 mm away from there.
Otherwise, and for three crossings or more, the line is finer than the grid or overlaps itself, and is refused. A survey with a point every half cell is
refused in 1 to 2% of cases for a noise of 0.05 cell and about 65% for 0.2: simplify it to the scale of the grid.

The level of a face is that of the line at its point nearest to the centre of the face, which lies within half a cell.
A point added on a sloping line can move that place along it, within the same half cell.
An opening less than 1e-4 m high is closed: no survey is that fine. The jet is perpendicular to the segment that crosses, or follows `direction`.
The width of an opening is the sum actually used, `Σ |n_a| Δ` over its faces above the ground. The run publishes it as
[`width_m`](../../contracts/diagnostics.md#water-through-structures). It may differ from the surveyed length: a straight line gains or loses up to one cell
in each direction, and its part within half a cell of a side of the domain, where there is no link, has no face. With `direction`, it is the
width seen along that direction. Compare it with the survey.

**Limits**

- The coefficient and the contraction are data, never guessed. One is the ideal structure. A sharp gate edge contracts the jet to about 0.61.
  The contraction acts once the water reaches the useful height, slightly before it touches the edge.
- Only the speed along the jet passes an oblique line. A current at 30° from `n` shows a local speed error of 30%. Give the direction of the piers.
- Between two structures a single cell apart, the widening loss counts in full. Both coefficients cannot exceed one there.
- A detail narrower than the distance between two centres is lost or refused.
- Jets above and below a deck mix in the next cell: only their mean is carried.
- The energy of a fall is lost in the cell below. Transient energy has no proven bound. The first step from rest on thin films may
  raise it by up to about 1%, with or without structures: a known defect of the scheme.
- No long culvert, pump or growing breach. Friction inside the opening belongs to its coefficient.

**Observed.** The [trials of the openings](../../../crates/hydroflow-engine/tests/openings.rs) hold these. Limits were fixed
before the engine was written, by an author who did not see it. Except for the basins and grounds, theory is the law above, not a measurement.

| Trial | Result |
|---|---|
| Plate declared as a structure, crest of 1 to 40 cells | Upstream head 104.991 to 104.992 mm for 104.991. As bare ground: 111.8 mm |
| Drowned step of 0.5 m, up then down | Loses 0.0003 mm up for 0, and 6.35 mm down for 6.55 (Borda) |
| Gate, free and drowned | Upstream head within 0.001% |
| Supercritical flow, Froude 3, over a step of 0.1 m | 1.01277 m, as in theory |
| Uniform flow through oblique lines at 20° and 45°, along the jet, openings started at the speed of the current | Unchanged within 1e-6 |
| Dyke at 0°, 27° and 45° | 0.8 to 2.1% above the law, read in the upstream cell |
| 400 random closed grounds | Mass exact to rounding. Energy never above the larger of the first two states. The first step may raise it by up to about 1%, a later one by up to 6e-4 |
| Two basins levelling for 5,000 s | **Misses its limit:** levels still differ by 6.4 mm for 5. Without any opening they differ by 7.2 mm |
| Cost of openings on six threads of a shared machine, 27 runs in three series | **Not conclusive:** 1.008 to 1.241 times the time without them, for a limit of 1.1. Four runs exceed it. Medians 1.084, 1.083 and 1.054 |

**Measured weirs.** Nine laboratory weirs 0.2 m high in a flume 0.5 m wide, straight, oblique and V-shaped, each free and drowned
([VAMONOS](https://doi.org/10.5281/zenodo.5062775), CC BY 4.0), on cells of 2 cm. The coefficient comes from the formula of Rehbock for a thin plate,
without calibration. Limits were fixed before any run. The error is that of the upstream level, as a share of the measured head over the crest.

| Case | Median | Worst | Limit |
|---|---|---|---|
| Free | 3.9% | 13.5% | Median 5%, held. Worst 10%, **missed** by the three weirs with a ramp downstream: 13.5, 11.8 and 10.7% |
| Drowned | 4.4% | 11.4% | Median 10%, held |
| Same weirs as bare ground, free and drowned | 21.2% and 17.8% | 52.9% and 39.0% | None |

On cells of 1 cm the free median is 5.04%, just **over** its 5% limit, with the same worst case. The drowned median is 5.6% and its worst 12.8%.
Each weir moves by 2 points at most, so what remains comes mostly from the law, the coefficient or the measurements.

The formula does not cover a ramp, which may explain the miss; this is not proven. It also takes the head without the approach speed, which the law adds:
the computed level is lower by an estimated 1 to 2% for it. Discharge and downstream level are given. Speeds were not compared, nor anything at field scale.

Checked by the tests of the study connection: a dyke along an axis and another at 27°, above a deep reservoir, each pass the free weir
discharge within 3%. Volumes through structures match the change of the pools. A reversed line gives the opposite discharge. Restarts and worker counts do not change a bit.

## 8. Grid divided in places

A study reaches it with [fine zones](../../contracts/fine-zones.md). Nothing chooses where to divide for the user, and no screen draws zones yet.
`hydroflow_engine::divided` runs the same scheme on a grid whose starting cells may be divided in four, several times.
Two neighbours differ by one level at most, otherwise the grid is refused. A large cell beside two small ones has two
faces there, each with its speed. All cells take the same step, the shortest that any of them asks for. That is often one of the smallest, but
not if they are dry or shallow.

**What changes.** The discharge of a face counts for its length. A cell shares its water between its faces of one direction,
in proportion to their lengths: `α = length / (2 × side)`. `θ` is the mean weighed by these shares. With `B` the discharge that leaves the cell
through a face, the water exchanged between two faces `i` and `j` of the same cell and direction is

```text
G_ij = α_i B_j - α_j B_i                             from i to j
```

A discharge between two cells is split where their shares, laid end to end, overlap. Terms are added for each pair before
taking the upwind value. The pressure weights use the plain mean of the two depths instead of `θ`. Values are extended only where three
points are aligned, equally spaced and of equal size. On an undivided grid this is the scheme above, to rounding.
An imposed `discharge` gives each face opposite to it a part in proportion to its length, and each part enters as above. In the friction, each
face across counts for its length times its depth. The outsides beyond two different sides are never added together.
Segments of a side are given on the starting cells, and small faces take the condition of theirs.

**Kept.** Mass, nonnegative depths, lakes at rest and uniform currents. **Lost.** At a change of size the centres of the cells do not face
each other, so each of the two faces has a local error that does not shrink with the cells. Only their mean is first order.

Limits were fixed before this code. A [Python prototype](../../../crates/hydroflow-engine/tests/divided/fixture.py) had already run the same trials.

| [Trial](../../../crates/hydroflow-engine/tests/divided.rs) | Result | Limit |
|---|---|---|
| G1, 60 lakes on random divisions, 100 steps | 4e-14 m/s, 8e-15 m | 1e-12 |
| G2, 200 random closed grounds, 100 steps | Mass 8e-15. No negative depth, read before any is written as zero | 1e-12, none |
| G3, no division, against the scheme above, every kind of side, 60 steps in a row | 6e-13 on wider grids. **Missed on rows and columns: 6e-12** | 1e-12 |
| G3 on rows and columns, each step restarted from the scheme above | 3e-15 | 1e-12 |
| G4, uniform current at 0°, 30° and 45°, Froude 0.5 and 2 | 9e-16 | 1e-12 |
| Lake on a row of 16 cells between two levels, its first cell whole or divided, 500 steps | 5e-15 m/s. Before the [change of step](#2-equations): 0.14 and 0.13 m/s | 1e-12 |
| G12, perturbations of 1e-6 on a current across a change of size, 45 cases, Froude 0.3, 1 and 3, at every step | Energy never above its start. At the end 0.4% to 6% of it for noise, 37% to 82% for a smooth wave | 20 times at any step, its start at the end |
| G10b, energy of a small noise on a current, 12 cases, 2 draws | Falls at each of five readings | Same |
| Two cases of the prototype, 40 steps | 4e-15 | 1e-11 |
| G11, flood past an oblique dyke, the dyke alone divided, against fine cells everywhere | Mean gap of the highest depth outside the divided zone 15.6 mm for 154 mm undivided, of the arrival 0.96 s for 4.15 s | Divided by 1.5, and no later |
| [G9](../../../crates/hydroflow-engine/examples/divided_cost.rs), time against steps times cells, one thread kept on one core, five series | 1% below to 6% above | 30% |

G9 compares the divided grid with itself undivided, which takes about 1.15 times as long as the code of the regular grid, per cell and step. With its zone
it takes 1.23 times as long. Against that code the whole case takes 5.7 times as long, for 4.66 predicted from its cells and steps. Until 2027-01-01 these were 1.5, 1.5 and 7. On a shared machine with unlike cores, runs free to move between them
ranged from 15% below to 58% above in an earlier version: two of seven were over the limit.

In G11 the reference is the same scheme on an invented ground: it shows the use of dividing, not agreement with a real flood.
The worst cell outside the zone is 280 mm off.

**Trials that failed first**

- **G10 failed, and was to stop the work.** It asked the largest gap in depth, for a noise on a current, to be lower at the end than halfway. The prototype missed
  1 case of 12 (Froude 3 at 30°: 3.5e-8 m halfway, 5.7e-8 m at the end, from 3.4e-6 m). The rule was lifted afterwards, and the measure
  changed to the energy (G10b) once a diagnosis had shown that it fell. So G10b confirms, but is no blind trial. G12 was fixed before any run of it, with the criteria of the
  base scheme, and judged on one run.
- **G4 with a noise is not held.** At equal time the prototype leaves 2.0025 times the largest gap of the undivided grid, for 2 allowed.
- **G5 is missed for an oblique wave.** At 60° and 40 cells a wave, a change of size reflects 0.92% of it, for 2.09% predicted within a quarter.
  A direct calculation made afterwards gives 0.87%: the prediction was wrong. At normal incidence it holds, 0.13% for 0.12%.
- **G6 and G7 are missed.** A front on wet ground that crosses the divided zone leaves a ripple, with 1.25 times the error of the undivided grid for 1.1 allowed.
  A uniform flow on an oblique slope is 1.13% off in speed for 1% allowed.
- The first engine version lost the lake between two levels, added two outsides of a row together, and stopped on absurd sizes. An independent review found these.
- **G3 is missed over 60 steps** on a column one cell wide, open to the west and to the east with walls at its two ends: 5.7e-12 m/s in a film of 4e-16 m.
  It is rounding that grows: the base scheme alone, continued from both states at step 10, ends with the same gap. Rows and columns are therefore also
  compared one step at a time. That finds a local difference, not every slow drift.

G4 with a noise, G5, G6 and G7 were run in the prototype only.

**Limits**

- **Stability is observed, not proven.** G12 covers flat ground without friction, one division in two, a square zone, periodic sides, small perturbations and 200 steps of the large cells. Nothing was tried on
  several levels, longer times, or a change of size beside an open side, beyond counting water and comparing mirrored runs.
- Beside an imposed `discharge`, a fast uniform current enters two small faces unchanged (9e-16 for 1e-12). A bed leaving at Froude 1.7
  through a divided zone was also compared with a longer grid, in the [trials of sides](#6-limits).
- No structures, one thread, one step for all sizes.

# Second order and local enrichment

Optional schemes of the [2D model](shallow-water-2d.md), chosen by `scheme` in a
study. Without it the first-order scheme runs and nothing changes. Both are
experimental and run on the CPU only. Results are in the
[enrichment note](../local-enrichment.md).

| Study value | What runs |
|---|---|
| omitted, or `{"kind": "first_order"}` | [Reference scheme](shallow-water-2d.md#5-numerical-scheme) |
| `{"kind": "second_order"}` | Section 1 |
| `{"kind": "second_order", "enrichment": {"threshold": 0.002}}` | Sections 1 to 3 |

## 1. Shallow water at second order

**Space.** Each cell carries linear profiles of level, bed and velocity, limited by the
monotonised central rule. The depth is the level minus the bed. The profile becomes flat
where a face depth would leave the range set by a neighbour. The range is widened to 5% of
the depth, and the profile is flat once the change reaches 7/6 of it. The bed of a face
therefore stays close to the beds of the two cells. Without this rule a vertical step
raises a sill that the terrain does not have. At a face, the higher of the two beds cuts
the water below it, as in hydrostatic reconstruction. The bed inside the cell adds
`g h (change of level - change of depth)`. The profile is also flat on a crest that rises
over both neighbours by its own depth, and fades from half of that. A slope there let the
flow over a levee settle at two different heads, depending on the initial water.

**Thin water.** The profile fades between twice `0.01 min(cell, 1)` m and once that depth,
in a cell or beside it. Where it is flat the water follows the bed towards the face, as in
the reference scheme. A partly flat profile does so for the part it leaves out. The two
sides of a face share the level difference in proportion to these parts. An open side adds
only what the face behind the cell has not applied. A film on ground above its neighbour
pushes on it less than a full depth would, and by no more than about its own depth. A
film on a bank therefore barely moves the water below. The reduction starts at half the depth
of the neighbour. All these rules are continuous in depth and bed. Momentum is still dropped
at once below the dry threshold.

**Uniform flow.** A uniform sheet on a plane slope keeps the Manning velocity to rounding,
and returns to it after a disturbance of 10%. Tests cover depths of 5 mm to 3 m and Froude
numbers up to 0.74.

**Sides.** The bed is mirrored at a wall. Past an open side it goes on with the smaller of
the last two slopes inside, or level if they disagree: a step there is not a slope. Water on
ground that falls towards a free side therefore runs out, even from a lake. On ground that
rises towards a free side, water can come back in and run down as from an endless slope.
The run reports this backflow. It can bring in much more water than the domain held, at the
speed of an endless slope: do not use such a run.

**Fluxes.** HLLC, with the speed `u + 2c` for a front on dry ground. The speed changes
gradually between ten times the dry threshold and once that depth. Mirror walls and
open sides use the same conditions as the reference scheme.

**Time.** Heun's method with the full Courant number of the study. Friction is implicit in
the first stage. In the second it weighs both ends of the step, which gives order two. The
weight of the start is at most one half and fades when friction acts faster than the step.
It takes at most half of the discharge that the step leaves before friction. Signals that jump at the end of a step keep their earlier
value for that step. [River levels](shallow-water-2d.md#63-rivers) count with their mean over it. No theorem guarantees positive depths at this step size. A step
starts again from the same state with half the duration, up to 40 times, then the run fails,
in three cases: one of the two stages would leave a cell below zero, even if their mean would
not; the water of the first stage is too fast for the step; or water ends the step fast
enough to cross more than a cell in that time. The last one limits the push of gravity on
water that has just arrived on a slope. Negative depths are not clipped, except rounding below
`8 eps` of the depth before the step.

**Balances.** The two ends of a periodic side use the same flux to the last bit. Boundary
volumes count each stage by itself, so water that enters in one stage and leaves in the
other appears as both. So does water that a changing river level lets in and out within a step.

## 2. Bed pressure

Enriched cells also carry vertical momentum `h w`. A pressure `q` at the bed, zero at
the surface and linear between, enforces `h div(u)/2 - u.grad(b) + w = 0`. The force
on the water is the transpose of this constraint. Pressures sit on cell corners. Vertical inertia is multiplied by 1.127,
which keeps the frequency within 1.3% of Airy waves up to `kh = 2`.

A step shares the pressure between its start and end, with weight 0.55 on the end. A
corner that has just become active, or that fades in thin water, puts it all on the end. One
half would be second order but rings when the region moves. With 0.55 the pressure is
strictly first order in time. The linear system is symmetric and has no negative
eigenvalue. On a grid one cell wide it is singular: the forces are unique, the corner
pressures are not. A conjugate gradient stops at a relative residual of 1e-6, or at an
absolute one worth about 1e-9 m²/s² of pressure. A pressure step can raise the kinetic
energy slightly, by 1.6% in the worst case found by a review.
Sums use fixed blocks, so the result does not depend on the number of workers.

Without enrichment around it, a cell is plain shallow water in the same balances. No
state is transferred between two models.

## 3. Where to enrich

Every five steps the solver estimates the vertical acceleration that shallow water
neglects, from the change of `w` along the flow. The bed slope in `w`
is limited like the profiles of section 1, so a cliff beside a flat bed is not a slope, and
counts as 45 degrees at most along each axis. A cell turns on above
`threshold * g` and turns off below half of it. A margin of three depths, and at least
three cells, surrounds it. Zero enriches all water that is deep enough. A run starts
enriched everywhere until the first estimate. A cell that joins the region takes the vertical
velocity of the flow, at most `0.3 sqrt(g h)`, the value at which waves start to break. Neighbours less than half
as deep count less and less in it, so a fast film does not lift the deep water beside it.

Pressure fades out between the thin depth of section 1 and ten times that depth.
The thin depth is never below the dry threshold. Corners on open sides carry none, nor do those
of a cell beside a free side, where returning water would feed on the pressure. Also,
vertical momentum crosses these sides with the velocity of the cell. At a breaking front, pressure is cut by the rule of
Smit, Zijlema and Stelling (2013) with their constants, 0.6 to start and 0.3 beside a
breaking cell.

A checkpoint also stores vertical momentum, pressure, the region and its clock.
Resuming gives the same bits as an uninterrupted run.

## 4. Evidence

The registered cases ran with second order and the first-order thresholds unchanged.
They are not requalified for this scheme.

| Cases | Result |
|---|---|
| Rest, conservation, symmetry, dam breaks, bumps, jump, basins, uniform slope, thin sheet, vortex, random beds, workers | 24 pass, most with errors several times under the threshold |
| `l01`, order of dam breaks | Fails. Errors are smaller on every grid, but fall more slowly on the finest. On a dry bed the order drops to 0.24 at 3200 cells. The dry threshold of 1e-6 m is then 1/5000 of the depth, and at 1e-9 m the error keeps falling. On a wet bed it drops to 0.62, under the minimum of 0.7, and the cause is not established |
| `l04`, uniform slope at eight ratios | The final velocity passes, with an error of 3e-13. The second metric replays the implicit friction of the first-order scheme step by step, which does not apply |
| `l09`, isolated building | Invariants pass. The first step is compared with a single Euler update, which does not apply to two stages |
| `r01`, `r02` | Archived first-order results, so a difference is expected |

Critical flow over a weir 1 m high and 10 m long needs a known head without friction.
The excess below is computed with cells of 0.5 m. The levee is 2 m high, on cells of 5 m.

| Head above the ideal value | First order | Second order |
|---|---:|---:|
| Vertical faces, 0.3, 1 and 3 m²/s | 28, 16, 9% | 10, 7, 4% |
| Faces sloping 1 in 10, 1 m²/s | 2% | 0% |
| Levee one cell wide, 0.3 m²/s | 24% | 4% |
| 24 levees 5 to 20 m wide, 0.1 to 2 m²/s, cells of 2.5 and 5 m: mean, worst | 29, 45% | 10, 16% |

The [solver tests](../../../crates/hydroflow-engine/src/solver2d/second/tests.rs) cover
an island at rest, retried steps, conservation, order, dispersion on both axes, the
region, worker counts and restarts.

## 5. Limits

- Enrichment refuses periodic sides, and both schemes refuse the CUDA target.
- One pressure per column. Accuracy falls beyond `kh = 2`. Overturning water, jets and
  falling sheets stay outside this family.
- A grid of two cells between two prescribed levels can be unstable over a steep bed drop,
  at first order too. Keep several cells between open sides. On 699 random lakes of 4 to 11
  cells beside prescribed levels, started with a ripple of 1e-9 m, second order stayed at
  rest in all and first order in 661.
- Enrichment turns on and off by cell, so a tiny change of depth at the thin depth can
  change the discharge of a nearby cell. A review measured 20% after one step in water
  5 mm deep.
- Energy is not proven to decrease. In 30,000 random closed domains with films, cliffs and
  water up to 20 m/s, six gained more than 1% of the free energy: 9 and 10% without
  enrichment, up to 29% with it. In 36,000 others drawn by a review, 13 gained more than 5%,
  up to 138%. These are observations, not bounds. They hold a shock in one or two cells, which the slopes
  inside the cells sharpen too much, or deep water between cliffs that joins the enriched
  region again and again. All these gains are zero once the cells are halved.
  Give every wave and channel several cells.
- A strong hydraulic jump that moves slowly can stand too high in enriched water. For 0.3 m at
  1.5 m²/s against a level of 1.12 m, a review measured a peak of 2.18 m where the conjugate
  depth is 1.10 m, with or without a river side.
- Results are reproducible to the bit, but near the dry threshold a change of the step by one
  rounding can move a field by 1e-6. A review measured 7e-7.
- Thresholds are not calibrated for engineering use. Repeat a run with half the
  threshold before relying on it.
- Cost depends on the share of enriched water. In a mostly dry valley of 99,360 cells, over
  800 s of a dam break, first order took 0.4 s on four workers, second order 1.2 s, 27%
  enriched water 3.4 s and full enrichment 7.7 s. On one worker they took 5.5, 2.3, 4.3 and
  10.2 s. Enriched runs gain little from more workers. See the
  [estimate](../../contracts/study-estimate.md).

Verification: Claude Opus wrote the engine scheme and this sheet. Claude Sonnet reviewed
the code against it in a fresh context on 31 December 2026 and found six defects, among
them still water pushed beside a dry bank and enriched flow disturbed at open sides. They
were fixed and tested. A simulated engineering critique, also by a model, then found the
false sill at vertical steps. The profile rule of section 1 removes it. A second review
found a lake disturbed by a film on its bank and still water unstable beside an open side
with a falling bed. Both were fixed. GPT-6.3 Astra then reviewed the scheme through
Codex. It found water created at periodic sides, unstable thin sheets, a dependence
on the vertical datum and five smaller defects. After a rewrite of the profile rules it
found two steady states over crests, friction that could reverse a stopping flow, and
three smaller defects. A second review by Claude Sonnet found that subcritical uniform flow
drifted by 4% beside a free side. A third review by Astra found that some of these fixes let
films run away beside walls, steps and free sides. A fourth found water accelerated by a
step whose second stage emptied a cell, by gravity on newly wetted slopes and by the vertical
velocity given beside cliffs. A fifth found two thin films that sped each other up in a
closed domain, and pressure that grew without bound beside a free side. A sixth found that a refused step left its
pressure to the next try. All are fixed, and its cases are now
[tests](../../../crates/hydroflow-engine/src/solver2d/second/balance_tests.rs). A last review by
Astra found nothing that blocks an experimental option, and does not qualify it for engineering.
No hydraulic engineer has reviewed the scheme.

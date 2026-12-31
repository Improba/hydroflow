# Explicit staggered scheme

**Experimental and off by default.** An alternative scheme for the
[2D model](shallow-water-2d.md), chosen with `"scheme": {"kind": "staggered"}` in a study.
Without it the first-order scheme runs and nothing changes.

## 1. Scope

| Supported | Refused at validation |
|---|---|
| Square cells, gravity 9.81 m/s², `cfl` up to 0.9 | Other cells, gravity or Courant numbers |
| Manning, uniform or by zone | Enrichment |
| `wall`, `outflow`, `level` and `discharge` on whole sides | Several conditions on one side, rivers, normal depth, supercritical inflow, periodic sides, a nonzero `tangent_m_s` |
| Constant or sampled signals, output times, restart, hazard maps, worker count | CUDA |

Rain, infiltration, structures and a moving bed do not exist in a study.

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
those of a speed are faces of the domain, sides included. Walls and imposed discharges count as zero speed.

Lower and higher refer to the water levels. Only `θ*` comes from the end
of the pass. A step makes three passes of the same `δt` (Shu and Osher). Depth and momentum are averaged
with the start, which weighs 3/4 after the second pass and 1/3 after the third. `δt` is `cfl` times the
largest step that keeps, at the start of each pass:

- the outflow of each cell within the water it holds, and 3/2 of that of each face volume;
- `λ (max|u| + max|v| + 2√(2/3) √(gh)) ≤ 1` in wet cells, with `2/√3` for `2√(2/3)` on a grid one cell wide.

If a later pass asks for less, the step starts again. There is no physical depth threshold. Once the
speeds are known, depths below 1e-100 m are written as zero: far below any rounding, they only slow the processor.

**Sides.** `discharge` gives `F`. Water enters at `min(q/h, (gq)^(1/3))`. `level` acts through
an outer cell with the bed of the inner one, and accepts dry cells. `outflow` lets water leave
at its own speed, without pressure, and lets none in.

## 3. Exchange with a study

- The initial speed of a face is the mean discharge of its cells over their mean depth. It is
  zero on dry faces and walls, and where dry ground stands above the water beside it.
- The discharge of a cell is the mean of its two faces over the last step. It is zero at or
  below `dry_depth`, which has no other effect here.
- Signals keep their value at the start of a step. Steps end at samples and output times.
- Boundary volumes add the face discharges, and agree with the change of water to rounding.
- A checkpoint also stores the face speeds. Resuming gives the same bits.
- A run that asks for a number of steps moves dry ground by at most one second at a time.

## 4. Proven

Depths stay nonnegative and mass is conserved. Each face has one speed. A lake at rest stays at
rest beside dry banks for any step. With the factor 3/2 above, transport gives weighted means of
neighbouring speeds: it creates no new extreme. Kinetic energy may still rise with extended values.
Averaging adds no energy. Mirrored and transposed problems have mirrored and transposed solutions.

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
| Channel at normal depth | Depth 0.15% high after two hours, discharge even to 1e-12 |
| Circular dam break, 0.05 m cells | Mean depth error 2.3 mm on dry ground and 2.4 mm on wet ground |
| Mostly dry valley of 48,000 cells | 0.7 times the time of first order on one worker, 2.3 to 2.6 times on six |

### Laboratory flume

Córdoba flume (ROLLER v.2, doi 10.5281/zenodo.10581318, CC BY 4.0), without calibration, against first order on
equal cells. The criterion was fixed beforehand: no test worse by more than 10% and 2 mm.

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
| `a09` uniform flow, speed | 6.7e-15 | 3.4e-15 | **5.0e-3** | 1e-12 |
| `a10` decay between two free sides, discharge | 0.084 | 0.012 | **1.26** | 0.13 |
| `a10` changes of sign | 0 | 0 | **48** | 0 |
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
- Levels are too high upstream of an abrupt step, whatever the cells.
- At 0.9 of the largest step the linear analysis finds growing short waves above Froude 1, and energy can rise for
  a step in violent flow. A `cfl` of 0.8 or less removes the first and reduces the second.
- No structures. A weir with vertical faces is only a step of the ground.
- A free side imposes nothing on subcritical outflow. Use it where the outflow is supercritical, and
  `level` elsewhere. The run reports the first subcritical use.
- Friction is implicit but weighs only the end of each pass.

Verification: Claude Opus wrote the engine, its connection to the product and this sheet. A different model
(Claude Sonnet, fresh context, 2026-12-31) compared the code with the specification, repeated the stability
analysis and asked for the corrections made here. It did not rerun the registered cases.
No hydraulic engineer has reviewed the scheme.

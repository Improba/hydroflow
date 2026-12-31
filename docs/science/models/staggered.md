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
F  = h_upwind u                                      0 where θ = 0
h* = h - λ (ΔFx + ΔFy)
R  = θ u - λ (change of the momentum carried by the mean discharges, taken upwind)
M  = θ* + δt g n² |V| θ*^(-1/3)
P  = λ g (difference of h* + b across the face)
u* = (R - max(θ*, h* of the lower cell) P) / M       if it has the sign of P
   = (R - min(θ*, h* of the higher cell) P) / M      otherwise, if it has the opposite sign
   = 0                                               otherwise
```

Lower and higher refer to the water levels. A step makes two passes of the same `δt`, then
averages depth and momentum with the start. One pass alone is unstable where the flow
follows the grid. `δt` is `cfl` times the largest step that keeps, at the start of both passes:

- the outflow of each cell and of each face volume within the water it holds;
- `λ (max|u| + max|v| + √2 √(gh)) ≤ 1` in wet cells, with 1 for `√2` on a grid one cell wide.

If the second pass asks for less, the step starts again. There is no depth threshold.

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
rest beside dry banks for any step. Transport alone creates no kinetic energy, and averaging
adds no energy. Mirrored and transposed problems have mirrored and transposed solutions.

## 5. Observed

A linear analysis on a flat bed found no growing mode up to 0.9 of the largest step, for
ten pairs of speeds and Froude numbers up to 10. That is a calculation, not a proof.
**Energy may rise.** A wave two cells long can multiply its own by 3.2 in one step before it
decays. On 1,200 random closed grounds energy never exceeded that of the start, nor that of 20 steps
before. The [acceptance trials](../../../crates/hydroflow-engine/tests/base.rs) hold these and the following.

| Trial | Result |
|---|---|
| Thick plate, 10 cells long with vertical faces | Level over the plate 109.5 mm for 105.0 mm in theory, 4.3% high. The Python prototype gave 111.6 mm with 40 cells, 6.3% high |
| Oblique crest of a ring, 20 cells wide | Axis and diagonal differ by 0.7%, each within 1% of a fine radial solution |
| Channel at normal depth | Depth 0.16% high after two hours |
| Mostly dry valley of 48,000 cells | 0.7 times the time of first order on one worker, 3.0 times on six |

### Registered cases

The cases ran with the first-order thresholds unchanged. Bold values miss them.

| Case, metric | First order | Second order | Staggered | Threshold |
|---|---:|---:|---:|---:|
| `a05` wet dam break, depth | 1.64e-4 | 3.16e-5 | 1.71e-4 | 2.5e-4 |
| `a06` dry dam break, depth | 1.86e-4 | 4.51e-5 | 1.85e-4 | 2.8e-4 |
| `a07` subcritical bump, depth | 0.0364 | 0.0019 | **0.0582** | 0.055 |
| `a07` bump with a jump, depth | 0.0341 | 0.0073 | **0.0621** | 0.052 |
| `a07` transcritical bump, depth | 0.0442 | 0.0061 | **0.294** | 0.067 |
| `a07` transcritical bump, Froude number at the outlet | 0.0089 | 0.0002 | **0.0763** | 0.014 |
| `a07` transcritical bump, discharge | 0.0179 | 0.0028 | 1.4e-11 | 0.027 |
| `a08` channel with a jump, depth | 0.303 | 0.037 | 0.4597 | 0.46 |
| `a09` uniform flow, speed | 6.7e-15 | 3.4e-15 | **4.9e-3** | 1e-12 |
| `a10` decay between two free sides, discharge | 0.084 | 0.012 | **1.23** | 0.13 |
| `a10` changes of sign | 0 | 0 | **40** | 0 |
| `a11` planar basin, depth | 0.0179 | 0.0034 | 0.0154 | 0.027 |
| `a12` simple wave, order at least | 0.88 | 1.81 | 0.86 | 0.8 |
| `l01` wet and dry dam breaks, order at least | 0.74, 0.63 | **0.62, 0.24** | 0.72, 0.61 | 0.7, 0.6 |
| `l02` radial basin, amplitude after ten periods | 0.592 | 0.174 | **0.848** | 0.77 |
| `l10` vortex, order of depth at least | 0.99 | 2.34 | 1.30 | 0.8 |

`a01` to `a04`, `l07` and `l08` also pass, as do the invariants of the cases above except `a10`.

- **Smooth crests pass water with too little head.** On the transcritical bump the water upstream
  is 16 mm too low, for 2 mm too high at first order. The error halves with the cells (0.294, then 0.145).
- `a09` compares with a slope that goes on past the sides. The outer cell of a `level` is flat.
- `a10` needs water to enter through a free side. This scheme lets none in, so the strip drains.
- `l03` and `l04` need supercritical inflow and periodic sides, and are refused. In `l09` the
  building stays dry and the only miss is the comparison with a single Euler step, as at second order.
- `r01` and `r02` compare with archived first-order results, so they differ. `m01` was not run.

`scripts/check_scheme.py staggered` repeats the smoke cases in CI. It fails if any case changes side.
For another profile use `xtask run <profile> --cli <path> --scheme staggered`.

## 6. Limits

- First order in space and time. Every wave and crest needs several cells.
- Levels are too low upstream of a smooth crest and too high upstream of an abrupt step.
  Neither error is on the safe side for every use.
- No structures. A weir with vertical faces is only a step of the ground.
- A free side imposes nothing on subcritical outflow. Use it where the outflow is supercritical, and
  `level` elsewhere. The run reports the first subcritical use.
- Friction is implicit but weighs only the end of each pass.

Verification: Claude Opus connected the engine to the product and wrote this sheet from the
specification and the measurements above. A different model has yet to review that connection.
No hydraulic engineer has reviewed the scheme.

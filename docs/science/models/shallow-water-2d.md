# Saint-Venant 2D model

| Item | Specification |
|---|---|
| Model | Hydrostatic shallow-water flow with a free surface in two horizontal dimensions |
| Product scope | F-2D-001 to F-2D-003, F-QUA-003 and F-QUA-004 ([product reference](../../PRODUCT.md)) |
| Numerical scheme | [ADR 0010](../../architecture/adr/0010-schema-2d.md) |
| Status | D1 reference implementation with moving shorelines, zonal friction and prescribed boundaries. The full R0 specification below includes later stages. |
| New studies | Use the [staggered scheme](staggered.md). This sheet describes the first-order scheme, which runs when a study gives no scheme |
| Related documents | [Limits](../limits.md), [validation matrix](../validation.md) and [protocol](../protocol.md) |

The [bibliography](../bibliography.md) records the source and status of claims from the literature.

The [verification input](../../contracts/hydraulic-study.md) currently covers
nonnegative depth, optional zonal Manning friction, walls, open and periodic boundaries,
first-order HLLC, an [optional second-order scheme](second-order.md) and a configurable CPU worker count. HLL is a test-only face flux control. See the
[determinism rules](../../architecture/adr/determinism.md). Changing the view
has no effect on the hydrostatic reference for [adaptive physics](../precision-adaptable.md).

## 1. What the model computes

The solver advances cell averages of depth and horizontal discharge per unit
width. The application stores requested depth and horizontal velocity
fields at scheduled times. Water levels, section flows, inundated areas,
first arrivals and peaks derived from these snapshots depend on sampling,
interpolation and the wetting criterion. A peak between frames can be
missed. Section 7 describes separate diagnostics at accepted updates.

Hydrostatic pressure is the weight of the water column. Vertical velocity profiles, jets and detached nappes require [local models](../local-models.md).

## 2. Equations

The conserved variables are vertical water depth `h` (m) and discharges per unit width `qx = h u` and `qy = h v` (m²/s), where `u` and `v` are depth-averaged horizontal velocities. The bed elevation is `z(x, y)` (m), and the free-surface elevation is `eta = h + z`.

```text
d(h)/dt  + d(qx)/dx + d(qy)/dy = 0
d(qx)/dt + d(qx²/h + g h²/2)/dx + d(qx qy/h)/dy = - g h dz/dx - g n² qx |q| / h^(7/3)
d(qy)/dt + d(qx qy/h)/dx + d(qy²/h + g h²/2)/dy = - g h dz/dy - g n² qy |q| / h^(7/3)
```

Here `g` is gravity, `n` is Manning roughness (s/m^(1/3)) and `|q| = sqrt(qx² + qy²)`. The first equation conserves water volume. The momentum equations balance inertia and hydrostatic pressure against bed slope and friction.

For a unit normal `nu`, let `un = (u, v) · nu` and `c = sqrt(g h)`. The characteristic speeds are `un - c`, `un` and `un + c`. Boundary data depend on the normal Froude number `abs(un)/c`, subcritical below 1 and supercritical above 1. The cell diagnostic uses `Fr = sqrt(u² + v²)/c`. Both ratios apply to wet cells.

## 3. Assumptions

| ID | Assumption | Consequence |
|---|---|---|
| H1 | Incompressible water of constant density | Excludes high sediment loads, air entrainment and stratification. |
| H2 | Hydrostatic pressure, with vertical accelerations small relative to gravity | Weir crests, undular hydraulic jumps, initial breach transients and impacts on obstacles require other models. |
| H3 | Uniform horizontal velocity over depth | Excludes secondary currents in bends and recirculation in a vertical plane. |
| H4 | Moderate bed slope, with vertical depth and horizontal velocity | On steep slopes, neglected terms are of order slope squared. Vertical depth and bed-normal thickness differ by 0.5% at 10% slope and 4.2% at 30% slope. |
| H5 | Fixed impermeable bed | Excludes erosion, deposition, infiltration and a widening breach. |
| H6 | Manning friction with time-independent roughness | Excludes very thin laminar flow, obstacles as large as the depth and vegetation bending under flow. |
| H7 | No modeled horizontal turbulent diffusion | Recirculation behind obstacles is qualitative. |
| H8 | Single free-surface elevation per point | Excludes wave breaking, jets and pressurized flow under bridges or through culverts. |
| H9 | No Coriolis force, wind, variable atmospheric pressure or surface tension | Very large water bodies, tides and wind-driven seiches are outside scope. |
| H10 | Water enters through boundaries or the initial state | Distributed rain, point sources and losses are unavailable. |

The H4 percentages follow from the geometric ratio `1 - 1/sqrt(1 + s²)` for slope `s`. They measure geometry, not hydraulic error.

## 4. Applicability

The model targets flows whose horizontal extent is large relative to depth, including river and floodplain flooding, long dam-break waves and filling or draining low areas.

| Situation | Applicability |
|---|---|
| Slow overbank flooding and inundated plains | Within scope if the assumptions hold. |
| Dam-break wave away from the structure, with a dry front and friction | Within scope, subject to the front limits. The model omits some physical spreading mechanisms. |
| Hydraulic jump | Jump relations give conjugate depths while conserving mass and momentum. Downstream conditions and the scheme determine location. Internal shape and length remain unresolved. |
| Flow over a sill, levee or weir | Valid away from the structure. H2 fails at the crest and a structure law would be needed (F-2D-005, under consideration). |
| Thin sheet flow on a steep slope | Near the limits S-3, S-4 and S-8. H4 and H6 become questionable. For nonplanar topography at cell scale, a bed step comparable to the depth can distort the slope force and discharge. |
| Immediate vicinity of a building or pier | Qualitative (H2, H3, H7). |
| Pressurized flow, culvert or pipe network | Outside scope (H8). |

Flag calculations outside this domain (F-QUA-007). The bed-step-to-depth diagnostic in section 7 helps locate regions needing scrutiny.

## 5. Numerical scheme

[ADR 0010](../../architecture/adr/0010-schema-2d.md) proposes this scheme. Each terrain pixel supplies a rectangular cell of size `dx` by `dy`, carrying `h`, `qx`, `qy` and `z`. Each step evaluates all face fluxes before updating the cells. The formulas use `G` for the left cell and `D` for the right cell in increasing `x`. For a face in the other direction, exchange `u` and `v`.

### 5.1. Precomputed bed differences

Since the bed is fixed, precompute the face bed step and the reconstructed bed jump once.

```text
dz = zD - zG                                    bed step at the face
pK = minmod(zK - zK_previous, zK_next - zK)       limited bed increment in cell K along the normal
db = dz - (pG + pD) / 2                          reconstructed bed jump, zero on a plane
minmod(a, b) = 0 if a b <= 0, otherwise the argument with smaller absolute value
```

Compute these quantities from differences of adjacent bed elevations. The scheme then reads `h`, `dz` and `db` and needs neither absolute bed elevations nor `h + z`. In exact arithmetic this is equivalent to the elevation form of `xia2017srm`, independently re-derived and tested on random inputs with a negative control. In binary64, vertical translation preserves the interior reconstruction if every input bed difference remains unchanged and `db` uses the expression above. At a prescribed stage, the difference between stage and bed must also be preserved. Adding 2^53 m to a bed at zero and a level at 1 m can round both to the same binary64 value. The expression `(zD - pD/2) - (zG + pG/2)` loses that property at very large absolute elevations, as the reviewer demonstrated. Terrain elevation precision remains a data limitation.

At the first and last interior faces, repeat the last available bed difference for the limiter. This amounts to affine extrapolation without forming an external elevation, including next to a wall. Use zero slope on a nonperiodic axis with one cell. A one-cell periodic axis uses its elevation offset as `dz` and has `db = 0`. For a periodic test, take the neighbor from the opposite side and apply the prescribed bed elevation offset. Treat the seam as an interior face.

### 5.2. Surface reconstruction

**Emergent step.** If `hD = 0` and `dz >= hG`, set both reconstructed depths to zero and directly assign `FG = (0, g hG²/2 + PG, 0)` and `FD = (0, 0, 0)`, with `PG` from section 5.4. If `hG = 0` and `-dz >= hD`, exchange the roles of the cells. Use strict zero depth in these branches. The branch already accounts for the slope source and must finish without adding another correction.

This avoids binary64 cancellation (see [shoreline counterexamples](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/shore.json)). In exact arithmetic the branch matches the general formulas for any velocity. With dry D, `delta = dz - hG >= 0` implies `sD = 0`, `sG <= delta` and `m = dz`. Both reconstructed depths and the homogeneous flux vanish. With `DbG = dz - hG`, the remaining term equals the hydrostatic pressure in G. The opposite case follows by symmetry.

**Other faces.**

```text
delta = hD - hG + dz                            difference in free-surface elevation
sG = max(0, min(dz - db, delta))                limited surface rise from G
sD = max(0, min(db - dz, -delta))               limited surface rise from D
m  = max(sG, dz + sD)                           face bed elevation relative to zG
hG* = max(0, hG - (m - sG))
hD* = max(0, hD - (m - dz - sD))
```

The reconstruction uses cell velocities `uG = qxG / hG` and `vG = qyG / hG` for `hG > h_sec`, and zero otherwise. Apply the same rule to D (`xia2017srm`, equations 24–31). A strictly dry reconstructed trace carries zero discharge and its velocity is set to zero in section 5.3. This subtractive formulation keeps `0 <= h* <= h` in binary64.

### 5.3. HLLC flux

Use `cG = sqrt(g hG*)`, `cD = sqrt(g hD*)` and physical flux `F(h, u, v) = (h u, h u² + g h²/2, h u v)`.

```text
Set uG = vG = 0 if hG* = 0, and uD = vD = 0 if hD* = 0.
SG = min(0, uG - cG, uD - cD)        SD = max(0, uG + cG, uD + cD)
If SD - SG = 0, assign zero flux (both traces are dry).
Mass and normal momentum (k = 1, 2):
    F*_k = (SD F_k(G*) - SG F_k(D*) + SG SD (U_k(D*) - U_k(G*))) / (SD - SG)
Tangential momentum:
    F*_3 = F*_1 vG if F*_1 >= 0, otherwise F*_1 vD
```

Here `U = (h, h u)` is the reconstructed conserved state in the normal direction. Mass uses the HLL flux. The mass flux carries tangential velocity from the upwind cell. For the same wave-speed estimates, this is equivalent to using the sign of the classical HLLC contact speed (`toro2001shock`, as used in `xia2017srm`, Appendix A). The reviewer re-derived the equivalence and checked 250,000 faces. The numerical estimates `SG` and `SD` are bounded by the cell-center speeds used in the step rule. They differ from those in the cited appendix and do not bound all exact wave speeds. For example, the frictionless Ritter front on a flat dry bed with still water upstream travels at `2c`. The comparison HLL solver applies the normal formula to the third component as well.

### 5.4. Bed-slope force and update

Each face contributes one momentum flux to each neighbor, including the slope source.

```text
eG = m - hG                                         height of the face above the surface of G
bG = max(db, dz - pG)
wG = min(1, 2 hD / hG)
DbG = max(0, eG - wG (eG - max(0, min(bG, eG))))    if hD > h_sec and eG > 0,   max(0, eG)   otherwise
DbD: the same for D, with eD = m - dz - hD, bD = max(-db, pD - dz) and wD = min(1, 2 hG / hD)

PG = (hG - hG*) uG (2 uG + cG)                                     if uG >= 0
PG = (hG - hG*) g/2 hG (max(0, 1 + uG/(2 cG))⁴ - 1)                 if uG < 0
     with cG = sqrt(g hG), both if hG + uG²/(2g) < dz,    PG = 0 otherwise
PD: the same for D, with -uD for uG and -dz for dz

Flux seen from G: FG = F* + (0, g/2 (hG + hG*) (m - DbG) + PG, 0)
Flux seen from D: FD = F* + (0, g/2 (hD + hD*) (m - dz - DbD) + PD, 0)

U_i(n+1) = U_i(n) - dt/dx [FG(east face) - FD(west face)] - dt/dy [same form in y]
```

These are the corrections from `xia2017srm`, equations 32–34, with three changes. In the paper `bG = db`,
`bD = -db`, `w = 1` and `P = 0`. The changes act only where the face stands above the water of the cell, `e > 0`.

- **A cell feels the smaller of its own slope and the mean of the two.** With the mean alone, water at
  the bottom of a hollow feels half the slope of a bank that holds a film, although its own cell is
  level. Higher ground on the other side keeps the water in place, so the push never ends. 9 µm of
  water between ground 1 and 2.8 m higher passed 40 m/s. With its own slope alone, a damp
  bank would push a pool that its step confines: a review measured 0.19 m/s after one step.
- **A film pushes deep water less.** `w` keeps the whole slope for a sheet at least half as deep
  above as below, and fades to the pressure of water at rest. Without it, 0.1 mm of water above a
  pool of 1 cm raised the energy 15 times. One half is a choice, made before the corpus ran.
- **A step too high for the head of the water acts as a wall.** Beside a dry center, `P` completes
  the pressure on a wall. Water that comes gets the flux of section 5.3 between a cell and its
  mirror image. Water that leaves gets the exact pressure of the rarefaction at a wall, which
  never falls below zero. A film can still cross the face both ways. With the pressure at rest
  alone, a bank sends waves back without loss, and the explicit step then amplifies them.
  A pool between two dry banks sloshed at 0.27 m/s for ever, and waves of 3 cm below a bank drew
  4,800 m³ from a river. If the head reaches the other center, `P` is zero.

On a plane under a uniform sheet nothing changes. On a smooth bed under a sheet that varies slowly, the difference from the paper falls with the
cell size, but it can be large on coarse cells. Where a steep bed drops by more than the head of the
sheet from one cell to the next, its faces count as walls and slow the flow (limit S-19). The dry test uses the neighboring cell-center depth. The paper uses its own threshold of 1e-10 m. In a lake at rest, including around an island, opposite flux contributions cancel in exact arithmetic if the boundaries preserve rest. In active flow of uniform depth over a plane, the interior reconstructed depths both equal `h`. For constant signed `dz` in `x`, the bed produces `-g h dz/dx` in the `qx` balance. Section 6 gives the corresponding open-boundary term. Exactness for a uniform state on a plane does not establish exactness for other states or bed profiles (limit S-4).

### 5.5. Friction

Each cell inherits the study default or the coefficient of its assigned zone.
The [input contract](../../contracts/hydraulic-study.md) requires a source
for each coefficient. The field stays fixed throughout the run. There is
no built-in terrain value. Omission selects frictionless flow.

After updating the fluxes, apply Manning friction implicitly in each cell at the updated depth. With intermediate discharge `q°` and `a = dt g n² / h^(7/3)`, the solution of `q + a |q| q = q°` is

```text
q = q° * 2 / (1 + sqrt(1 + 4 a |q°|))        for h > h_sec;   q = 0 otherwise
```

The factor is between 0 and 1 and multiplies both discharge components (`xia2018friction`, equation 34, with symbolic residual check). Thus friction alone cannot reverse or accelerate the intermediate discharge.

The CPU implementation evaluates `h^(7/3)` as `h² cbrt(h)` and separates
powers of two in the products, norm and square root. If the multiplier
becomes subnormal or rounds to zero, it scales each original component
using the combined exponent. This protects a representable discharge
even when the multiplier alone would underflow. Inactive cells have zero
discharge before this calculation. A zero coefficient leaves both
components unchanged.

The [friction checks](../../../validation/reports/gates/d1/friction/README.md)
cover the sourced zone map, momentum balance and conservation on uneven
beds. They do not validate local roughness values for a real site.

### 5.6. Time step

```text
E = all cell centers and boundary traces at the start of the step
ax = max over E of abs(u) + sqrt(g h)
ay = max over E of abs(v) + sqrt(g h)
dt = C / max(ax/dx + ay/dy, 2 min(ax, ay)/min(dx, dy))          0 < C < 1, reference 0.9
```

The second bound is new since 31 December 2026. No speed `ax` or `ay` is less than the fastest
celerity `sqrt(g h)`, so a wave in water at rest crosses less
than half a cell per step in each direction. In fast flow, `u + sqrt(g h)` can cross more. A review of
200 rows near the critical speed found no growth there. Square
cells always obey it. On long cells or single rows, the first bound alone lets waves cross up to
`C` cells. Above an even slope with a wall or a bank at its top they then grow without end. On
flat or rough beds they do not. Other solvers with wetting and drying have a bound of one half
on whole signals (`shaw2021lisflood`).

Express all velocities in grid coordinates. A prescribed tangential velocity at an x-normal face can determine `ay`. Recompute traces and both maxima each step. Evaluate time-dependent data at the start of the Euler step. Limit the step to the next data discontinuity or requested time. If both maxima vanish, fluxes vanish and the next requested time determines the step.

**Water that a slope sets in motion.** These speeds say nothing of what gravity adds
during the step. A film of 0.1 mm at rest allows steps of minutes, in which a slope of 0.1
gives it over 200 m/s. After friction, every cell must satisfy

```text
dt (abs(qx)/dx + abs(qy)/dy) <= h
```

so water crosses at most one cell in a step at its final speed. Otherwise the step starts
again from the same state with half the duration, up to 40 times, then the run fails. From rest,
the speed after one step is then at most `sqrt(a dx)` for an acceleration `a`, less than
falling by the bed step of a face gives. [Second order](second-order.md) has the same rule.

**Proof in exact arithmetic.** Let `f` be the mass flux directed out of cell `i`. In the normal direction let `a` denote `ax` or `ay`, and let `w` be the outward component of the interior cell velocity. For every admitted boundary flux in section 6 and every interior face,

```text
max(f, 0) <= h_i (a + w)/2.
```

- At an HLL or HLLC face, the inflow contribution has favorable sign. A dry interior trace contributes no outflow. Otherwise take `P = SD` and `M = -SG` in the outward frame. The outflow is bounded by `h_i* P (w+M)/(P+M)`. The bounds `-M <= w <= P` and `0 <= P,M <= a` follow using `h* <= h`. The coefficient increases with `P` and `M` on this domain, so it is at most `(a+w)/2`. This includes same-sign wave speeds. When `P+M = 0` the flux is zero.
- Walls and inlets give zero outflow. For a free outflow that copies the interior, `f = h_i w` satisfies the bound since `w <= a`.
- At prescribed stage, both states must be active and subcritical. Write `p = w/c_i` and `x = c_b/c_i`. Then `f/(h_i c_i) = x²(p+2-2x) <= (p+2)³/27`, with the maximum over `x >= 0` at `x = (p+2)/3`. For `-1 < p <= 0` this bound is at most `8/27 < 1/2`. For `0 <= p < 1` its derivative is at most 1, giving an upper bound `1/2 + p`. In both ranges, `a >= c_i (1 + abs(p))` yields the required estimate. An arbitrary stage imposed on a supercritical cell lies outside this proof.

Divide the total outward flux by the corresponding cell lengths. The bound is `h_i (ax/dx + ay/dy)` because `w` cancels between opposing faces. This gives `h_i(n+1) >= (1-C) h_i(n)` even at corners. A strictly dry cell cannot send water out. For `0 < h_i <= h_sec`, velocity is zero but differences in depth may drive outward HLL mass flux. At `C = 1` the bound is sharp for a motionless cell with four dry neighbors on a flat bed.

**Step checks.** Before accepting a step, verify the outward budget using the applied fluxes. The sum `dt Σ max(f,0)/length`, using `dx` or `dy` according to the normal, must fit in `h_i`. Check the updated state as well. Positive outflow from a strictly dry cell, budget overrun, negative depth or nonfinite state all fail the step and terminate the calculation with cell, flux and time diagnostics. Keep the failed value visible instead of clipping it. At `C = 1`, binary64 updates can lie a few units of roundoff below zero relative to the initial depth (see [numerical trials](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/resultats-2.txt)). The reference `C = 0.9` gives a 10% margin in exact arithmetic.

In a fully dry closed basin the kernel advances to the requested final time
without flow. For a steps-only test with no target time, the stationary clock
advances one second per update. This convention is limited to zero water.

The dry convention keeps the depth exactly as stored. On entry and after
every accepted update, set both discharge components to zero for `h <= h_sec`.
For cell velocities in the CFL test and reconstruction use the same cutoff.
Only a strictly zero reconstructed depth resets the inherited trace velocity.
The neighbouring cell tests in section 5.4 also use `h_sec`. The
[pre-run review](../../../validation/reports/gates/d1/cutoff/review.md)
records why the sensitivity study includes this source term.

### 5.7. Properties and evidence

The optional [CUDA implementation](../../../validation/reports/gates/d5/driver.md)
used this same one-layer scheme until the changes of 31 December 2026 to sections 5.4
and 5.6. It now refuses beds that are not flat. D1 remains the CPU reference. Device
agreement uses [separate numerical limits](../device-agreement.md).
It does not establish physical accuracy or validate adaptive layers.
Periodic seams remain CPU-only.

| Property | Statement | Evidence at R0 | Engine validation |
|---|---|---|---|
| Volume conservation | In exact arithmetic the sum of depths changes only through boundaries. Measure the residual in binary64. | Shared mass flux at each face | Volume conservation |
| Well-balancing | A lake at rest, including islands, stays at rest to roundoff when boundary traces preserve rest and the elevation shift across a connected wet periodic seam vanishes. | `xia2017srm`, independent symbolic check, two independent implementations with stage deviations below 2e-15 m over 1000 steps | Submerged lake and lake with island |
| Nonnegative depth | With admitted fluxes and `C <= 1`, exact arithmetic preserves `h >= 0`. | Section 5.6 and [boundary trials](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json) | Dry-bed dam break, Thacker and robustness |
| Slope force on a plane | Uniform active depth and Manning normal velocity form a fixed point when the boundary traces reproduce that state. | ADR 0010 interior trials and section 6.2 boundary checks | Uniform flow |
| No friction-induced reversal | Friction scales the discharge by a factor in [0, 1]. | Symbolic calculation | Thin-layer decay |
| Accuracy | First formal order on smooth solutions. For discontinuous solutions, observed L1 order is below one. For a moving contact (tangential velocity) with numerical diffusion, the expected asymptotic order is 1/2 (`banks2008convergence`). | Independent 1D dam-break oracle on 200–800 cells found depth orders from 0.65 to 0.84 and discharge orders down to 0.60. | Simple wave, analytical convergence series |

A fully discrete entropy inequality, general steady flows with nonzero discharge, bitwise symmetry and bounded velocities in very thin layers lack guarantees. For the entropy issue, `audusse2004hydrostatic` gives a counterexample for its own reconstruction. The positivity result concerns depth alone. See the [limits](../limits.md).

### 5.8. Optional schemes

A study can ask for [second order and local enrichment](second-order.md) or for the
[explicit staggered scheme](staggered.md). This section
describes the default.

## 6. Boundary conditions

### 6.1. Face states and admissible regimes

Use outward normal `nu`, positive outward normal velocity `un` and tangential component `ut`. Subscripts `i` and `b` denote interior cell and boundary trace respectively. Active water has `h > h_sec`. Regime tests use the normal velocity. An open face reads local bed elevation `z_i`, yielding `h_b = eta_b - z_i` for prescribed stage. The mirror cell at a wall shares the interior bed and depth.

The invariant construction assumes smooth flow and freezes geometry and neglects sources over the half cell. It requires both states to be active and subcritical, `abs(un_i) < c_i` and `abs(un_b) < c_b`. The outgoing acoustic characteristic at `un_i + c_i > 0` carries `J = un_i + 2 c_i`. The other acoustic characteristic comes from outside. Verify the interior state first, then verify the trace before evaluating the flux.

| Type | Face state | Applicability |
|---|---|---|
| Wall | Mirror state with `un_b = -un_i` and `ut_b = ut_i` | All regimes, including dry. The HLLC flux in section 5.3 gives exactly zero mass and tangential momentum flux. |
| Free outflow | Copy the interior state | Constant extrapolation when all waves leave. Flag subcritical or critical use as approximate and check separately for backflow. Exact dry depth gives zero flux. For `0 < h_i <= h_sec`, both pressure and the one-sided slope term in section 6.2 contribute to normal momentum. |
| Prescribed stage | Obtain `h_b = eta_b - z_i` from the prescribed stage and set `un_b = J - 2 c_b`. | Two subcritical states, so `c_b < J < 3 c_b`. For `J < 2 c_b` use prescribed exterior `ut_b`. Otherwise use `ut_i` with zero tangential transport at equality. |
| Prescribed inflow discharge | Given `q_b > 0` per unit width and `ut_b`, solve `2 sqrt(g h_b) - q_b/h_b = J` and set `un_b = -q_b/h_b`. | Two subcritical states. In particular `h_b > (q_b²/g)^(1/3)`. |
| Supercritical inlet | Given `h_b`, `q_b > 0` and `ut_b`, set `un_b = -q_b/h_b`. | Two active states with `un_i < -c_i` and `un_b < -c_b`. All waves enter. |

For imposed inflow, the scalar function increases strictly from negative to positive infinity. Its unique root is subcritical exactly when `J > sqrt(g h_crit)`, with `h_crit = (q_b²/g)^(1/3)`. Bracket the root between `h_crit` and `J²/g`. At a prescribed face, inactive, critical or incompatible states, missing data or failed root solves stop the calculation before the step. Report the face, time, states and failed condition. Section 6.3 covers changes of regime and inlets that start dry.

Free outflow can copy an interior state even under backflow, including its tangential velocity. Flag backflow from the first return and report its inflow volume. This constant extrapolation can represent uniform Manning decay. An actual external inflow requires its own data. For an imposed inflow, including incoming flow under prescribed stage, exterior tangential velocity defaults to zero and remains visible and configurable.

Use constant values or a time series starting at zero. Linear interpolation
and right-continuous holds both preserve the last value after the final
sample. Shorten steps at every knot to evaluate the next interval with
the correct data. A periodic condition covers a full side.
The tangential direction is the positive grid axis along the side.

A [Study](../../contracts/resume.md#organize-the-input) can partition a side
into segments of different conditions on whole cell faces. Each wall uses the
mirror solve in section 5.3. Each open face uses its own trace and the open
flux in section 6.2. At a corner, evaluate each face with its own normal and
width. Section 5.6 bounds each contribution separately, so a change of
condition between adjacent faces leaves the depth argument unchanged.
A mixed side breaks the repeated-line assumption even for uniform initial
data. The CPU solver then disables repeated-line reuse. The parallel
implementation can still skip the interiors of exactly dry regions. It
keeps all boundary cells and every positive film. See the
[stencil and replay checks](../../../validation/reports/gates/d2/throughput/README.md).

### 6.2. Open-face flux and slope source

Assign the prescribed mass flux directly as `f = -q_b`, including at a supercritical inlet. Multiplying `h_b un_b` can lose a bit. Other open faces use `f = h_b un_b`. Use the same `f` in the physical face flux and diagnostics. The [ghost-state witness](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/resultats.txt) shows that HLLC with a prescribed-discharge ghost state can return a different mass flux.

```text
j = inward neighbor of i along the normal
d = z_i - z_j                         (0 without a neighbor)
s = max(0, min(d, (h_i - h_j) + d))    (0 without a neighbor)
F_outward = (f, f un_b + g h_b²/2 + g h_i s, f ut_b)
```

For example, on a free outlet with `h_i = h_j = d = h_sec` and zero
velocity, the limited rise equals `h_sec`. The normal momentum flux
is `1.5 g h_sec²` even though the mass flux vanishes.

The project term `g h_i s` extrapolates the limited surface rise of section 5.2 with `db = 0` and uses `h_i` for column weight. It changes only normal momentum. Rotate normal and tangential components back to grid axes and subtract the outward contribution. Apply this one bed correction at the face.

- At rest, a wet neighbor gives `(h_i - h_j) + d = 0`. A dry neighbor next to a wet interior cell gives `d <= 0`. A dry interior cell gives `h_i s = 0`. The correction therefore vanishes at lake rest including a shoreline. The trace must preserve that rest state.
- At uniform active depth on a plane, `s = max(0,d)`. For the corresponding extended interior face `db = 0`, both reconstructed depths equal `h_i` and `DbG = 0` in the outward frame, giving the same correction. If the boundary traces reproduce the state, the plane slope is therefore recovered at the ends of any row with at least two cells. With `g h S = g n² q²/h^(7/3)` for longitudinal downhill flow on slope `S`, the implicit Manning step restores the initial discharge for any admissible step.
- For other profiles the one-sided closure is approximate. The [boundary trials](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/essais.md) compare it with omission of the correction, which loses the uniform-flow equilibrium, and a slope-only correction, which loses lake rest. Transient stability remains unproven by these trials.

The [boundary checks](../../../validation/reports/gates/d1/boundaries/README.md)
cover both orientations, all three bump regimes, friction, a steep bed
and the shifted periodic seam. When bed, roughness and the complete
state repeat bitwise along a wall-bounded axis, the CPU solver can reuse
identical face evaluations. If every transverse discharge is positive
zero, [one wall evaluation](../../../validation/reports/gates/d1/boundaries/transpose/README.md)
also supplies the opposite wall and the interior across that axis.
Otherwise the walls are evaluated separately. Every open face is always
evaluated individually. The [budget guard](../../../validation/reports/gates/d1/boundaries/replay/README.md)
shares equal updates only after all four flux components agree bitwise
between both walls and the transverse interior. Otherwise the solver
checks each budget separately and rechecks symmetry after the update.

### 6.3. Rivers

These conditions accept every state of the cell beside them. `J = un_i + 2 c_i` as in
section 6.1. A face that closes, such as an inlet without discharge, is exactly a mirror
wall at both orders. Only the pressure of enriched cells still stops short of it, as it
does beside every open side. Water that enters has no tangential velocity.

**Inflow.** A total discharge `Q` in m³/s enters through faces of width `w`.

```text
still     level at which the segment holds the same water as its cells do now
critical  level at which sum(w sqrt(g) d^(3/2)) = Q
d_k       = max(0, max(still, critical) - z_k)
q_k       = (Q / w) d_k^(5/3) / n_k / sum(d^(5/3) / n)
```

Uniform flow on one slope has this distribution. The highest level of the cells would
serve as well as `still` in deep water, but a film on a bank would then set the share of
the whole river. If a cell of the segment has no friction, `n` drops out. The face depth
is the subcritical root of `2 sqrt(g h) - q/h = J` in section 6.1 while the river draws
the water of the cell along, `un_i + q/h_i <= 0`. Otherwise a bore runs into the cell, and
the depth is the root of

```text
un_i - (h - h_i) sqrt(g (1/h + 1/h_i) / 2) = -q/h        h >= max(h_i, critical depth)
```

Where 1 mm of water ran at 12 m/s against an inlet of 0.01 m²/s, the smooth relation gave
a depth of 3.8 m and the run failed. The bore gives 0.17 m.
Without a root, or beside a dry cell, the face has the critical depth. The mass flux is
`-q` in all cases. The
first-order step uses the mean of `Q` at its start and end, and Heun's stages give the
same mean, so linear and held signals enter exactly. A signal that jumps at the end of a
step still has its earlier value there.

**Level.** With `d = eta_b - z_i` and `fall = (max(J, 0) / 3)² / g`, the critical depth on
the outgoing characteristic:

```text
un_i >= c_i, d at most the conjugate depth    copy the interior, level without effect
un_i < c_i, d < fall                          h_b = fall, critical outflow, level without effect
otherwise h_b = d    if d <= h_i              un_b = J - 2 c_b
                     if d > h_i               un_b = un_i - (d - h_i) sqrt(g (1/d + 1/h_i) / 2)
dry cell                                      closed if d <= h_sec, else un_b = -c_b
```

Inflow is at most critical, `un_b >= -c_b`. A bed above the level needs no rule of its
own: a dry cell closes and a wet one falls freely. Section 6.1 differs in that it uses the
smooth relation in both directions and stops outside its regime. The conjugate depth
`h_i (sqrt(1 + 8 Fr²) - 1) / 2` is where a bore stands still, so the switch follows the
flow. The slope push `s` of section 6.2 becomes `s²/d`, and likewise at second order. Both
agree in uniform flow and at rest. The square removes a feedback that lets a ripple on a
lake grow.

While a level changes, a step uses the mean flux over its duration, for the water of the
cell at its start and, with Heun, once more for the water of the first stage. Three Gauss
points on each side of the time when `d` passes the depth in the second line above, or
`h_sec` in a dry cell, give this mean. The inflow onto dry ground grows with the power 3/2
of the time since then, so the values at the two ends of the step cannot. For a level that
passes a wide dry cell, the volume is within 0.05% of the integral of `sqrt(g) d^(3/2)`.
A level that turns the flow within a step lets water both in and out. The balance then
counts the two parts, integrated apart and cut where `un_b = 0` and at `d = h_i`, and their
difference stays the mean flux that moves the water. The part that leaves carries the
momentum along the side. For water at rest the part
against the main flow is exact to 1e-5. The net flux has fewer cuts: a review measured an inflow
0.03% too high for a level from 0.5 to 1.5 m in 1 s, and up to 1% off for a rise to 4 m. What remains is the water of the cell, which the step holds still. For a
cell of 100 m at a depth of 1 m and a level from 0.8 to 1.2 m in 1 s, one step gives 17.22 m³ in
and 14.05 m³ out at first order, 17.25 and 14.03 with Heun, and small steps 17.26 and
14.04. Over 100 oscillations of 0.01 m it gives 783 m³ in and small steps 787.

**Normal depth.** With `k = sqrt(S)/n`, solve `k h^(2/3) + 2 sqrt(g h) = J` for `h_b` and
set `un_b = k h_b^(2/3)`, at most critical. In steady flow this is Manning's discharge.
Using the characteristic instead of the depth of the cell lets waves leave and keeps the
bound of section 5.6. Supercritical water leaves freely. Dry cells close.

The slope goes on past the outlet and gives energy to the water. A film of 1 cm at rest on
a slope of 0.1 gained six times its energy above the last cell, at 0.85 m/s. Manning's
uniform velocity is 1.47 m/s there. This is the condition at work, not an error.

**Slope and steps of the bed.** Beside these conditions the first order replaces the last
bed difference in section 6.2 by the smaller of the last two if they have the same sign,
otherwise by zero, as second order does. A step would push a film with its whole height.
Uniform flow therefore needs at least three cells between the sides.

**Sides that hardly let water through.** With `f` the flux and `m = h_i un_i`, the push `s`
counts for `min(1, |f| / max(|m|, 0.01 h_i c_i))`. Uniform flow has `f = m` and keeps all of
it. Behind a side that lets less through, the water cannot fall by `s`, and the whole push
would create energy. Beside an inlet or a normal-depth outlet it also drops out where it
opposes the flux. Below `|f| = 0.01 h_i c_i`, these two turn into a wall in proportion to
`f`, with the momentum flux, wave speeds, slopes and bed that a mirror wall has. Each of
these gets this weight once. The mass flux stays exact. In 2,499 random channels that such sides almost close, all schemes then
gained less than 0.01% more energy than between walls. A film on a slope of 0.04 above an inlet at a
Froude number from 0.02 still gains up to 1.5%, and 0.8% or less with steps 18 times shorter.
Uniform flow is exact only above a Froude number of 0.01. At 0.003, in 12 cells of 20 m and
2 m deep, its depth was off by 0.3% after 100,000 s. The discharge in the cells beside the
inlet and outlet was 34 to 38% too low, although the right volume crossed the sides. Read a
discharge from the balance or from other cells there.

**Supercritical inflow.** A discharge says nothing about the depth of a river that enters
faster than its waves. It enters at the critical depth, and the flow then tends to its own
depth along the channel. At a Froude number of 2 and a depth of 2 m, with `n = 0.035` and cells of
20 m, the first cell held 2.455 m and the eighth 2.03 m. Put such an inlet upstream of the area
under study, or give the depth with `supercritical_inflow`.

**Time step.** The maxima of section 5.6 also include, on both axes, the water that rivers
and changing levels bring by the end of the step, even onto dry ground. If the step is too
long, a bisection finds one within 5% of the longest that is allowed. A level that rises
from far below the ground thus costs a few steps before it arrives. A step also ends
where a level passes the threshold above if this happens between 25 and 95% of it, so that the second stage
does not empty a cell that is not yet wet. The lower bound keeps a rough bank from cutting a
rise into many small steps. A step is cut once, so an output time or a stop can change
where the cuts fall. A review measured 0.04 mm between two such runs. Beside these sides the maxima include the cell itself
and, at first order, `sqrt(g s)`, the speed that the slope can give to water at rest.

**Depth stays nonnegative.** Inflow gives no outward flux. The outflow of the other two
lies on the characteristic `J`, or on a shock with a smaller flux, and is at most critical
or a copy of the interior. The bound of section 5.6 for a prescribed stage therefore holds.

The [river tests](../../../crates/hydroflow-engine/tests/rivers.rs) compare a valley that
floods from dry with Manning's equation, and channels with the gradually varied flow
equation, for both schemes. They also cover lakes at rest, drainage, a jet across a level,
films, fast flow against an inlet, levels that cross the ground, sides that are almost
closed, restarts and worker counts. External solvers, including CUDA, refuse these conditions and
segments.

## 7. Diagnostics

The [application diagnostics](../../contracts/diagnostics.md) accumulate over all
accepted updates, including those between scheduled field outputs. The
[restart contract](../../contracts/resume.md) preserves these observations
when a run continues in a new archive. The application shortens steps at
absolute output times. Hold the output schedule fixed when comparing runs.

| Diagnostic | Definition and interpretation |
|---|---|
| Volume balance | `R = V_final - V_initial - V_in + V_out` in m³. Also give `abs(R) / max(V_initial, V_final, V_in, V_out)` when the denominator is positive. |
| Minimum depth | Report the smallest depth reached in the full calculation. |
| Time steps | Report the minimum, median and count. A collapse in the step size can indicate fast thin flow or problematic terrain. |
| Bed-step ratio `r` | For each wet cell, take the largest absolute neighboring bed step divided by depth. Report its time-maximum map and the affected volume fraction. The indicator can locate unresolved relief (S-3 and S-4), but equal ratios can behave differently depending on bed shape. |
| Maximum Froude number | Report the maximum over time per cell, using the full velocity magnitude. Supercritical flow alone does not determine jump location. |

`V_initial` and `V_final` sum depth times cell area. Compute `V_in` and `V_out` from `max(-f,0)` and `max(f,0)` over all boundary faces and time steps, weighted by face width and step duration. Beside a `river_level` that changes, integrate both over the step instead. If all four volumes vanish, report `abs(R)` only. To track cumulative roundoff, publish the maximum from the start, the number of steps and the scale used. Validation uses the case's registered metric and threshold, with positive initial volume as the scale for a closed basin. Outside a calibrated case, a multiple of machine roundoff alone cannot decide validity.

## 8. Parameters and defaults

Both the application and the [verification study](../../contracts/hydraulic-study.md)
require explicit values for gravity, Courant number and dry depth.
The reference values below guide setup. A case may specify other values.
See [product constant 4](../../PRODUCT.md).

| Parameter | Reference setting | Rationale |
|---|---|---|
| Gravity `g` | 9.81 m/s² | Reference analytical solutions (`delestre2013swashes`) |
| Manning coefficient `n` | User-supplied default and optional zone overrides, frictionless if omitted | Terrain-dependent. The interface may propose published values with sources. |
| Courant number | 0.9 | Positivity restriction |
| Dry-depth threshold | 1e-6 m | Numerical convention with a dedicated sensitivity case |

Verification: Claude Fable drafted the specification for the science track. Codex (GPT-6) reviewed it twice on 29 December 2026. The [second review](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt) withheld acceptance of the boundary closure. Codex revised the proof, boundary regimes and slope treatment and reran the witnesses. Second provider unavailable for that revision (V4). The [independent review](../../../validation/reports/gates/r0/scheme-review/README.md) accepts this revision as a D1 starting point. A hydraulic engineer has yet to review the applicability limits.

For the first implementation, agents replayed the [wet-bed checks](../../../validation/reports/gates/d1/wet-bed/README.md)
against the locked analytical and invariant cases. The reports include complete
trace hashes and both adjacent orders for each convergence check.

The [shoreline checks](../../../validation/reports/gates/d1/shoreline/README.md)
show that the first-order scheme can miss a very thin front and damp
oscillations substantially despite excellent volume conservation.

## 9. D1 verification

An independent GPT-6.3 Astra agent checked the equations and proof,
compared them with the solver, and tested the boundary argument by hand.
The first review found discrepancies in the description of thin outlets,
periodic beds, required settings and available fields. The reviewer
approved the corrections at `8be8384`. The [D1 results](../../../validation/reports/gates/d1/evidence/README.md)
connect the registered inputs to the observed verdicts.

The [Córdoba experiments](../../../validation/reports/gates/d1/evidence/steady.md)
gave no qualifying steady comparison. Seven missed the stability criterion
and one stopped at a prescribed outlet. No experimental accuracy for
upstream stage or a moving front follows from these runs. In particular,
small volume residuals and close agreement between two grids do not establish
the accuracy of a predicted arrival or a peak. See the [common error
control](../../../validation/reports/gates/d1/evidence/adaptive.md).

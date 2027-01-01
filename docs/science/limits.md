# Known limitations

This document describes where HydroFlow's models fall short and, where possible, by how much. The initial assessment was written in R0 before engine implementation. The evidence comes from the literature, analysis of the numerical scheme and tests on independent prototypes. Each limitation will be tested against the engine through a case in the [validation matrix](validation.md). Review and update this document at each phase gate.

**Measured** means a report gives a numerical result. **Demonstrated** means an independent reviewer has checked the argument. **Expected** means the literature identifies a limitation that the project has yet to test. Project proposals awaiting review are marked explicitly. Automatic presentation of validity warnings in the interface and the calculation record remains a goal (F-QUA-006 and F-QUA-007 in [PRODUCT.md](../PRODUCT.md)). No setting silently compensates for a limitation.

Report paths below are relative to `validation/reports/gates/r0/schema-2d/`. Source keys refer to the [bibliography](bibliography.md).

## Current implementation

The [kernel](models/shallow-water-2d.md) represents each water column by
its depth and two depth-averaged horizontal velocity components. The solver
supports optional zonal Manning friction, walls, free outlets, prescribed
flows and levels, and paired periodic boundaries. A [study edge](../contracts/resume.md#organize-the-input)
can combine any conditions at cell face boundaries except periodic ones,
which require whole sides. [Rivers](models/shallow-water-2d.md#63-rivers) can
enter and leave over dry ground. The opening width changes
in increments of one cell. Test sensitivity to its location and extent
before interpreting results near a truncated channel, as in the
[gorge exercise](gorge-boundaries.md). Free outflow uses the interior
state even if waves enter the domain. Check for
critical or subcritical use and separately for backflow, including
supercritical inflow. Only outward supercritical flow has all
characteristics leaving the domain. Review the
[run diagnostics](../contracts/diagnostics.md) and the
[boundary checks](../../validation/reports/gates/d1/boundaries/README.md).
It retains thin water even when the discharge is set to zero.
First wetting is the first accepted observation above the dry-depth threshold.
Its time is quantized by the time steps and depends on the threshold. The
reported peak can miss extrema between observations. First-order diffusion
can spread a sharp front over several cells. Neither arrival time at a probe
nor shock position follows from a small integrated depth error.
The [cutoff experiment](../../validation/reports/gates/d1/cutoff/README.md)
is research only. Smooth-wave convergence does not establish shock accuracy
or validate the future adaptive error estimate.
The technical trace has [explicit size limits](../guides/cli.md).
The following R0 analysis also covers mechanisms planned for later work.

## 1. Physical model limitations

These limitations follow from the assumptions in sections 3 and 4 of the [2D model specification](models/shallow-water-2d.md). They persist under grid refinement.

| ID | Assumption or limitation | Consequence for the user | Status |
|---|---|---|---|
| P-1 | Hydrostatic pressure, except in water covered by the optional [enrichment](models/second-order.md) | Nonhydrostatic pressure over the crest of a weir, levee or spillway can bias the stage-discharge relationship. The model cannot represent an undular hydraulic jump. | Expected |
| P-2 | Depth-uniform velocity and no horizontal turbulence | Recirculation behind obstacles and currents in bends are qualitative. | Expected |
| P-3 | Moderate slopes | Neglected terms scale with the square of the slope. As a geometric guide, vertical depth and thickness normal to the bed differ by 0.5% at a 10% slope and 4.2% at a 30% slope. Hydraulic error has yet to be measured. | Expected (assumption) |
| P-4 | Fixed bed and time-independent Manning roughness | Roughness may vary by zone. A cited source does not establish local suitability. The model omits breach widening, bed erosion and the flattening of vegetation. | Expected |
| P-5 | One free-surface elevation per point | The model excludes pressurized flow under bridges or through culverts. With the optional staggered scheme, a declared [structure](models/staggered.md#7-structures) gives the discharge under a gate or a deck from an energy law with supplied coefficients. Water still has one level per cell, and long culverts stay excluded. | Expected |
| P-6 | Wave front over a dry bed | In Ritter's problem, the bed is flat, dry and frictionless and the upstream water is initially at rest. The model front advances at twice the upstream wave speed. With friction, front speed depends on the Manning coefficient near the front, where Manning's law itself breaks down. R0 reports measure numerical error against the model solution. They give no estimate of the discrepancy from a real front. | Expected |

## 2. Numerical scheme limitations

| ID | Limitation | Measurement or statement | Status |
|---|---|---|---|
| S-1 | **First-order wave and front smearing.** Error decreases slowly under grid refinement. | In flat-bed dam breaks with 200 to 800 cells, the observed order in the L1 norm ranged from 0.65 to 0.84 for depth and fell as low as 0.60 for discharge (`oracle-1d/journal.txt`). For a moving contact discontinuity in tangential velocity with nonzero numerical diffusion, the literature predicts an asymptotic order of 1/2 (`banks2008convergence`). | Measured on a prototype |
| S-2a | **A correct global volume can hide local errors.** | The [shoreline checks](../../validation/reports/gates/d1/shoreline/README.md) show late or missed arrivals near a thin front and substantial radial amplitude error after ten periods. Report the sampling interval and wetting criterion. | Measured on the first-order kernel |
| S-2 | **A thin film precedes the wetting front.** Each step can wet up to one additional cell in each direction to a minute depth. At a dry uphill face with a bed step at least as high as the upstream depth, reconstruction blocks transfer regardless of incoming velocity. The upstream depth can rise or another face can wet the cell. | In a dry-bed dam break with 800 cells over 10 m, the wetted edge reaches 9.95 m when the exact front is at 7.66 m. The 0.5 micrometre depth contour lags by 0.31 m, or 12% of the distance travelled (`oracle-1d/ritter.json`). Always display the depth threshold used to read inundation extent and arrival times. | Measured on a prototype |
| S-3 | **Unresolved bed roughness leads to excessive discharge.** A sawtooth bed with only a few cells per period is poorly resolved. | With a mean slope of 5%, a four-cell period and tooth heights of 0.5 and 2 times the water depth, discharge was respectively 1.63 to 1.64 and 7.3 to 7.5 times the value on a grid 16 times finer, depending on reconstruction. In the high-amplitude case, the selected reconstruction was still transient on the coarse grid (`depart-reconstruction/DEPARTAGE.md`, T6). | Measured on a prototype |
| S-4 | **Bed-slope force away from uniform depth on a plane.** The selected reconstruction gives the exact force for uniform depth on an inclined plane above the dry threshold with compatible traces. Open faces require the slope correction in section 6.2 of the [2D specification](models/shallow-water-2d.md). Where the bed departs from a plane over four cells, as at a break in slope or an extremum, slope limiting brings the method closer to hydrostatic reconstruction. Force error there is unquantified. | Two independent implementations gave exact uniform-flow velocity on a plane from `r = 0.05` to `r = 20`. Here `r` is the bed elevation change per cell divided by depth. In the same case the control reconstruction of Audusse et al. underestimated velocity by 5.1% at `r = 0.2`, 29.3% at `r = 1` and 77.6% at `r = 10` (`chen2017reconstruction`, `essais-du-fil-science/uniforme_frottement.txt`). The `r` diagnostic published with each run gives a rough indication of affected areas. | Measured on a prototype for a plane, expected elsewhere |
| S-5 | **Computed discharge varies in steady flow.** The exact fixed point for uniform flow on a plane does not extend to arbitrary steady flows. | For subcritical flow over a bump, maximum cell discharge deviation was 0.6% with 200 cells and 0.3% with 400. At a hydraulic jump, the local deviation reached 22% to 28% of discharge across the two grids (`depart-reconstruction/DEPARTAGE.md`, T5). The measurement concerns cell discharge, distinct from face flux. | Measured on a prototype |
| S-6 | **Hydraulic jump location** | With cell widths of 12.5 and 6.25 cm, the selected reconstruction placed the jump 2.6 to 2.8 cm too far downstream, compared with 1.1 to 1.2 cm for the control. Both errors were a fraction of a cell (T5). | Measured on a prototype |
| S-7 | **Surface reconstruction oscillations near a moving shoreline** | In a frictionless parabolic basin with wave-speed variant (b) and Lu's threshold, total variation of the free-surface elevation in the basin interior at times exceeded that of the Audusse control (15.2 m versus 12.7 m after one period). After five periods, the L1 depth error was about one sixth as large (a factor of 6.5, T8). See also the comment and reply under `xia2017srm`. | Measured on a prototype |
| S-8 | **Very shallow water.** Setting discharge to zero at and below the dry-depth threshold is a numerical convention. | Without a threshold and using dry-bed wave speeds, two of three reconstructions halted on nonzero discharge in a dry cell (T8, strictly dry variant). The [D1 sweep](../../validation/reports/gates/d1/cutoff/README.md) shows that the response depends strongly on the case and the ratio of threshold to reservoir depth. | Unscored engine experiment |
| S-9 | **Time step and boundary regimes.** The usual step with `0 < C < 1` leaves a margin. In real arithmetic, `C = 1` suffices for interior fluxes and only the boundaries admitted in sections 5.6 and 6 of the [2D specification](models/shallow-water-2d.md). | At the limit, a resting cell with four dry neighbours can drain completely. In binary64 the deficit relative to initial depth can reach a few units of roundoff (`relecture-fiches/resultats-2.txt`). Dry-bed waves at `2c` with that same step would yield a negative depth of one third of the initial depth in magnitude (`relecture-equations/RELECTURE.md`, D1c and D1d). | Demonstrated for interior HLL fluxes. Proposed boundary proof checked numerically. |
| S-10 | **No fully discrete entropy inequality** | Section 2.2 of `audusse2004hydrostatic` gives a counterexample for hydrostatic reconstruction. The authors saw no instability in their tests. This observation gives no guarantee for all states or for the chosen reconstruction. | Expected |
| S-11 | **Uniform grid.** Boundaries are stair-stepped. Depending on the terrain data, a wall, levee or ditch narrower than a cell can affect its elevation while losing its shape and width. | Unmeasured | Expected |
| S-12 | **Symmetry up to roundoff** | In the cases tested, swapping x and y gave the transposed solution with differences of order 1e-15 (`essais-du-fil-science/controle-note-provisoire.txt`, `controle_fiche2d.json`). Bitwise equality and a general error bound remain unproven. | Measured on a prototype |
| S-13 | **Open boundaries.** The outgoing invariant assumes two active subcritical states and smooth flow. Supercritical inflow requires two inward supercritical states and a complete trace. A regime incompatible with prescribed data stops the calculation. | At free outflow the solver copies the interior state. It records the first approximate use and counts backflow as inflow in the [boundary balance](../guides/cli.md#record-a-hydraulic-verification-trace). This cannot supply independent upstream data during a reversal. Effects on transients and the stability of the slope correction away from equilibrium remain to be measured. | Expected, with counterexamples retained below |
| S-14 | **Sampling times change the numerical step sequence.** The application clips steps to the next absolute output time. A finer recording period can change the fields even when all other inputs agree. | Keep the [output period](../contracts/resume.md) fixed for restart and reproducibility comparisons. Full verification traces record every accepted step. M01 retains window endpoints only, imposing a stop every ten seconds. | Expected |
| S-15 | **Worker count is an allocation.** A synchronized pool can spend longer coordinating short tasks than a single worker spends advancing the grid. | The [CPU worker checks](../../validation/reports/gates/d1/threads/README.md) isolate integration on one dense grid. Compare end-to-end times on the target machine. Same-build bitwise checks give no cross-platform or GPU guarantee. | Expected |
| S-16 | **Accelerator precision depends on the arithmetic path.** Single-precision transport failed five comparisons. Vulkan double precision and the CUDA build allowing multiply-add contraction missed the planar basin. | [Device trial](../../validation/reports/gates/d5/transport.md). The [resident binary64 build](../../validation/reports/gates/d5/driver.md) with contraction disabled passed the frozen matrix on one GPU. The [archive checks](../../validation/reports/gates/d5/execution.md) cover a dry-bed release and a gorge. Other devices, compilers and larger domains remain unverified. | Open |
| S-17 | **River sides are one-dimensional closures.** An inlet has one level across its segment, no tangential velocity and no momentum data. A normal-depth outlet holds only where the flow is close to uniform. A level outside its reach has no effect. A supercritical river enters at the critical depth. Below a Froude number of 0.01, cells beside an inlet or normal-depth outlet carry too little discharge. | In a prismatic channel, computed backwater and drawdown stayed within 1 cm of the gradually varied flow equation for depths of 1 to 2.5 m ([tests](../../crates/hydroflow-engine/tests/rivers.rs)). At a Froude number of 2 the first cell held 2.455 m instead of 2 m. At 0.003 the discharge of the cells beside the sides was 34 to 38% low, with the right volume through them ([section 6.3](models/shallow-water-2d.md#63-rivers)). In 1,200 random channels with changing levels, volumes in and out differed from those at steps 60 times shorter by 0.14% at the median and 1.1% at the 90th percentile at second order, and by 2% and 14% at first order, whose damping depends on the step. The first time of a warning can also be too early at second order, because the second stage sees the whole step: 0 s instead of 68.6 s in one case. A level that is exactly at the threshold at the start of a step also gives one. Astra (GPT-6.3) reviewed these conditions five times and accepted them as an experimental option. Bends, separate channels in one segment and measured rivers remain untested. | Measured on synthetic channels |
| S-18 | **First-order lakes can stir.** From a ripple of 1e-9 m, a lake at first order can start to move beside `level` over an uneven bed, or beside dry ground even between walls. | On 299 random lakes of 4 to 11 cells by 1 to 6 between prescribed levels, after 2,000 steps, 13 moved by more than 1 mm, 14 by less and 11 stopped outside their regime. The one-sided slope correction of section 6.2 causes this, and `river_level` avoids it. Between walls with dry banks, 8 of 299 moved by more than 1 mm, by up to 0.24 m, and 7 by less. This case comes from the interior scheme. Second order stayed at rest in both, over 6,000 steps beside the levels. A lake is no equilibrium beside `outflow`, which has no level to return to. Most of these drained or stirred at both orders. | Open |
| S-19 | **First-order films can still gain some energy beside steps.** Until 31 December 2026 they ran away, and waves below banks could grow and last for ever. Steps too long for the push of a slope or for waves on long cells, the push of a bank on water in a hollow and banks that sent waves back without loss were the causes. Four rules reduce all this ([sections 5.4 and 5.6](models/shallow-water-2d.md#54-bed-slope-force-and-update)). Without friction, water beside a wall or a river still feels the slope of its cell and can gain energy from it for ever. Do not use the first order there without friction. The rules also delay fronts on dry ground on coarse grids. | On 3,954 random grids of 1 to 8 cells by 1 to 4 at rest between walls, with relief up to 10 m and no friction, 1,236 passed the speed that depth and relief allow in 300 steps, by up to 157 times. Now 8 do, by up to 1.3 times. The energy grew by up to 56,630 times. It now grows by more than 1% in 135 grids and by up to 1.7 times. On 1,982 grids with pools at rest below films, the pools reached 468 m/s and now 0.15 m/s, against 0.026 at second order. With a river level at the foot of a bed step of 1 m, films without friction reached 952 m/s and still reach 11 m/s. At a level of 1 cm they keep moving and draw water in, 289 m³ in 20,000 s for 1 m³ at the start. With a Manning coefficient of 0.01 they stay below 0.13 m/s. With friction, above rivers whose level moves for 5 minutes, 416 random banks in 1,500 still drew in more than 1% of their volume over the last tenth of 5,000 s, by up to 50 times it. Now 4 do, by up to 3.3%. The cells were 10 m along the slope and 10 m, 40 m or 10 km across. Of 450 banks about 20 cm high, 376 did after 20,000 s and none does now. The Malpasset front arrives later by 25 s on average on cells of 40 m and by 7 s at 20 m. Thin sheets on steep wavy slopes become too deep on coarse cells. An independent review ran 175 of them with friction, on slopes of 2 to 20%. The steady volume was wrong by more than 10% in 39, against 29 before, and by up to 31%, against 22%. On cells 4 times smaller, 90% of them stayed within 4% of the former scheme. Even slopes do not change. The CUDA target lacks these rules and refuses beds that are not flat. | Measured on synthetic grids and at Malpasset |
| S-20 | **The optional staggered scheme is experimental.** Its accuracy falls to first order at extremes, jumps and shores. Water passes an abrupt step of the ground with too much head unless it is declared as a structure. A free side imposes nothing on subcritical outflow and lets no water in. Energy may rise for one step in violent flow. It refuses most side conditions. [Structures](models/staggered.md#7-structures) must be declared. Their coefficients are data, only the speed along the jet passes an oblique line, and jets above and below a deck mix. Between two structures one cell apart the widening loss counts in full, so that they may hold back too much water. Structures are compared with the upstream level of nine small laboratory weirs only. | Over a plate with vertical faces the level is 6.5% high, whatever the cells. On two of 1,200 random closed grounds energy rises for one step, by 1.3e-6 and 0.32%, above the 1e-12 limit of the trial. With closed random grounds and structures, the first step from rest on thin films raises energy by up to about 1%, with or without structures, and a later step by up to 6e-4; energy never exceeds the larger of the first two states. Two basins joined by openings still differ by 6.43 and 6.38 mm after 5,000 s, for a limit of 5 mm, and by 7.24 mm without openings. On the measured weirs the median error is 3.9% of the head in free flow and 4.4% drowned on cells of 2 cm, 5.04% and 5.6% on 1 cm for a free limit of 5%, and three weirs with a ramp exceed the 10% limit, by up to 3.5 points. At the usual 0.9 of the largest step, a linear analysis finds short waves growing by up to 18% per step at Froude 3; the trials did not show it. On the Córdoba flume the dam breaks meet the criterion fixed beforehand, but two of eight steady flows do not. Five registered cases with their own reference miss a first-order threshold or step limit, for reasons given in the [sheet](models/staggered.md#registered-cases): uniform flow beside a level, decay between free sides with its invariant, and a planar basin with its invariant, which needs more steps than registered. | Open |
| S-21 | **A grid divided in places is less accurate where the cells change size.** A study chooses it with [fine zones](../contracts/fine-zones.md), for the [staggered scheme](models/staggered.md#8-grid-divided-in-places) only. **Main limit: declared structures are refused with a zone**, even far from it. Each run repeats what follows in its report. Each of the two faces towards a large cell has an error that does not shrink with the cells. | In the prototype a front on wet ground crossing the divided zone has 1.25 times the error of the undivided grid, for a limit of 1.1, and a uniform flow on an oblique slope is 1.13% off in speed, for 1%. Neither trial was repeated in the engine. Stability across a change of size is observed on small perturbations of a uniform current only, never proven. A first trial of it failed and its measure was changed afterwards; a second, fixed beforehand, holds in 45 cases. Open sides along cells of different sizes were checked for water, rest, mirrored runs and one uniform current, not against a reference flow. The discharge of a section that meets a divided cell comes from cell means: even from side to side it is exact only if the discharge does not vary along the flow inside the cell, and a CSV read on its own does not carry the notice. | Open |
| S-22 | **An exported map cannot be imported as terrain.** The GeoTIFF files of `export hazard` carry the GDAL metadata tag 42112, and the [terrain import](../contracts/terrain.md) refuses a file with that tag. | `import-terrain` and `zone-ground` stop with a message on the GDAL metadata. Write the raster again without its metadata in another program first. No round trip is tested. | Measured |

## 3. Open questions

| Topic | What remains unknown | When |
|---|---|---|
| Positivity, stability and symmetry of the 2D engine | [Wet-bed](../../validation/reports/gates/d1/wet-bed/README.md) and [shoreline](../../validation/reports/gates/d1/shoreline/README.md) checks cover specific beds, releases and basins. Stability and symmetry for arbitrary states remain unproven. | D1 reference checks |
| Difference between single and double precision | Preprint `rehman2026lisflood83` (section 4.3, table 7) compares LISFLOOD-FP 8.3 FV1 on single-precision CUDA and CPU for the Alzette. Across 24 hourly outputs and cells exceeding 1 cm of water in at least one run, it reports 99.3% identical depths and a maximum difference of 5 mm. This protocol does not qualify HydroFlow. | Bounded trial before D5 (O9) |
| Second order and local enrichment | Optional and [experimental](models/second-order.md). Not requalified against the registered thresholds, and [Malpasset](local-enrichment.md#malpasset) cannot separate the models. No positivity proof at the full Courant number: a step that would drain a cell is halved. | Requalification before any change of default |
| Benefit of a second-order scheme | The [wet-bed trial](../../validation/reports/gates/d1/order/README.md) reduced smooth errors but missed both strip timing criteria. Fronts, shocks and improvement against laboratory water levels remain unverified. | [O8 decision](../architecture/adr/0014-second-order.md) |
| Real terrain at the native data resolution | S-3 and S-4 depend on terrain roughness at cell scale. | D2 first real-terrain run with a map of `r` |
| Sensitivity to the dry-depth threshold | The default is a convention. | [D1 results](../../validation/reports/gates/d1/cutoff/summary.json), external confirmation open |

## 4. Recorded failures

Retain every significant failure here with its supporting report.

| Date | Subject | Failure | Follow-up |
|---|---|---|---|
| 29 December 2026 | Candidate reconstruction by Chen and Noelle | For a thin sheet of water on a 21% slope, error increased with refinement from 50 to 400 cells before falling at 800 (T3). | Candidate rejected. Results retained in `depart-reconstruction/`. |
| 29 December 2026 | First third-party reference code qualification | Neither the authors' published table nor their reference files could be reproduced within the tolerances fixed before execution. | [Decision 0011](../architecture/adr/0011-code-tiers-oracle.md) and [qualification report](../../validation/reports/gates/r0/code-tiers/serghei/RAPPORT-QUALIFICATION.md) |
| 29 December 2026 | Prescribed stage with trace-only checks | Applying an external stage at supercritical outflow drained more water than was available in the default time step. | [Second review](../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt) and [rerun](../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json). Reject the data before stepping. |
| 29 December 2026 | Uniform flow with Manning friction (A09) | The upstream cell lost its bed-slope force. Restoring it without checking the free surface disturbed a lake at rest. | [Slope tests](../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json). The [D1 boundary tests](../../validation/reports/gates/d1/boundaries/README.md) check the limited correction on A09 in both orientations. |

The science workstream (Claude Fable) wrote the initial document. Codex (GPT-6) reviewed it twice on 29 December 2026 and then revised it. A second provider was unavailable for the revision (V4). The independent checks below cover the pre-engine comparisons. No hydraulic engineer has reviewed this document.

### D1. No steady stage score for Córdoba

The [eight registered experiments](../../validation/reports/gates/d1/evidence/steady.md)
ended without an eligible observation. In the first seven, none of 1,400
windows satisfied the joint depth and discharge change criterion. The
smallest observed maximum of the two relative changes was 9.82e-10
against a strict 1e-10 limit. The largest relative volume residual was
about 1.29e-12. Volume conservation does not imply stationarity.
The histories cannot uniquely explain the remaining changes.

In experiment 8 the prescribed stage gave a face Froude number above
one while the adjacent interior was still subcritical. The solver
stopped at 3.95 s because the prescribed-stage regime was invalid.
Keep the [execution error](../../validation/reports/gates/d1/evidence/etendu.json).
There is no aggregate result, no verdict against 0.2 mm and no basis
for a claim about jump position, front timing or peak depth. The
[transient data review](../../validation/reports/gates/d1/evidence/scope.md)
leaves an experimental check of a moving front open.

## 5. Limits of the pre-engine comparisons

The [independent reviews and signed margins](../../validation/reports/gates/r0/freeze/README.md)
record 12 negative margins against the external comparator on 28 error metrics.
These are prototype comparisons. TELEMAC integrates on triangles. Matching the
observation squares leaves different numerical fluxes, boundary closures,
initial projections and time steps.

- On the bump, the subcritical discharge and all three transcritical metrics
  exceed their ceilings. The frictional jump test now measures maintenance of
  a known profile. Starting at rest broke the inflow assumption.
- The one-period basin misses depth and y discharge. At ten periods the radial
  amplitude fails. A fixed displaced disk could pass the planar radius test.
  Recover the trajectory before drawing a conclusion about phase.
- All five thin-film depth errors exceed their ceilings. They measure a
  numerical limitation on a steep bed, outside the moderate-slope assumption.
- The Córdoba observations support a steady comparison upstream of a jump.
  Calibration alone cannot establish total uncertainty or qualify the location
  of the jump, a transient front or an engineering prediction.

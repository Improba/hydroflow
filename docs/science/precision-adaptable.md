# Choosing study accuracy and simulating waves

Research note for the R0 gate, 29 December 2026. It informs Q12, Q13 and CAP-6 in
the [product reference](../PRODUCT.md). Feature statuses remain unchanged.

## 1. Recommendation for the gate

**Keep 2D Saint-Venant for D1 and retain the phase order.** For a dam-break wave
far from the structure, check the front, arrival time and maximum depth. For swell,
also ask how far or how long the wave will travel. In the [phase experiment](../../validation/reports/gates/r0/dispersion.json),
the same wave meets the requested accuracy with 2D physics on the shorter path and
misses it on the longer one. Even an exact solution of the 2D equations would leave this discrepancy.

**Q12. A mathematical route exists for smooth waves.** We can enrich the vertical
representation of a single flow and bound a specific error in the linear case.
Whether one family also covers a floodplain with a moving shoreline, a tidal bore
and an overturning wave remains open. Keep F-ADP-001 under consideration and
unscheduled. A non-hydrostatic multilayer model remains the leading candidate for
local hydraulics. The [column test](../../validation/reports/gates/r0/column-limit/README.md) shows exactly which shear and pressure terms are lost in a depth average. The potential hierarchy in section 3 supplies an analytical benchmark.

**Q13. Each kind of wave needs its own evidence.** D1 covers long waves. At entry
to D4a, compare models using phase, amplitude and flume measurements. At entry to
D4b, limit the research to one wall-impact case if that case is retained. The
[D4a](../plans/d4a.md) and [D4b](../plans/d4b.md) plans make no commitments yet to
the additional wave features. Section 5 lists candidates.

## 2. What a single model could mean

Specify what changes when the engineer asks for greater accuracy.

| Approach | Rationale | Outstanding issue |
|---|---|---|
| Refine horizontal space and time with the same equations | Testable once D1 results exist on several grids. | A converged calculation still makes the pressure and velocity profile assumptions in the [2D specification](models/shallow-water-2d.md). |
| Enrich a velocity potential in the vertical direction | Nested spaces form a natural hierarchy with an approximation theory for regular waves. | A potential assumes irrotational flow. Adding coefficients cannot embed a rotational 2D field in that space. |
| Solve for velocities in multiple layers and for non-hydrostatic pressure | Represents both shear and dispersion. Candidate for D4a. | Requires boundary profiles and a pressure solve. Even one non-hydrostatic layer can be dispersive. Returning to 2D requires an explicit hydrostatic closure. |
| Track water volume in 3D cells | A volume fraction can describe an overturning sheet. | Valley-scale cost and local load accuracy remain unknown. General-purpose CFD is out of scope. |

**Literature.** The last three options answer different questions. See [local models](local-models.md)
for equations and alternatives and the [multiscale review](couplages-etat-de-l-art.md)
for context. These studies clarify the obstacles to unification. They establish no
claim of novelty for HydroFlow.

- [Bonaventura et al.](https://arxiv.org/pdf/1707.04647) vary the layer count locally
  within a hydrostatic framework. This leaves the required dispersion unproven.
  [Kowalski and Torrilhon](https://arxiv.org/pdf/1801.00046) show in figures 2 and 3
  that some moment truncations lose hyperbolicity over part of the state space.
  Check for real characteristic speeds and a complete modal basis with the chosen closure.
- [Perotto, section 3](https://www.numdam.org/article/M2AN_2006__40_3_469_0.pdf)
  uses an adjoint problem to measure how a perturbation affects a user-selected output.
  The example switches the nonlinear convective term in Saint-Venant on or off.
  Even the fine reference is a reduced model.
- [Firdaus and Behrens, preprint](https://arxiv.org/html/2606.27562v1) apply a
  pressure correction locally in a depth-averaged model, using depth and velocity
  indicators. This spatial selection gives no bound on a user's requested arrival time.
- [Popinet's multilayer formulation](https://www.sciencedirect.com/science/article/pii/S0021999120303831)
  separates hydrostatic and non-hydrostatic steps. Convergence of predicted impact
  loads for this project remains to be demonstrated.

The first three points rely on passages read in the papers. Only excerpts of the
last publication were accessible during this review.

### Two obstacles that refinement alone cannot overcome

**Information loss during transfer.** In a water column of depth `H`, define
`s = z/H` from the bed. The profiles `u = U` and `u = U + a(2s−1)` have the same
discharge per unit width `HU`. Integrating their squared velocities gives different
advective momentum fluxes per unit density and width, `HU²` and `H(U² + a²/3)`.
Averaging across a 1D section loses similar information. A volume-conserving
transfer can therefore give incorrect loads. This algebraic counterexample holds
before any discretisation.

**Water geometry.** A column described by bed and surface elevations contains
one water-filled vertical interval. A column cutting through a sheet above an air
pocket with water below it needs two. Adding contiguous layers within the first
interval cannot represent the jet shape. Averaged quantities might still be studied
with a separately validated dissipation closure. Neither objection establishes
impossibility for all 3D formulations.

## 3. Wave dispersion experiment

**Testable question.** Given a wavelength and a time horizon, can we choose the
degree of a vertical approximation without consulting the exact solution and then
verify that it meets the phase requirement? Measure crest displacement in accumulated
phase cycles without reducing it modulo one cycle. The reference is a monochromatic
linear gravity wave in incompressible, inviscid, irrotational water, initially at rest,
over a fixed horizontal bed, with no surface tension. Horizontal space and time are continuous.

### Reference and derivation

Let `x = kH > 0`, where `k = 2π/λ`, and `D = ω² H/g`. For a sinusoidal horizontal
mode, Laplace's equation for the potential becomes `f'' = x² f` in the vertical
coordinate `s`. Impermeability imposes `f'(0) = 0`. With `f(1) = 1`, the linear
surface conditions `∂t η = ∂z φ` and `∂t φ = −gη` yield `D = f'(1)`.
Hence `f(s) = cosh(xs)/cosh(x)` and `D = x tanh(x)`.

[Nemoto and Iguchi, sections 1 and 2](https://arxiv.org/pdf/1705.08872) give the
corresponding phase speed and the Padé approximation obtained with even powers in
the Isobe-Kakinuma model. [Iguchi's theorem 2.5](https://arxiv.org/pdf/1803.09236)
also bounds a nonlinear error in shallow water under regularity and strictly positive
depth assumptions over a specified time interval. The constant in this asymptotic
estimate supplies no operational tolerance.

**Bounds derived for this experiment.** Define
`E(v) = ∫₀¹ [(v')² + x²v²] ds` with `v(1) = 1`.

1. With no constraint at the bed, the minimum is `E(f) = f'(1) = D`.
2. With the additional constraint `v(0) = 0`, the minimiser is
   `w(s) = sinh(xs)/sinh(x)` and the minimum is `w'(1) = x coth(x) = x²/D`.
   This second problem is a mathematical auxiliary. The physical bed condition
   remains the one from the first problem.
3. For each candidate `v`, integration by parts gives `E(v) = [v v']₀¹`.
   For an admissible variation `r` vanishing at the surface, the cross term
   vanishes because `v'' = x²v` and `[r v']₀¹ = 0`. Thus `E(v+r) = E(v)+E(r)`.
4. Let `Uₙ` be the minimum over even powers from 0 to `2n` and `Vₙ` the minimum
   over odd powers from 1 to `2n+1`. Restricting the spaces can only increase
   the minima. With `Lₙ = x²/Vₙ` this gives `Lₙ ≤ D ≤ Uₙ`. The intervals are
   nested because the spaces are nested. The truncated and normalised cosh and
   sinh series and their derivatives converge on this column for each fixed `x`.

At level zero, `U₀ = x²` gives Saint-Venant and `L₀ = x²/(1+x²/3)` gives linearised
Serre-Green-Naghdi dispersion. This correspondence concerns frequencies.
For small `x`, `√(U₀/D)−1 = x²/6 + O(x⁴)`. Even a small bias accumulates.

### Protocol, results and independent checks

Over `M` reference periods, the upper model's error and bound are

```text
eₙ = M (√(Uₙ/D) − 1)     Bₙ = M (√(Uₙ/Lₙ) − 1)     0 ≤ eₙ ≤ Bₙ
```

The selection uses `M` as a test parameter without computing the exact period.
For a fixed horizon `T` in seconds use `T √(g/H) (√Uₙ−√Lₙ)/(2π)` instead.
The test requests one eighth of a cycle, meaning a crest located within one
eighth of a wavelength. This synthetic input exercises the decision rule and
carries no engineering significance.

- Set inputs before the run, `x ∈ {1/10, 1/4, 1, 3, 10, 30}`, `M ∈ {1, 20}` and
  `n = 0…4`. Take the first level satisfying `Uₙ ≤ Lₙ (1 + 1/(8M))²` or report
  that no level fits the budget.
- Reject the method if the interval misses the reference, widens, or accepts a
  phase outside the requirement. The faulty control forces both bounds to the
  hydrostatic value for `x = 1, M = 1`. The check must detect the false acceptance.
- In the [computed report](../../validation/reports/gates/r0/dispersion.json),
  compare `bound_turns` with `error_turns` and `certified` with `within_request`.
  The checks pass and reject the control. For `x = 1/4`, changing duration alone
  requires enrichment within this family. For the shortest wavelength and longest
  duration, even the highest level fails against the exact solution. The report
  records this refusal as `null`. In general, a bound exceeding the request alone
  would leave actual accuracy undecided.

**Recalculation without hydraulics software.** For each list of powers construct
`Aᵢⱼ = ij/(i+j−1) + x²/(i+j+1)`, setting the first term to zero when `ij = 0`.
Solve `A y = 1` with a vector of ones. The minimum is `1/Σyᵢ` because the coefficient
vector `y/Σyᵢ` minimises the quadratic form subject to a unit sum.
For the reference, set `a = 2x` and sum `exp(a)` through degree 300. The remainder
is positive and bounded above by `(a³⁰¹/301!)/(1−a/302)` by comparison with a
geometric series. Apply the increasing function `z ↦ x(z−1)/(z+1)` to both endpoints.
All decisions then use rational comparisons. Report decimals are rounded for readability.

During R0, replay the disposable program from the repository root.

```sh
HYDROFLOW_LOT=R-A2 python3 -I -B ../conception/essais/science/multi-echelle/dispersion.py |
  cmp - validation/reports/gates/r0/dispersion.json
```

After prototype cleanup, check the published fractions directly. Start each row at
`v = 0` and iterate `v ← x²/(2j−1+v)` for `j = r` down to 1. The fractions for
`r = 2n+1` and `r = 2n+2` must reproduce `upper` and `lower` respectively.
This second expression has been cross-checked on the finite test set.
The energy minima justify the bounds.

**Scope.** Polynomial degree differs from the layer count in another scheme.
Depth is constant throughout. The exact formula alone would suffice to propagate
this wave. The experiment tests whether vertical truncation error can be bounded.
It leaves refinement maps, amplitude, wave packet group velocity and HydroFlow
simulations unvalidated. Replacing `H` with local depth over a variable bed and
applying the formula cell by cell would require an additional conjecture.

### Can accuracy vary partway along a channel?

**Even one model can reflect waves at a purely numerical interface.**
The [second experiment](../../validation/reports/gates/r0/raccord-vertical.json)
keeps the same linear equations and depth throughout. Only the vertical approximation
order changes abruptly at zero. The physical solution in this infinite channel has no
reflection. This isolates interface error even with continuous horizontal resolution.

The table gives the percentage of incident energy flux reflected upstream for a wave
travelling from the left. The exact wavenumber sets the frequency parameter and differs
from the computed wavenumbers.

| Exact k × H | Level 0 to 3 | Level 1 to 3 | Level 2 to 3 |
|---:|---:|---:|---:|
| 1 | 0.442 | 0.0000017 | < 0.000001 |
| 3 | 5.694 | 0.0374 | 0.0000038 |
| 10 | 18.223 | 2.588 | 0.137 |

**Implications for unified physics.** For short waves, even accurate far-field phase
and conserved total energy can leave some energy travelling in the wrong direction.
Compare reflection against a uniform calculation before accepting a region.
Try enriching upstream or moving the interface and measure reflection again.
The table compares two half-channels. It leaves the effect of many small steps
unmeasured and the choice of non-hydrostatic closure for shear flows open.

**Reproduction.** Measure lengths in units of depth and use harmonic time dependence
exp(−iωt). Use even Legendre polynomials of degree 2j on [0,1] multiplied by √(4j+1).
This orthonormal basis spans the same space as in section 3. Set D = x tanh(x) on
both sides. At each level diagonalise the symmetric matrix

```text
Kᵢⱼ = ∫₀¹ pᵢ′ pⱼ′ ds − D pᵢ(1) pⱼ(1).
```

Vertical integration by parts with the surface condition gives a″ = μa for each
amplitude with eigenvalue μ. There is one negative eigenvalue per side because
the negative perturbation has rank one and the constant mode gives a negative
quadratic form. The kernel is trivial for D > 0 (test against the constant and
then the vector itself). Write the propagating mode with k = √(−μ) and keep all
decaying modes with rate √μ for positive eigenvalues.

- On the left, add the reflected mode and exponentials decaying towards −∞ to
  the unit incident mode exp(i k_left X). On the right keep only the outgoing
  mode and exponentials decaying towards +∞.
- At X = 0, match the potential traces in the larger space. Match their X
  derivatives projected onto the smaller space. Solve the resulting square complex system.
- For reflected and transmitted modal coefficients r and t, compute R = |r|² and
  T = (k_right / k_left) |t|². Flux is proportional to the imaginary part of the
  integral of the conjugate potential times its horizontal derivative. The common
  trace lies in the smaller space, so the interface conserves this flux.
  Evanescent modes vanish at infinity.

All 24 configurations satisfy R + T = 1 and energy reciprocity within 10⁻¹⁰.
Matching identical levels gives R below 10⁻²⁰. Increasing the received flux by 10%
in the level 0 to 3 interface equation at x = 1 leaves a tiny system residual but
misses the energy balance by 8.98%. This control requires checking both quantities.

### When can a study reduce vertical detail?

Treat the proposed sequence of changes as part of the accuracy question.
An engineer may approve a cheaper region only after seeing the affected
observable, error allowance and evidence for the entire sequence. Switching
between Plan and Relief never enters that sequence.

1. For a vertically partitioned velocity field, use overlap-weighted transfer.
   In the [layer study](../../validation/reports/gates/r0/layer-transfer/README.md)
   all 1,365 partition pairs conserve mass and both components of momentum.
   Only 364 preserve every velocity jump in the test. Check the full directional
   flux defect and account for any pressure change. Refuse an unsupported
   reduction. Adding layers later cannot reconstruct discarded shear.
2. Keep the error accumulated since the last trusted state. In the passive-shear
   fan, eight forced changes remove 255/256 of the shear energy. The second
   change already exceeds the example's cumulative allowance. The depth
   solution alone cannot reveal this failure.
3. For waves, check the relevant frequency band. In the [temporal switch
   study](../../validation/reports/gates/r0/wave-switch/README.md), dropping
   dispersion for half a hydrostatic period cancels the backward carrier
   at kH = 3 but leaves a backward packet at 16.61% of incident RMS amplitude.
   Test phase, gain and backward amplitude separately over the proposed schedule.

4. Test interface motion explicitly. The [moving-face experiment](../../validation/reports/gates/r0/moving-interface/README.md)
   uses a linear two-speed surrogate. In this example the magnitude of the
   reflected elevation triples when the interface approaches at half the
   incident wave speed. Check the flux relative to the moving face. A fixed-face
   law loses two thirds of the signed incident volume in the receding case,
   despite an exact momentum budget.

5. Check the work done by a moving interface and the admissible wave modes.
   In the [five-tone dispersive study](../../validation/reports/gates/r0/dispersive-interface/README.md)
   the receding interface at dimensionless speed 0.23 reflects only about
   six parts per million of the incident power, yet adds 73.6% through
   interface work. Two transmitted frequencies cannot propagate ahead
   of this interface under the exact linear dispersion relation.
   A reflection check alone would miss both problems.

These tests use different units and assumptions. None converts a local flux
loss into an arrival-time bound. Next use a finite incident packet, common
upstream forcing and a resolved pressure field. Compare against both a
uniform detailed calculation and an independent physical reference.
Keep the detailed representation wherever the requested output lacks a
defensible estimate. An engineering accuracy guarantee remains open.

## 4. Proposed CAP-6 experiment for the future 2D solver

**Define the requested error.** A usable request specifies a quantity `J`, its
region, time window, unit, absolute tolerance `ε` and reference. Mean depth over
a parcel during a time window and the first threshold crossing at a probe are
distinct targets. For each output form successive differences between results using

1. actual inputs and available inputs,
2. reference physics and the chosen closure,
3. reference boundary conditions and those transferred to a nested domain,
4. continuous equations and their space and time approximation,
5. the exactly solved discrete problem and the solution stopped at the chosen numerical tolerance.

For comparable outputs the signed differences telescope to the total discrepancy.
The sum of absolute values bounds it if every term is known or bounded. Attribution
depends on the order. Actual inputs and reference physics are often unknown.
Differences between bathymetry scenarios then express sensitivity. Unknown terms
must remain visible and preclude conclusions about total error. Refining the grid
while changing the terrain already mixes two terms.

### Quantitative target selected before solver results

**Proposed test.** On [A12, a smooth simple wave](../../validation/cases/a12-onde-simple/case.toml),
use the three specified resolutions and final time before shock formation.
Compare cell-averaged depths along the strip for every orientation and row.
Define `E₂ₙ` in metres as the L1 error norm on the fine grid divided by strip
length. Use analytical averages on that grid. Hide those averages when estimating
the error and set

```text
dₙ = mean of |hₙ − Pₙ h₂ₙ|        Pₙ = average over pairs of fine cells
η₂ₙ = dₙ / (2ᵖ − 1)               p = 1 from the proposed scheme
```

If the leading error term is a common smooth function times grid spacing raised
to power `p`, differencing cancels the exact field and leaves this factor.
This asymptotic assumption needs testing and is sensitive to projection cancellation.
Keep both grid pairs and report each direction separately.

**CAP-6 proposal limited to this check.** Require `E₂ₙ/2 ≤ η₂ₙ ≤ 2 E₂ₙ` for each
pair. At first order a factor of two corresponds to the expected error change
over one resolution step. R-SYN selected this research target in
[product section 1.5](../PRODUCT.md) independently of corpus thresholds.
With an experimental envelope `2η₂ₙ`, count false acceptances (`2η₂ₙ ≤ ε < E₂ₙ`),
false rejections and abstentions. Publish the pairs `(2η₂ₙ, E₂ₙ)` for any `ε`.
Target zero false acceptances on these pairs and reject a method that always
abstains. If the exact error is zero, report absolute differences and test the
invariant separately. This check cannot qualify point probes, real cases or the
placement of refinement regions.

**Negative control.** Add the same constant depth bias to both solutions in a pair.
Their difference stays fixed while the true error can become arbitrarily large.
A discretisation estimator alone must fail as a total error estimator. Inflating
its margin cannot extend it to other error sources.

### D1 observations

The [paired study](../../validation/reports/gates/d1/evidence/adaptive.md)
met the smooth-wave target on both grid pairs along both axes. With a
shared one-metre depth bias the estimate still accepted all four pairs
at 2 mm. The analytical reference rejected all four. This is a concrete
reason to test physical model error separately, including the recovery
of the depth-averaged limit as vertical detail changes. These results
do not qualify automatic refinement or a single model for every regime.

### Fronts, shorelines and shocks

Moving a depth jump of size `a` by `δ` gives a cross-sectional L1 error of `|aδ|`
and a maximum error of `|a|` for any nonzero displacement. A probe between the two
positions can therefore miss the full jump. Even on a smooth curve, turning a
depth error into a timing error by dividing by the slope requires an isolated
crossing and a slope bounded away from zero.
[An analysis of one-dimensional hyperbolic systems](https://arxiv.org/pdf/2305.01340)
gives estimates under stability assumptions, including discontinuities. Remark 3.5
notes inaccessible constants. This yields no guarantee for 2D with bed topography,
friction and dry regions.

On A05 assess shock position and integrated error separately. On A06 the edge of
Ritter's rarefaction reaches zero depth continuously. This dry front differs from
Stoker's wet-bed shock. Distinguish theoretical front position from first crossing
of a positive depth threshold, compared at the same threshold on the exact solution.
Publish sensitivity to the threshold and output interval. Claiming guaranteed accuracy
near a shock or drying front on the strength of the smooth test fails the protocol.

### Testing proposed refinement regions

In D3, if F-2D-006 nesting is retained, compare a uniform coarse run, a proposed
nested region and a uniform fine run for the same question and terrain. Keep the
analytical solution when available. Otherwise the difference from the fine run
measures agreement only. Mark regions affecting the output, including upstream
wave paths. Show the map, rationale, estimated cost and assumptions before rerunning.
Let the engineer accept, move or reject regions. Replay the approved map.

Compare output error, peak memory and total runtime including estimation.
Move the interface farther away and repeat. Compare transferred volumes, momentum
fluxes and the reflected wave. Test a downstream obstacle reflecting a wave upstream.
If the reflection affects the output and is missing from the parent, one-way nesting
is inadequate even with a closed balance. The [reach characteristic condition](models/saint-venant-1d.md)
applies to a hyperbolic interface. It cannot guarantee independence of an elliptic
pressure solve. The test fails if nesting misses an accuracy request met by the
fine run or offers no cost benefit for comparable quality. Keep uniform computation
for that case. Two-way coupling and silent changes of physics remain excluded.

## 5. Wave cases for the gates

These proposals separate verification against known solutions from physical
validation against measurements. No external data were imported. For each
benchmark check files, rights, geometry, incident signal, uncertainty and
synchronisation. Pin the selected data checksums in the manifest and preregister
metrics and thresholds under the [protocol](protocol.md). Published figures alone
are insufficient.

| Feature and phase | Candidate experiment | What could invalidate the interpretation |
|---|---|---|
| F-2D-008, D1 | After A05 and A06, try Córdoba transient dam break 1 with an open downstream boundary, [paper table 3](https://www.nature.com/articles/s41597-024-03135-0) and [ROLLER dataset](https://zenodo.org/records/10581318). Compare front trajectory, arrival and peak at observed locations, separating the high-curvature region. | M01 in the [matrix](validation.md) covers a stationary hydraulic jump. It cannot establish transient propagation. If the transient record is missing or insufficient, measured evidence remains outstanding. Keep failures. The [present Reyran](../data/malpasset.md) does not reconstruct the historical bed. |
| F-LOC-006, D4a, swell | Start with phase over a flat bed. Then compare regular wave WC1 over the [Aalborg](https://zenodo.org/records/15049542) bar using the experimental portion. Measure inter-probe phase, attenuation and transmitted harmonics. | Accurate peak depth can conceal phase error. CFD output in the same dataset cannot substitute for measurements. |
| F-LOC-006, D4a, impulse | Check the [impulse wave train dataset](https://zenodo.org/records/3444029) for distinct probes before run-up. Prescribe a documented incident wave, reserving downstream probes for envelope arrival and crest heights. | Initial elevation alone does not determine propagation direction. Specify compatible velocity or potential too. Exclude the dataset if incident forcing and independent observations cannot be separated. |
| F-LOC-008, D4a | Reproduce the principle of a [surge from rapid channel closure](https://staff.civil.uq.edu.au/h.chanson/reprints/Leng_Chanson_ejmbf_2017.pdf). Compare front speed, first crest and period of trailing oscillations in the undular regime. | Open files remain to be identified. A stationary hydraulic jump cannot verify this travelling wave train. Oscillations must persist with converging phase under refinement and match measurements. |
| F-LOC-007, D4b | Single impact candidate, [WALOWA vertical wall forces and pressures](https://zenodo.org/records/2843140). Choose a repeatable event and compare arrival, measured resultant normal force and its time integral over a fixed window. | Compare peaks only with documented bandwidth. Check sand profile stability before and after the test. Exclude this fixed-bed case if profile changes dominate. One pressure reading cannot determine total force. |

Records for Córdoba, Aalborg and the impulse trains were located through primary
source excerpts. The surge paper and WALOWA record were consulted directly.
None of these candidates is qualified here.

**Remaining choices.** In D4a compare the multilayer approach with a depth-averaged
Serre-Green-Naghdi formulation at the same wavelengths, accuracy and duration.
Vary vertical resolution, horizontal spacing, time step and pressure tolerance
separately. Measure dispersion after discretisation, boundary reflections and full
cost. If the 2D parent has already dissipated the incident wave, supply independent
conditions to the local trial or declare the data insufficient. The bed stays fixed.
Generating a wave from a landslide would require a moving source and its work on the
water, outside scope.

In D4b a local volume-fraction calculation with projection is the first candidate
for an overturning sheet. Agreement on impulse leaves both peak load and breaking
shape unproven. Validating shape also requires synchronised observations of the
surface in space and time. If compression of trapped air controls the load, revisit
the incompressibility assumptions. Keep the case at research status and avoid
generalising to other structures.

**Verification.** A Codex GPT-6 agent produced the note and experiment on 29 December
2026. Programmatic algebra checks and comparisons with the cited publications were
performed. The analytical reference is independent of the energy minima. Both
calculations share an author. Another model (GPT-6.2 Astra, second provider unavailable)
cross-checked all 120 fractions, decisions and 12 level selections. It reproduced
the first two reflections at x = 3 within 10⁻¹⁴ using even monomials and eliminating
modal amplitudes. The experiments establish no solver validation, measured speedup
or post-shock guarantee.

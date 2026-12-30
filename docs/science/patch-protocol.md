# Fixed vertical patch, prospective verification protocol

Freeze this text, the independent reference, scorer and control outputs before writing the candidate. The U3 baseline is `48bc3ade3d5cada8b282c04947db51ec729f62fd`. The D1 oracle uses the same engine at `79be39a1f524ee76336fbf45841c0ce94f101b96`. Record digests in the verification report. This is a proposed synthetic decision experiment. No U4 result exists. The claim concerns a fixed patch, one prescribed packet, and the saved samples below. The two-day cap includes failed attempts. A missing comparison or an unverified observable is inconclusive.

## Inputs and analytical replay

Use SI values `H=g=ρ=1`, width 1 m, slip bed, atmospheric surface, inviscid linear motion, zero prescribed shear, no forcing. The bed is at `z=-1`. Define a real, right-going packet on a 128 m period. For integers `j=16..44`, set `k=2πj/128`, `k0=2π·30/128`, `a_j=exp(-0.5*((k-k0)/0.22)^2)`, `ω=sqrt(k*tanh(k))`. Normalize the positive weights to sum to `A=0.001 m`. Sum `a_j cos(k(x-12)-ωt)` for elevation `e(x,t)`. Multiply each term by `ω/k` for discharge `q`, and by `ρg/cosh(k)` for gauge bed-pressure perturbation `p`. The finite sum is the oracle at every requested time, without time marching or a numerical interface. The packet has zero mean. Verify each component against the U2 zero-shear dispersion and pressure identities to `1e-10` in U2 units.

* Outgoing experiment O uses the full period on `[0,128)`, through `t=116 s`. There is no physical reflector. Compare with the periodic sum, including tails.
* Return experiment W uses `[0,64]` with two rigid slip end walls through `t=224 s`. Use the same sum plus its image at `-x` for elevation and pressure, and subtract its image for discharge. This imposes zero wall discharge at both ends. The image includes the return and any incident tails. Verify wall discharge and pressure gradient, and the zero spatial means of elevation on both domains, to `1e-10` of their natural wave scales.
* Initialize all configurations from the analytical elevation and discharge cell averages at `t=0`. Supply the same prescribed shear and derive all auxiliary data through their declared initialization. For reference cell averages multiply each component by `sinc(k Δx/2)` with `sinc(v)=sin(v)/v`. Use binary64, `Δx=1/16 m`, `Δt=1/32 s`, fixed, and save every `1/8 s` including both endpoints. Probes U and D are means of the two cell averages immediately adjacent to `x=20,52 m`. Apply that same observation operator to reference elevation, discharge and pressure. Archive every cell's `η,Qx,Qy` at saved times for independent directional analysis. Stream intermediate budget reductions to limit storage.
* In O and W run uniform coarse order 2, uniform U3 order 4, and coarse order 2 with order 4 in `[26,46)` or `[30,50)` m. All region edges coincide with faces. Keep the two placements separate. No input, control threshold, control setting or output cadence depends on candidate results. The U3 shear-free tables do not establish that order 4 can propagate a packet for 224 s. The coarse sections can consume the phase budget on both traversals. Both risks are intentional.

## Observations and gates

Offline only, split the saved real elevation into right/left components by a spatial Fourier transform of the complete instantaneous elevation and discharge on the 128 m period. Extend W with even elevation and odd discharge. For each nonzero signed wavenumber use `(η̂ ± Q̂/c)/2`, `c=sqrt(g*tanh(abs(k)*H)/abs(k))`, and inverse transform. Drop the zero component only for this split. Report its value separately. Use the same cell data, extension and probe averaging for the reference and candidate. This is the independent still-water characteristic decomposition. It does not impose a boundary condition on a run. Evaluate all split modes, including out-of-band scattering. Report raw fields alongside the split.

| Run and passage | Direction | Probe | Inclusive time window (s) |
|---|---|---|---|
| O and W, incident | right | U | 0..42 |
| O and W, transmitted | right | D | 46..112 |
| W, reflected at wall, before patch on return | left | D | 96..166 |
| W, transmitted back across patch | left | U | 155..224 |

For each row use the corresponding directional reference and measured elevation series. Require reference absolute peak ≥ `0.2 A` in every passage before candidate work. Require peak absolute amplitude ratio within `[0.90,1.10]`, and relative L2 history error ≤ `0.35` in each row. This history limit rejects waveform distortion or long spurious tails despite a correct maximum. At both probes in both runs also compare the largest **signed raw saved depth** in each listed window at that probe to the reference maximum on identical samples. Limit `0.10 A = 0.0001 m`. Compare raw perturbation bed-pressure RMS in each such window against reference RMS, difference ≤ `0.05 ρg A`, the U2 surface-pressure scale. Also require relative L2 raw pressure-history error ≤ `0.35` against the reference in that window. Use candidate pressure extracted from its own reconstruction. These two limits distinguish a pressure-amplitude error from a time-history error.

For each passage measure the signed time lag maximizing the unnormalized cross-correlation of candidate and reference directional elevations, both cropped to the same named window and extended with zeros. Search every integer output lag up to half the window length in either direction. Report the full lag in seconds and cycles `lag*ω0/(2π)`, with `ω0=sqrt(k0*tanh(k0))`. Require absolute lag ≤ `1/8` carrier period. Do not reduce the lag modulo a period. A zero series, equal maxima at separated lags, or a maximum on a search endpoint fails. Cadence resolves the lag to about 0.023 cycles. The L2 limit also constrains change of packet shape; report signed carrier projection phase separately as a diagnostic.

Spurious reflection must be ≤ `0.03 A` in peak directional elevation error, measured left-going at U during O on `[0,116]`, and right-going at D during W on `[125,203]`. Subtract the analytical directional signal pointwise before taking maxima to account for physical incident tails. The second gate checks reflection of the returning packet back toward the wall. Three percent of launch elevation is below one third of the 10% arrival-amplitude budget. W also requires the left-going return at **both** probes to pass all passage gates. In the analytical replay verify direction conventions, packet passage and zero artificial reflection; archive window maxima and times.

## One-state and budget evidence

Before packet scoring, disable enrichment by explicit hydrostatic projection and advance one complete reference D1 step. Freeze a wall-bounded 8 by 4 flat grid, gravity 1 m/s², unit spacings, cell indices from zero, `h=1+0.02i+0.01j`, `qx=0.04(i-3)`, `qy=0.03(j-1)`, zero friction and rain, stock D1 HLLC, CFL 0.9 and dry cutoff 1e-6 m, no early output truncation. Use the pinned D1 solver as the oracle on these identical inputs. Compare selected step length, all updated `h,qx,qy`, and boundary impulses to `1e-12 max(1,abs(reference))` in SI units. This excites both momentum components and walls. A dispersion relation or a hand-coded shallow-water step cannot replace this comparison.

Candidate author declares state, native pressure, face exchanges, time quadrature and any projection/dissipation law before replay. Demonstrate that adjacent cells use the same oriented mass and both momentum fluxes, including pressure, in the same step. Record both **applied** increments and stencils for each patch edge. Restriction, return reconstruction and all pressure work must use this evolving state. Replaying a prescribed boundary file or coupling two autonomous runs fails the structural requirement even with exact probe traces.

An independent reducer consumes raw cell/stage fields, applied face increments and physical wall tractions. Use perturbation balances (subtract rest pressure before summing), per unit width. At every step and cumulatively from launch, close global and each of the three fixed regional budgets. Use the same partitions in the uniform runs for comparison. Reduce physical changes from endpoint states, outward fluxes from the face traces, and sources separately. Include wall pressure forces on x momentum, cancelling sidewall forces on y, and all numerical source impulses. Check opposite sides of each interior edge cancel. Require maximum mass and momentum closure defects ≤ `1e-8` times `A·64 m` for volume and `ρ A·64 m·sqrt(gH)` for each impulse. Report the magnitude of all terms. These numerical tolerances refer to the packet scale, not total still-water volume. Record maximum per-face mismatch normalized by those same scales and impose the same limit on its cumulative absolute magnitude per edge; alternating mismatches cannot cancel.

Compute `E=ρ∫[gη² + ∫(u²+v²+w²) dz]dx/2` from native reconstructed velocities, independently integrating their declared basis (including the actual quadrature in time for stage work). Physical pressure power through each vertical face is `∫p' u_n dz`, with perturbation pressure `p'`; export both traces and stage velocities. Integrate outward power by side and step. Stationary wall and bed power vanish. Check global and regional `E(t)-E(0)+outward work+loss`, with losses from a separately derived discrete law or independently measured before/after projection, never the unexplained balance residual. Report signed pressure work at both interfaces and orientations, total absolute mismatch, losses by source, and maxima over time. Allow ≤ `0.01 E(0)` cumulative closure defect in each budget and interface absolute work mismatch, ≤ `0.05 E(0)` summed positive loss over the domain and ≤ `0.001 E(0)` cumulative artificial energy creation. The one-percent budget resolves losses below the five-percent accepted energy loss. Declare any quadrature defect separately. Missing velocity/pressure traces, unexplained sources, or reconstructed work defined from an energy residual preclude acceptance.

## Sentinels, timing and decision

1. Run scorer controls on analytical data before any candidate. In W zero the measured left-going U signal in its return window while retaining the correct outgoing trace. The return-amplitude and history gates must fail. Inject `0.001 A·64 m` of extra volume on only one side of the upstream patch edge at `t=60 s` in an otherwise balanced step ledger. Regional closure and edge agreement must fail. Also shift a complete passage by one carrier period (rounded to saved cadence, zero-fill) and substitute hydrostatic bed pressure throughout O. Require rejection by a passage history or travel gate and by a pressure gate respectively. Preserve all control reports and exit verdicts.
2. Separate restriction/re-entry sentinel with `H=g=1`, `k=1`, equal depth and zero base discharge: pass each prescribed `s=+0.5,-0.5` and a missing-sign record through the actual order-4 to 2 to 4 transfer paths of both faces, in each direction. The initial base moment `sH³/12` distinguishes the twins. With valid metadata, verify recovered moment within `1e-12`, unchanged physical sign, and U2 signed phase and pressure limits at `T=8π`, or explicit recorded refusal before issuing a prediction. A refusal limits any successful packet claim to known zero shear. Missing sign always requires refusal; known zero must run. Deliberately erase sign on the negative twin while claiming a prediction and require the independent signed test to reject it. This sentinel tests representation and refusal without assuming a reflective channel on a sheared base.
3. Time the qualifying runs on one pinned CPU thread using the same build, precision, output payload/cadence and filesystem. Measure elapsed process time from invocation through closed result files, including setup, state/projection work, pressure assembly/solves, retries, estimates, transfers, diagnostics and required writes. Exclude only the external reference/reducer and its offline reporting. Record machine, load, commands, solver tolerances, work counts including zeros, output bytes, peak RSS and all timings. Warm once per configuration/geometry. For each geometry do five paired rounds of coarse, uniform 4 and both patches in cyclically rotated order. Give a patch credit per geometry only when its median paired elapsed-time ratio to 4 is ≤0.90 and it is faster in at least four rounds. Ten percent is the prospective minimum useful saving for maintaining an interface. No throughput inference from U3 column timings. If uniform coarse already meets all accuracy and budget gates, each patch must also beat it by the same timing rule. If controls or physical gates fail, timings are descriptive only.
4. Require the complete D1 step, reference and adverse checks, both uniform-4 runs and both patch placements in both geometries to meet every applicable gate, with no negative depths, unexplained instability or missing outputs. Record all coarse outcomes. A repeatable physical or economic miss rejects this patch claim. Missing evidence, timings dominated by uncontrollable disturbance, or trial-cap expiry is inconclusive. Keep D1, archive failures, and leave the D5 layout reversible in either case. Freeze branch/command, machine, analytical and code digests, tolerances, raw traces, budgets and timing records before decision. No moving patch, production upgrade, unknown-profile prediction or error controller is qualified by this trial.

## Trace contract before implementation

Use the [declared spatial representation](patch-physics.md). Keep the
native order at the endpoint faces of either patch at two. Use only
strictly interior faces at order four. A uniform run uses its order at
all active faces. The periodic seam has one unknown and two identical
output copies. Rigid wall faces have zero velocity. Initialize the
top face discharges so adjacent face averages equal the initial cell
averages. Each analytical component at a face takes the cell-average
sinc factor divided by `cos(k Δx/2)`. Every prescribed component is
below Nyquist. The analytic input ends at time zero.

For every run export the following C-order, little-endian binary64 files
without headers. Let `n` be the number of cells, `m` the number of
steps and `r=m/4+1` the saved time count. Archive identical fields and
precision even for uniform coarse runs.

| File | Shape | Meaning |
|---|---|---|
| `eta.bin` | `(m+1,n)` | Cell elevation perturbations at all endpoints |
| `psi.bin` | `(m+1,n+1,4)` | Cumulative face discharge at heights 1/4, 1/2, 3/4 and 1 above the bed, exactly interpolated on coarse faces |
| `gradient.bin` | `(m,n,4)` | Native midpoint vertical pressure gradient at these heights, zero at the bed. The surface value of pressure is midpoint elevation |
| `flux.bin` | `(m,n+1,2,4)` | Oriented rates in positive x for the left and right cells at each face, in the order volume, x momentum, y momentum and pressure power. Use the same positive orientation on both sides, including wall reactions. Store both sides at a wall using the same wall flux |
| `pressure.bin` | `(r,2)` | Reconstructed perturbation bed pressure at saved instants, U then D |

The gradient and the surface value specify both pressure traces in every
cell without loss of vertical detail. Midpoint velocities are given by
the endpoint averages of the native linear representation. Record
perturbations only. Each face rate contributes `-Δt` times its value
to the left cell integral and `+Δt` times its value to the right.
The reducer independently evaluates both stencils against the observed
changes. Analyze both regional partitions on each uniform run. The
first and last regions also share the periodic seam in O. In W record
both wall forces and zero wall power. In the transverse direction
the two identical sidewall tractions cancel cell by cell. Omit no
artificial losses or projected states. The proposed fixed representation
has no dissipative step. Save the first full trace set for verification.
Require the same fields on timed repetitions and check their digests
outside the timer before recycling duplicate files.

For screening, define the creation diagnostic as the sum of positive
global step energy residuals after accounting for physical work and
declared loss. Report the maximum over time of each regional cumulative
residual. No fitting of a loss term to an observed residual is allowed.
Use signed balance increments without normalization until reporting.

## Analytical basis and control commands

[Ellingsen and Brevik, *How linear surface waves are affected by a current
with constant vorticity*, arXiv:1311.1073v2](https://arxiv.org/pdf/1311.1073),
equations 5-10, 16, and 19-27, specialize to zero current and zero vorticity.
Their linear potential satisfies Laplace's equation, zero bed normal velocity,
linear surface kinematics, and atmospheric surface pressure. Setting both
current parameters to zero gives the Airy dispersion relation.

For one elevation component `a cos(theta)`, `theta=k(x-12)-omega*t`, use
`phi=(ag/omega) cosh(k(z+H))/cosh(kH) sin(theta)`.
Differentiation gives `u=phi_x`, `w=phi_z` and perturbation pressure
`p'=-rho phi_t`. Surface kinematics gives `omega^2=g k tanh(kH)`.
Integrating `u` over depth gives `q=(omega/k) a cos(theta)`.
At the bed, `p'=rho g a cos(theta)/cosh(kH)`.
These formulas determine the finite sum directly at each saved time.

The component checks use unit elevation in U2 units. They compare bed pressure
from horizontal momentum, `omega^2/(g k sinh(kH))`, against the transfer above.
A separate 32-point Gauss-Legendre integral of vertical momentum and of velocity
checks pressure and discharge. The exact primitive for vertical momentum is
`omega^2 cosh(k(z+H))/(k sinh(kH))`; its endpoint difference supplies an analytic
integral independent of the quadrature. This identity is checked via the
horizontal-momentum transfer and dispersion residual. No converged numerical
solver or quadrature assumption defines the oracle. The integrands are smooth
hyperbolic functions on `[-1,0]`, with `k <= 2.16`.

Cell averages multiply each component by `sinc(k*DX/2)` in the mathematical
convention. NumPy's normalized sinc is called with `k*DX/(2*pi)`.
Independent quadrature of point values also checks that operator.
The two adjacent cell values are averaged at each probe, with no interpolation.

For W, even elevation and pressure and odd discharge are constructed with the
image at `-x`. Periodicity makes discharge and pressure gradient vanish at both
walls. The FFT uses the whole 128 m period, including the mirrored W half.
It evaluates every frequency, with no packet-band filter. The zero Fourier
component alone is dropped for splitting and is separately exposed. The wall
half-domain discharge mean need not vanish; its odd extension does vanish.
The right component is the original packet, the left component its image.
A separate out-of-band mixed-direction signal with nonzero means checks these
conventions independently of the frozen launch spectrum.

Run at the reference revision from the repository root with Python 3.11
or later, NumPy, SciPy, the locked Rust dependencies and the pinned Rust compiler.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -I -B scripts/research/patch_reference.py
python3 -I -B scripts/research/patch_scoring.py
python3 -I -B scripts/research/patch_sign.py
python3 -I -B scripts/research/patch_budget.py
python3 -I -B scripts/research/patch_pressure.py
python3 -I -B scripts/research/d1_oracle.py
```

The [D1 oracle](../../scripts/research/d1_oracle.py) checks net impulses
from global momentum change against independently computed mirror-wall
tractions. Retain the selected time step and all 96 updated cell values.
Its negative controls replace wall momentum flux with hydrostatic pressure
alone and perturb the interior while preserving net momentum.

For the [sign test](../../scripts/research/patch_sign.py), supply one JSON
array with every `layout` (first, second), `edge` (west, east),
`direction` (out, back) and `s` (-0.5, 0.5, null, 0). Each of the 32
records must include the recovered `moment` (null when missing),
`refused` (boolean), `omega` and `bed_gain` (both null for refusal).
For each known profile include `before`, `coarse` and `after` arrays
of 4, 2 and 4 layer-mean velocities in upward order plus the actual
`serialized_moment` recovered from the transfer buffer. Set those four
fields to null when only the magnitude 0.5 is supplied (`s=null`).
The checker independently recovers linear-profile moments from layer
means at each stage. Known signed records must retain their moment even
with a prediction refusal. At zero shear test both actual propagation and the order-four
column transfer after re-entry. No signed prediction is required from
a wave operator restricted to known zero. The sign checker uses the
independent U2 Euler reference. The analytical and altered controls
establish test sensitivity only.

## Mandatory replay from archived fields

The [scorer](../../scripts/research/patch_scoring.py) must reconstruct
all directional histories from the saved cell elevations and adjacent
face discharges. Precomputed directional arrays are ineligible. Require
the specified initial cell averages and a structurally consistent trace.
At saved instants independently check both pressure probes by solving
the discrete pressure problem from the cell elevation. At all steps
verify the two pressure traces, native accelerations, interpolation,
seam or walls, and consistent forces in the budget audit. The independent
absolute field cutoff is `1e-11` in the stated SI units, eight orders
below the imposed elevation scale. This is separate from the accuracy
requests against Airy theory.

The [combined replay](../../scripts/research/patch_controls.py) records
the commands, inputs, software versions and outcomes of all six suites.
Require the overall verdict and every component verdict before writing
the prototype. A successful replay says nothing about patch accuracy.

```sh
python3 -I -B scripts/research/patch_controls.py
```

The [preregistered checks](../../validation/reports/research/patch-controls.json)
include both clean geometries and deliberately corrupted controls. In
particular, the replay with constant unit discharge and unchanged analytical
elevation must fail after a new directional split. The pressure reconstruction
uses layer velocities and a sparse adjoint, independently of the prototype's
cumulative discharge coordinates. The flux control uses an eight-cell
stationary ledger around the specified fault time. Its 0.000064 m³
one-sided addition must fail both the edge and regional budget.

For an actual trace use all three options, for example

```sh
python3 -I -B scripts/research/patch_scoring.py --geometry W --layout second --trace .work/W-second
```

Repeat for both geometries and all four layouts (`two`, `four`, `first`,
`second`). A complete failed physical assessment exits 1. An unreadable
trace or invalid invocation exits 2. Compare the disabled step and
serialized signed transfers separately via `--candidate` on the D1 and
sign checkers. Record timing and structural evidence even for a rejected
physical configuration. The gate requires every applicable check.

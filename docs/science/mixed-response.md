# Direct response of the fixed mixed column

Q12-N is a separate, prospective research item capped at two working days,
including implementation, independent review, verification and any timing.
It asks whether the **actual mixed trajectory** specified by
[Q12-M](transition-bound.md) meets the joint Q12-E request and, only then,
costs less than uniform cubic. No candidate has been scored under this
protocol. Freeze this document before implementation and obtain independent
review of the executable experiment before candidate scoring and timing.

[Q12-M rejected a sufficient certificate](transition-results.md), not the
mixed equations. Q12-N does not repair that certificate or reinterpret its
radius as observed error. The [uniform cubic](distant-results.md) is the
cheapest measured qualifying joint strategy in Q12-E and is the cost control.
The failed U4 patch and Q12-P placements remain rejected. This experiment
has no wall, return request, adaptive controller or production change.

## Fixed problem and equations

Use exactly the [Q12-E launch and grid](distant-cost.md) and
[Q12-S reference](packet-spacing.md): unit depth, width, gravity and density,
flat slip bed, atmospheric surface, inviscid linear motion, known zero
current and shear. Refuse missing, Boolean, nonnumeric, complex, nonfinite
or nonzero shear before creating a prediction. Current must also be known
zero. All scales use one band amplitude A = 0.001 m, including superposition.

| Input | Frozen value |
|---|---|
| Period, cells, spacing | 512 m, 8,192, h = 1/16 m |
| Step, duration, steps | dt = 1/32 s, 224 s, 7,168 |
| Saves | Every fourth step including launch, 1,793 records |
| Scored window | 120 through 224 s inclusive, 833 records |
| Point probes | x = 100 and 170 m |
| Launch centre | x = 10 m |
| Short modes | j = 72..152; k0 = 2 pi 28/128, sigma = 0.22 per m |
| Long modes | j = 6..35; k0 = 0.25, sigma = 0.0625 per m |

Set k = 2 pi j/512 and normalize exp(-(k-k0)^2/(2 sigma^2))
separately in each band to sum to A. Retain all 111 positive modes,
complete spatial tails and both temporal branches after initialization.
The Airy target is the complete continuous two-band sum from Q12-S.
No changed launch, grid, duration, probe, interval, threshold, taper,
filter, blending zone, damping or parameter search is permitted.

Use the [Q12-J weak work law](wave-junction.md#one-state-and-its-work),
b0 = y and b1 = (y^3-y)/2. Face j has x = jh. Use only b0 at faces
strictly inside 170 < x < 266 m, indices 2721..4255 inclusive. Every
other face, including 2720 and 4256 and the periodic seam, is cubic.
There are 1,535 one-coefficient and 6,657 cubic unique faces, hence
14,849 native face coefficients. The seam has one unknown, not two.
Apply this layout from launch, not from the start of the scored window.

Let T inject native mixed coefficients into uniform cubic coordinates
with zero absent shape coefficients, Mc be the uniform cubic kinetic
matrix, and Bc its top-discharge divergence. With u = (eta,psi), use

    M = T^T Mc T,   B = Bc T,
    H = h diag(I,M),
    J = h [ 0   -B ],
          [ B^T  0 ]
    H (u[n+1]-u[n])/dt = J (u[n+1]+u[n])/2.

The kinetic form is sum_faces integral(v' psi') plus
sum_cells integral(Dv Dpsi), with D the oriented right-minus-left
difference divided by h. Each mixed-cell contribution uses the same
injection and its transpose. M is positive definite, J skew symmetric,
and midpoint conserves u^T H u/2 in exact arithmetic. These structural
identities alone do not establish numerical or signal accuracy.

For each launch harmonic set z = kh/2, S = sin(z)/z,
C = cos(z), c = sqrt(tanh(k)/k). Prescribe cell-centred elevation aS
and face top discharge Q of amplitude aSc/C at their actual coordinates,
with launch phase k(x-10). Sum all modes. Hold this complete Q fixed and
minimize psi^T M psi over the retained shape coordinates globally. If Q
and s denote top and shape coordinates, solve

    M_ss s = -M_sQ Q.

Do not truncate the uniform cubic minimizer to initialize the candidate:
that is Q12-M's comparison state, not its stipulated mixed initial state.
No independent per-face or per-mode minimizer defines the mixed launch.

Use one evolving state. With tau = dt/2, the direct update may be
implemented as

    (M + tau^2 B^T B) a = B^T (eta[n] - tau B psi[n]),
    psi[n+1] = psi[n] + dt a,
    eta[n+1] = eta[n] - dt B (psi[n] + tau a).

Midpoint pressure is P(y) = eta_mid - integral_y^1 D a(s) ds.
At a save solve M a* = B^T eta and output endpoint bed pressure
p = eta - integral_0^1 D a*(s) ds. Cell discharge is (Q_left+Q_right)/2.
No pressure correction or analytic substitution is allowed.

## Implementation boundary and native evidence

The existing [Rust uniform solver](../../scripts/research/cost/main.rs)
provides the launch data, midpoint update and native output contract.
Its [factorization](../../scripts/research/cost/factor.rs) assumes uniform
blocks and reflection symmetry. That symmetry does not hold for this
layout: passing a face mask to the current factor is insufficient.

Needed research-only changes are a variable-block cyclic direct solver
for M and M + tau^2 B^T B, a constrained global initializer for M_ss,
and diagnostic export of actual native coefficients and midpoint pressure.
Use block elimination with an explicit cyclic corner correction or an
independently reviewed sparse direct factorization. Support general
right-hand sides for initialization. Do not retain dummy dynamic shape
unknowns on one-coefficient faces. Fix precision to binary64 and use no
iterations, stopping tolerances or retry policy. Keep production crates
untouched. Freeze solver, factorization choice and work ledger before replay.

Retain the original Q12-E uniform cubic executable as the timed control,
rebuilt with the same compiler and flags. Test the new path additionally
with all faces cubic and all faces one. These are implementation controls,
not extra layouts to select from. Reuse unchanged uniform one, reduced,
cubic and quintic Q12-E data/oracles to reproduce the original eligibility
and signal pattern. One must fail near and pass far; cubic must pass both.
Missing control evidence means abstain.

Untimed verification exports consecutive blocks of 4..64 steps, in
multiples of four, with exact repeated endpoints. Follow the
[Q12-P trace convention](region-protocol.md#native-trace-and-independent-physical-checks)
with eta of shape (b+1,8192), psi (b+1,8193,2), midpoint pressure
(b,8192,3) in 1,y^2,y^4, and saved endpoint bed pressure
(b/4+1,8192). The second psi slot is an export zero on one-coefficient
faces. Both seam copies must be identical. Include actual times and a
frozen face-degree mask. Digest each logical endpoint once in canonical
little-endian binary64 order. Archive full diagnostics outside Git, plus
compact maxima, worst indices, digests and complete probe histories.

All verification and timing runs also write the same Q12-E native file:
time, all eta, all cell q, all endpoint p, at each save in increasing x.
Its exact length is 1,793 * (1+3*8,192) * 8 = 352,532,488 bytes.
Diagnostics are a separate untimed mode of the same evolution path;
its native payload must equal that of the ordinary invocation byte for byte.

## Independent numerical validity before scoring

A reviewer independent of the solver author constructs the checks from
the weak law using monomials and eight-point Gauss quadrature, without
importing the candidate Gram matrices, factorization or pressure routine.
Use the [Q12-P tolerances and physical scales](region-protocol.md), maximum
absolute error 1e-10 in single-band units, including worst indices. Check:

1. Every launch elevation and Q against the analytical prescription,
   absent coordinates and seam equality, and fixed-Q stationarity of
   the independently assembled M at launch and every save.
2. Every cell at every step: eta_dot + D Q_mid = 0, P(1) = eta_mid,
   P'(0) = 0 and P'(y) = D a(y) at all eight Gauss points.
   Every active face: integral(v' a') = integral(v'(P_left-P_right))/h,
   for v=y and additionally v=y^3 on cubic faces. Report the two mixed
   cells, their adjacent faces and the seam separately.
3. Independently assembled sparse matrices and a separate direct solve
   reproduce the initial minimizer, all saved native eta and psi, cell q
   and endpoint p to 1e-10 of their natural single-band scale. Apply the
   same midpoint equations from the independent launch; do not feed it
   the candidate's later states. Separately solve each endpoint acceleration
   from the saved eta and check bed pressure throughout the domain.
4. Check mass and the quadratic energy from independently integrated
   profiles at every step. Require global mass drift divided by A*512
   and relative energy drift divided by E(0) each at most 1e-10. This is
   a numerical consistency check, not an error estimator or U4 budget.
5. For uniform one and cubic, compare every saved native field and
   initial face coefficient with Q12-E's independent discrete modal
   oracle, including both branches, to 1e-10 in single-band units.
   Require the same ten probe histories and all original gate outcomes.

Before the full candidate replay, use 12-cell periodic manufactured
problems with strict one-coefficient intervals (2,8) and (3,9) in face
indices, and eight steps. Include all-one, all-cubic, nonzero launch and
constant-state controls. Validate positive definiteness and skew symmetry
independently. Compare both direct implementations on these small cases.

Adverse controls must actually fail, not merely exercise a code path.
At each transition independently perturb an adjacent retained shape
coefficient at endpoint one by 1e-6 while preserving Q; require local
force rejection. Perturb midpoint pressure by 1e-6(y^2-y^4), preserving
bed and surface values, and require gradient rejection. Perturb one saved
bed value and one endpoint elevation separately by 1e-6; require saved
pressure and continuity rejection respectively. Remove a transpose
interface term, corrupt the seam, use a truncated uniform initial shape,
and use midpoint pressure as endpoint pressure; the relevant independent
checks must reject each. Include late off-probe corruption, a half-cell
observation shift, missing temporal branch, wrong timestamps, truncation,
nonfinite arrays and invalid shear. A failed sentinel blocks scoring.

## Observations and unchanged signal gates

Recover point histories from **every resolved spatial frequency** of the
native cell fields using [Q12-E observation rules](distant-cost.md).
Use origin h/2, divide eta, q and p Fourier coefficients by sinc(kh/2)
exactly once, and never divide saved q by cos(kh/2). Count the mean and
real Nyquist once and interior frequencies twice. Use physical Airy c,
including c=1 at zero, in (eta_hat +/- q_hat/c)/2. Mixed scattering may
populate frequencies outside the 111 launch modes. Do not discard them
or require off-band or Nyquist amplitudes to remain zero. Audit their
values and include them in the complete observation.

The [existing observer](../../scripts/research/distant_observations.py)
already evaluates the full spectrum. Independently replay the two probe
histories using direct real Fourier weights, including its mean,
off-support and Nyquist sentinels. Require 1e-10 scaled agreement for
all ten histories. The uniform analytical mode oracle cannot serve as
an exact mixed solution. The 111-mode input interface of
[spacing_scoring.py](../../scripts/research/spacing_scoring.py) must not be
used to squeeze a mixed state into the launch band. Add a reviewed
history-level adapter to its unchanged gate functions, with explicit
reference digests, times and probes and an independent score replay.

Reproduce Q12-S eligibility and scorer controls first. Score each probe
on all 833 samples against the same continuous Airy reference:

| Gate | Limit |
|---|---|
| Right-going absolute peak ratio | [0.90,1.10] |
| Right-going relative L2 history error | <= 0.35 |
| Right-going signed lag magnitude | <= one eighth design carrier period |
| Difference of largest signed raw depths | <= 0.10 A |
| Difference of raw pressure RMS | <= 0.05 rho g A |
| Raw pressure relative L2 history error | <= 0.35 |
| Absolute left-going elevation peak | <= 0.03 A |

Use the short design carrier near and long design carrier far. Search
integer lags -416..416 using unnormalized, zero-extended cropped
correlation; zero signals, ties and search-endpoint maxima fail. Never
wrap phase. Retain the single-band normalization. Exercise delayed
arrival, missing band, hydrostatic pressure, constant q and injected
left-going signal controls. Preserve every individual score and failure.

## Cost preregistration and stopping rule

A valid mixed failure of any of the fourteen probe gates rejects this
layout for the joint request. **Stop and skip timing.** Numerical-check
failure or missing reference/control evidence is inconclusive, not a
physical rejection. Preserve the offending trace and do not adjust the
experiment. Require written independent agreement on numerical validity
and signal eligibility before timing a qualifying candidate.

Before timing freeze the clean source revision, compiler, host, commands,
input and executable digests, factorization and output contract. Follow
[Q12-E timing conditions](distant-cost.md#paired-cost-rule), with the
owner-authorized CPU assignment: pin every sequential timed invocation
to CPU 12 and remeasure cubic alongside mixed there. Use Rust 2024,
rustc 1.93.1, -O -C codegen-units=1 and the same filesystem. Set
OMP_NUM_THREADS=1, OPENBLAS_NUM_THREADS=1 and MKL_NUM_THREADS=1. Outside
timing, solver work may use CPUs 12-13 and independent controls CPUs
14-15. No concurrent science work, campaign or compilation is permitted
during wall-clock qualification. Warm once in mixed, cubic order; run five paired rounds,
starting in that order and rotating one position left each round.
Keep all receipts; never replace a slow or failing run.

Include process startup, matrix assembly, both evolution factorizations,
the mixed initialization factorization and solve, 7,168 midpoint solves,
1,793 endpoint pressure solves, pressure assembly and every payload write
through successful exit with files flushed and closed. Include any runtime
diagnostics and allocation in the clock. Only build, external audit,
hashing and independent scoring/reporting are outside. Record elapsed and
CPU time, load, peak RSS, native coefficient counts, actual factorizations
and solves, bytes and digest, plus zeros for iterations, retries, transfers
and error estimates. Do not silently report the uniform solver's zero
launch-solves count for the mixed initialization.

Verify every timed payload digest, work ledger and byte count against its
verified untimed counterpart. Retain warm-ups and original verification
outputs; recycle only exact repeated copies after checking. Require
median of five paired mixed/cubic wall ratios <= 0.90 and a strict mixed
win in at least four rounds. A missed threshold rejects a useful saving
for this layout; missing receipts, dominant interference or cap expiry
means abstain. A win is only against the qualifying cubic on this host
and joint request. Uniform one timing cannot be multiplied by region
length to predict it. Do not penalize the original cubic comparator with
new mixed-solver overhead to manufacture a saving.

## Interpretation and closure

Report numerical validity, near eligibility, far eligibility and cost as
separate decisions. A signal pass without timing establishes only the
specified two-probe numerical response; it does not establish a saving.
A complete pass establishes a bounded joint-request saving for this fixed
linear periodic problem, not an accuracy guarantee over the whole region.
Keep this distinction even if an individual failure occurs at one probe.

One grid cannot separate horizontal, temporal, vertical and observation
errors. The Airy envelope does not bound mixed scattering; conserved
energy does not bound these pressure or point histories. Neither the
Q12-M certificate rejection nor a Q12-N success supplies an output error
estimator. Unknown profiles, shear, nonlinear motion, wetting and drying,
shocks, moving interfaces and other spectra remain outside this experiment.

U4 required a wall return, both placements, the complete D1 reduction and
regional mass, momentum and pressure-work budgets. Q12-N supplies none of
that missing qualification. U4 remains rejected, U5 deferred and D1
unchanged whatever the result. A further shared-state qualification or U5
proposal needs a distinct preregistered item and its own entry decision.
Stop at two working days and archive partial evidence rather than tune
or continue an unbounded implementation campaign.

## Audit file interface

Build `scripts/research/mixed/main.rs` using the flags above. Invoke
`binary CASE CURRENT SHEAR OUTPUT [AUDIT_DIRECTORY]`. Only the exact
tokens `0 0` are admitted for the two known conditions. Require fresh
paths. Print a JSON work ledger on stdout. `mixed`, `one` and `cubic`
use the full grid. `small-a`, `small-b`, `small-one` and `small-cubic`
use 12 cells, 8 steps, the same h and dt, and analytical launch values

    eta_i = A (cos(2 pi (i+1/2)/12) + 0.3 sin(4 pi (i+1/2)/12)),
    Q_j   = A (0.8 sin(2 pi j/12) + 0.2 cos(4 pi j/12)).

`constant` uses the small-a layout with eta = A and Q = A/2.
No small control is a physical forecast. In the audit directory use
headerless contiguous little-endian arrays in C order. `mask.bin` holds
one byte (1 or 2) per unique face from index zero. `time.bin`, `eta.bin`
and `psi.bin` hold all endpoints in native order as binary64, including
the duplicate seam in psi. `pressure.bin` holds all interval midpoint
coefficients as binary64. Read endpoint bed pressure from OUTPUT.
Present these arrays to verification as consecutive 32-step views
(eight on small controls) sharing their common endpoint. Do not write
a second endpoint copy between blocks. Retain the seam check.

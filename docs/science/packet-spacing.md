# Can two probes on one launch require different vertical detail?

[Uniform costs](cost-results.md) gave no reason to switch locally between
two qualifying spaces of the same size. This prospective Q12 check asks
whether one coefficient can meet a distant request while the nearer
request needs two. It screens **vertical error only**. All propagation is
linear, periodic and analytical in horizontal space and time.

## One launch

Use SI units, depth, width, gravity and density all one, a flat slip bed,
an atmospheric surface, inviscid motion, known zero current and shear.
Launch both bands to the right at x = 10 m on a 512 m period. Set
`k = 2πj/512` and weight each positive mode by
`exp(−(k − k₀)²/(2σ²))`. Normalize each band separately to sum to
`A = 0.001 m`. All tolerances use **one** A, even at superposition.

| Band | Inclusive j | Design k₀ (1/m) | σ (1/m) |
|---|---|---|---|
| Short | 72 to 152 | 2π·28/128 | 0.22 |
| Long | 6 to 35 | 0.25 | 0.0625 |

The short band retains the [Q12-C](packet-challenge.md) physical limits,
carrier and width. Use every fundamental mode between the limits.
Taking every fourth mode would repeat the packet every 128 m.
For the long band choose four spectral standard deviations from the
centre to zero, then retain all modes within three standard deviations.
This leaves a positive low cut and separates the two spectra. Keep the
design centre between bins. No spatial truncation, taper or tail removal.

For `θ = k(x − 10) − ωt`, the velocity potential for amplitude a is
`(a/ω) cosh(k(z+1))/cosh(k) sin θ`. Surface kinematics gives
`ω² = k tanh k`. Integrating its horizontal derivative over depth and
taking minus its time derivative at the bed gives the point observations

    (η, q, p′) = Σ a cos θ (1, ω/k, sech k).

Here q is discharge per unit width and p′ is the perturbation above rest
pressure. See [Ellingsen and Brevik, equations 5 to 10 and 19 to 27](https://arxiv.org/pdf/1311.1073)
with zero shear. Use the complete sum at both probes, without cell
averaging. Take distances d from launch of **90 and 160 m** (x = 100
and 170 m), every 1/8 s from 120 through 224 s inclusive, 833 samples.
No returns are requested. For the design frequencies, report the group
arrival d/(dω/dk) only as context.

## Eligibility before any comparison

Use scales A, A√(gH) and ρgA respectively. In these units require analytical
identities and independent observation replays to agree within `1e-10`,
as in Q12-C. At each probe require all three complete RMS values ≥ 0.05
(the pressure RMS budget), a unique interior absolute elevation peak ≥ 0.2
and a unique autocorrelation maximum at zero. Never normalize by a local
instantaneous value or a quiet tail. Require the short elevation and
pressure RMS at the near probe each to exceed 0.35 times the corresponding
complete RMS. Otherwise omitting the band need not violate either history
request. Require both design arrivals (short near, long far) inside the window.

Define effective independence of the far request by **both** checks below.

1. On the 833 saved times only, each field’s short RMS at the far probe must be
   ≤ 0.035 times the complete RMS, one tenth of the history budget.
   Removing just that band must preserve zero correlation lag against
   complete elevation and change its absolute peak by ≤ 10%.
2. Continuously throughout `160 ≤ d ≤ 256` m and `120 ≤ t ≤ 224` s the short complex
   envelope of each field must be ≤ 0.05 in its own scale. This reserves
   half the depth budget and bounds the possible change in pressure RMS
   by the pressure budget even away from the probe. No relative history
   or arrival claim applies away from the two probes.

To cover the closed rectangle, remove the unit phase
`exp(i(k₀d − ω₀t))` of the short carrier. For each field let b be its
positive scaled amplitude vector. Evaluate the remaining complex sum on
a grid with spacings h = 1/8 m and s = 1/8 s including all edges. Add to
the largest sampled modulus

    [h² Σ b (k − k₀)² + s² Σ b (ω − ω₀)²] / 8.

The sums bound pure second derivatives. Linear interpolation in each
coordinate has error at most spacing squared times that bound divided
by eight. The second interpolation cannot enlarge the first error,
and the interpolant is a convex combination of corner values. This
covers gaps between samples. Add `1e-10` for numerical consistency.
This is binary64 evidence with an analytical interpolation bound,
without a certified bound on floating-point roundoff.

Run the [reference and synthetic controls](../../scripts/research/spacing_reference.py)
from the root with NumPy. Keep the [generated record](../../validation/reports/research/spacing-reference.json)
and obtain independent review before any candidate. Missing evidence,
a failed control or an inconclusive bound means abstain. Keep the design fixed.
Require controls to detect replicated spectra, a zero or tiny denominator,
ambiguous and edge peaks, shifted arrivals, absent short signal near,
excess short signal far and a breach hidden between envelope samples.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python3 -I -B scripts/research/spacing_reference.py
```

## Subsequent comparison, conditional on eligibility

Freeze and check the scorer separately first. Use the [cumulative
basis](wave-junction.md#one-state-and-its-work) everywhere. Compare b₀
alone (linear Serre–Green–Naghdi), the [fixed reduced space](reduced-column.md),
the cubic and the quintic, with one, two, two and three coefficients.
Minimize `R = ∫(f′² + k² f²)` on the chosen space with f(1) = 1.
Use physical k and exact time evolution of `η̇ = −ikq, R q̇ = −ikη`.
Recover bed pressure from vertical momentum as
`(1 − k² ∫f/R)η`. Impose the same Airy η and q at t = 0 per harmonic.
Keep both temporal branches. No fitting, pressure correction or change
of launch to match a column's speed. Verify all modes and histories
independently to the same scaled tolerance. Refuse unknown or nonzero shear.

Apply [Q12-C signal limits](packet-challenge.md#u4-signal-gates-and-controls)
to each complete probe window. Split signed spatial harmonics by
`(η̂ ± q̂/c)/2` with Airy c = ω/|k|. Require right-going absolute peak
ratio in [0.90, 1.10], right-going elevation and raw pressure relative
L2 errors ≤ 0.35 each, raw signed maximum depth difference ≤ 0.10 A,
raw pressure RMS difference ≤ 0.05 ρgA and left-going absolute elevation
≤ 0.03 A. Require right-going lag ≤ one eighth period in magnitude
(short design carrier near, long far). Maximize unnormalized correlation
of zero-extended cropped signals over integer lags −416 to 416.
Zero signals, ties and search endpoints fail. No phase wrapping.

Require one coefficient to fail near and pass far, and at least one
**same** two-coefficient space to pass both. Report every outcome,
including the quintic control. Stop on any other pattern without tuning.
Even a positive result only motivates a measured cost test against all
qualifying uniform alternatives before considering a transition.
This cannot qualify a patch, establish savings or change the [U4
rejection](patch-trial.md#decision-on-30-december-2026) or U5 deferral.

## Reproducing the scorer controls

Run the [analytical and synthetic controls](../../scripts/research/spacing_controls.py)
from the repository root and compare the output with the
[frozen report](../../validation/reports/research/spacing-controls.json).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python3 -I -B scripts/research/spacing_controls.py
```

The [scorer](../../scripts/research/spacing_scoring.py) reads the eligible
reference record by digest. `score_candidate(space, eta, q, p, *, times,
modes, shear)` accepts `one`, `reduced`, `cubic` or `quintic`. Each input
field is a finite `complex128` array with shape `(833, 111)` in SI units.
Rows are the saved times. Columns are increasing positive Fourier indices,
6 through 35 followed by 72 through 152. The real point value is
`Re sum(hat * exp(ikd))`, with d measured from launch. Each coefficient
includes the conjugate partner's amplitude. Supply the actual time array,
integer mode indices and known numeric zero shear. The experiment assumes
unit depth, gravity and density, and zero current throughout.

`observations` takes the same fields and metadata and returns `near` and
`far` dictionaries, each with 833 samples of `eta`, `q`, `p`, `right` and
`left` in their single-band scales. Positive lag denotes a late signal.
For `decide(scores, replay_errors=...)` key both mappings by space. For
each space record the independently evaluated maximum absolute complex
coefficient differences `mode_eta`, `mode_q`, `mode_p` and all ten real
probe-history differences, keyed e.g. `near_right`. Use each field's
single-band scale. A missing, nonfinite or excessive discrepancy makes
the comparison inconclusive. An invalid input exception also requires
abstention. Check the initial condition separately at launch time.

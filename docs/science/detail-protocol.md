# Higher wavenumber uniform packet protocol

Q12-H tests the uniform cubic and quintic columns over the discrete modes
between their certified wavenumber bands. Freeze the reference, horizons,
windows, scorer, clean replays, adverse controls and eligibility decision
before candidate replay. Use Q12-C as the low-band regression. The diagnostic
has a two-day cap. [Research plan](../plans/adaptive-physics.md#higher-wavenumber-packet),
[Q12-C protocol](packet-challenge.md), [uniform wave bounds](wave-band.md).

## Frozen inputs and observations

Use the Q12-C unit-depth, unit-gravity, unit-density, unit-width, linear
still-water setup with zero shear. O is periodic on `[0,128)` m. W spans
`[0,64]` m with rigid slip end walls. The launch position is 10 m. Probe U
is at 20 m and D at 48 m. Use binary64 native cell averages with
`Δx = 1/16 m`, `Δt = 1/32 s` and save every `1/8 s`, including launch
and the final step. Pressure is gauge bed-pressure perturbation.

Use all positive indices with `2.1 < kH ≤ 2.7` where `k = 2πj/128`.
These are 43 through 55 inclusive. The carrier index is 49 and the width
is `0.22 m⁻¹`. Normalize the positive Gaussian weights centered on the
carrier to sum to `A = 0.001 m`. For each harmonic let
`ω = sqrt(g k tanh(kH))` and multiply elevation by `ω/k` for discharge
and by `ρg/cosh(kH)` for bed pressure. In W add the image evaluated at
`-x` to elevation and pressure and subtract it from discharge. Retain the
complete periodic and image tails at every saved instant.
[Airy reference and cell averaging](packet-challenge.md#frozen-inputs-and-observations).

Use the analytical cell-average factor `sinc(k Δx/2)` with
`sinc(v) = sin(v)/v`. Each probe averages the two cells adjacent to its
face, multiplying the exact cell-averaged harmonic by `cos(k Δx/2)`.
Apply this same adjacent-cell observation to all three native candidate
fields. Compare raw depth and pressure with the analytical superposition.
Use the full native elevation and discharge to split right- and left-going
elevation, extending W with even elevation and odd discharge. Apply the
still-water Fourier split to every nonzero spatial mode. Retain native and
extended means as diagnostics. A native half-domain discharge mean in W
can be physical. Compare each directional elevation to the corresponding
analytical traveling component.
[Independent decomposition](patch-protocol.md#observations-and-gates).

## Windows and eligibility

Evaluate the exact group speed from
`c_g(k) = g [tanh(kH) + kH/cosh²(kH)]/(2ω)`.
Multiply every Q12-C passage edge, spurious-reflection edge and horizon by
`c_g(k₂₈)/c_g(k₄₉)`. Round each result to the nearest save with ties to
even save indices. The O horizon is 201 s, or 6,432 steps and 1,609 saves
on 2,048 cells. The W horizon is 376.75 s, or 12,056 steps and 3,015 saves
on 1,024 cells.

| Geometry | Passage | Direction | Probe | Inclusive window (s) |
|---|---|---|---|---|
| O and W | Incident | Right | U | 0 to 78.5 |
| O and W | Outbound transmitted | Right | D | 62.75 to 180.5 |
| W | Wall reflected | Left | D | 164.875 to 282.625 |
| W | Return transmitted | Left | U | 259 to 376.75 |
| O | Spurious reflection | Left | U | 0 to 201 |
| W | Spurious reflection | Right | D | 196.25 to 318.625 |

Verify complete band coverage, rounded timing and full native shape.
Check the dispersion, cell averages, probe operation, wall conditions,
zero elevation and extended discharge means, and directional split to
`1e-10` in the relevant wave units. Perform the wall and native
observation checks at every saved time. Each passage must have a unique
interior directional absolute peak of at least `0.2 A`, a unique
interior autocorrelation maximum at zero lag, and finite nonzero
directional elevation, directional pressure and raw pressure reference
norms. Abstain if preflight or a required control fails.

The eligibility report records the peak and its time, correlation
support, signed elevation and envelope values at the window edges, and
the `0.2 A` contours for both analytical directions. Check clipping
by the directional envelope at each edge and overlap by where both
envelopes reach `0.2 A` at the same save. These are descriptive
observations on the fixed windows. Full-cadence complex probe signals
are available through the reference API.

## Signal gates and controls

Apply the unchanged Q12-C gates to every passage.

| Signal | Limit |
|---|---|
| Directional elevation absolute peak ratio | `[0.90, 1.10]` |
| Directional elevation relative L2 history error | `≤ 0.35` |
| Signed time lag | `≤ 1/8` of the index-49 carrier period in magnitude |
| Difference of largest signed raw saved depths | `≤ 0.10 A` |
| Difference of raw pressure RMS values | `≤ 0.05 ρg A` |
| Raw pressure relative L2 history error | `≤ 0.35` |

Find travel lag by the maximum unnormalized cross-correlation with both
directional signals cropped to the window and extended with zeros. Search
each integer save lag up to half the window length in both directions.
A zero series, equal maxima or a maximum at either search endpoint
fails. Report the full signed lag in seconds and index-49 carrier
cycles. Carrier projection phase is descriptive. In the two spurious
reflection windows, require the peak pointwise reference-subtracted
directional elevation to be at most `0.03 A`.
[U4 signal limits](patch-protocol.md#observations-and-gates).

Clean native O and W replays must pass every signal gate, with zero lags
and roundoff-scale spurious subtraction. Replay the Q12-C adverse
controls with the scaled windows and new carrier.

- In W zero the measured left-going U signal in the return window.
  Require both directional amplitude and history to fail while the
  outbound passages pass.
- In the outbound O window at D delay the measured directional signal by
  one index-49 carrier period rounded to the nearest save, with zero fill.
  Require rejection by a directional history or travel gate.
- Replace O bed pressure with the hydrostatic perturbation. Require
  rejection by a pressure gate.
- Replace O native discharge with a constant. Require directional
  amplitude and history to fail in both passages while raw elevation
  and pressure remain identical.
- In O at 60 s add the same native left-going mode 73 with amplitude
  `0.05 A`. Require the reflection gate to fail with the passage gates
  intact.

## Replay and evidence

Use Python and NumPy from the repository root. Each program writes JSON
to standard output and exits with failure if its checks fail.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -I -B scripts/research/detail_reference.py > validation/reports/research/detail-reference.json
python3 -I -B scripts/research/detail_scoring.py > validation/reports/research/detail-controls.json
```

The [reference](../../scripts/research/detail_reference.py) exposes
`grid(geometry)`, `times(geometry)`, `fields(x, t, geometry)`,
`probe_reference(geometry)` and `probe_components(geometry)`. The last
returns complex right and left components for each field in U, D order.
The [scorer](../../scripts/research/detail_scoring.py) exposes
`score_native(geometry, eta, q, pressure, time=times)` and
`observed_from_native(geometry, eta, q, pressure, time=times)`. All native
inputs must cover the complete grid at every frozen saved time. See the
[eligibility report](../../validation/reports/research/detail-reference.json)
and [control results](../../validation/reports/research/detail-controls.json).


## Candidate and decision frozen before replay

Use the [uniform symbols](../../scripts/research/uniform_packet.py) pinned
by the [second packet](packet-challenge.md#candidate-and-independent-cross-check).
Keep the same two-branch launch and native pressure. Require explicit
known zero shear, reject missing, nonzero or invalid shear, and refuse a
nonpositive energy coefficient, pressure gain or bed velocity transfer.
Check initial elevation and discharge throughout the grid to `1e-11`
in SI units. Reject a dropped return and a single perturbed pressure
sample in the independent comparison.

For both degrees and both geometries compare the native reduction with
a separate solution using direct vertical moments and stepwise midpoint
evolution. Check elevation, discharge, pressure and both directions, for
every save and both probes. Require agreement within `1e-10` of each
natural wave scale. Preserve complex Airy probes, candidate probe series
and raw field hashes. Require the previous Q12-C replay to reproduce
its report in the same environment. A comparison failure suspends
the verdict. Report every failing signal gate, including spurious
reflection. Eligibility requires all signal checks on both journeys.

For attribution only, recompute each degree with exact time propagation
in place of midpoint, then with exact horizontal differences and matching
cell launch in place of the staggered approximation, then with both
replaced. Retain the same observation and integration factors in every
case. As a separate diagnostic replace only the vertical column by
the analytical vertical solution at the staggered wavenumber. Retain
the time and horizontal discretisations for this diagnostic. Finally
recover the Airy answer with all three exact, independently of the
analytical scorer, to `1e-10` of each wave scale. Compare the same
passage errors. These replacements isolate counterfactuals whose effects
can interact. They cannot change the pass or fail decisions.

A cubic miss with a quintic pass identifies a useful uniform distinction.
It says nothing about where the extra detail must be placed, whether
it can be local or whether it saves work. A joint miss requires examining
the error sources before reconsidering either solver. A joint pass keeps
the cheaper qualifying uniform option in the comparison. Retain the
previous rejection of U4 in all cases.

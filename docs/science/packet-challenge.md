# Prospective uniform packet challenge

Q12-C tests the unchanged uniform cubic and quintic columns from `078c7eb`
against a new Airy packet and travel distance. Freeze the reference, windows,
scorer, clean replays, adverse controls and eligibility decision before any
candidate replay. Retain every outcome within the two-day diagnostic cap.
A passing signal result permits study of a transition. The fixed-patch
decision and delivery scope follow their existing records.
[Research plan](../plans/adaptive-physics.md#uniform-packet-challenge),
[U4 decision](patch-trial.md#decision-on-30-december-2026).

## Frozen inputs and observations

In SI units use `H = g = ρ = 1`, unit width, a flat slip bed at `z = -1`,
an atmospheric surface, zero shear, and inviscid linear motion without forcing.
Use period 128 m, `Δx = 1/16 m`, `Δt = 1/32 s`, binary64 and a saved cadence
of `1/8 s` including both endpoints. Geometry O is periodic on `[0,128)`
through 128 s. Geometry W has rigid slip walls at 0 and 64 m and runs
through 240 s. Use probes U at 20 m and D at 48 m.

The positive Fourier indices are 18 through 38 inclusive. For each index
`j`, use `k = 2πj/128`, carrier `k₀ = 2π·28/128` and
`ω = sqrt(g k tanh(kH))`. The unnormalized weight is
`exp(-0.5 ((k - k₀)/0.22)²)`. Normalize these positive weights `aⱼ` to sum
to `A = 0.001 m`. The reference elevation sums
`aⱼ cos(k(x - 10) - ωt)`. The same components give discharge when
multiplied by `ω/k` and gauge bed-pressure perturbation when multiplied by
`ρg/cosh(kH)`. In W add the image at `-x` to elevation and pressure
and subtract it from discharge. The finite sum includes all periodic and
image tails at every saved time. Initialize elevation and discharge from
the cell averages at launch. [Linear gravity-wave identities, Ellingsen and
Brevik, equations 6 to 10 and 19 to 27](https://arxiv.org/pdf/1311.1073).

For each harmonic, cell averaging multiplies by `sinc(k Δx/2)` with
`sinc(v) = sin(v)/v`. Each probe is the mean of the two adjacent saved
cell averages, introducing the factor `cos(k Δx/2)` at the probe face.
The scorer takes complete arrays of native elevation, discharge and
perturbation bed pressure, with a row for each saved time. The arrays have
shape `(1025, 2048)` for O and `(1921, 1024)` for W. Pressure comes from
the candidate reconstruction and is subject to the same probe operator.

The scorer applies a spatial FFT to each full native elevation and
discharge state, extending W with even elevation and odd discharge.
For each nonzero signed wavenumber `k` it forms
`(η̂ ± Q̂/c)/2`, with `c = sqrt(g tanh(|k|H)/|k|)`. Inverse transforms
give the two traveling components. The split uses every nonzero spatial
mode and records native and extended spatial means. A spatial mean of
discharge on the W half period can be physical.
[Independent decomposition and signal criteria](patch-protocol.md#observations-and-gates).

## Passage eligibility

| Geometry | Passage | Direction | Probe | Inclusive window (s) |
|---|---|---|---|---|
| O and W | Incident | Right | U | 0 to 50 |
| O and W | Outbound transmitted | Right | D | 40 to 115 |
| W | Wall reflected | Left | D | 105 to 180 |
| W | Return transmitted | Left | U | 165 to 240 |

Before scoring, verify the modal, cell-average, wall and zero-mean
identities and agree with the closed-form directions and probes to
`1e-10` in the relevant wave units. For each passage require a unique
interior directional absolute peak of at least `0.2 A`, a unique
interior autocorrelation maximum at zero lag, and finite nonzero
directional elevation and pressure reference norms for the normalized
errors. Abstain if these checks fail. Archive the peak and its time,
correlation support, edge values and the directional and opposite
complex envelopes. The `0.2 A` envelope contours in the eligibility
report describe clipping and overlap.

The reference directional peaks are `0.986 A` at 18.375 s at U and
`0.854 A` at 70.75 s at D outbound, followed in W by `0.687 A`
at 130.875 s at D and `0.598 A` at 180.125 s at U on the return.
The frozen windows satisfy the eligibility tests. They are partial
observations of a periodic wave. At the start of the return windows the
envelopes at D and U are already `0.239 A` and `0.472 A`. At U the
signed elevation at that edge is `-0.432 A`. The opposite image at D
in the outbound W window reaches an envelope of `0.508 A` late in the
window. The two images at U overlap late in the return window, with a
maximum simultaneous lower envelope of `0.237 A`. The score compares
directional quantities to their own analytical direction and raw
quantities to the full analytical superposition on the identical samples.
Whole-horizon histories at both probes and errors across those histories
are available as descriptive diagnostics. The passage verdicts apply
only to the named samples.

## U4 signal gates and controls

In every eligible passage apply the [U4 signal limits](patch-protocol.md#observations-and-gates).

| Signal | Limit |
|---|---|
| Directional elevation absolute peak ratio | `[0.90, 1.10]` |
| Directional elevation relative L2 history error | `≤ 0.35` |
| Signed time lag | `≤ 1/8` of the challenge carrier period in magnitude |
| Difference of largest signed raw saved depths | `≤ 0.10 A` |
| Difference of raw pressure RMS values | `≤ 0.05 ρg A` |
| Raw pressure relative L2 history error | `≤ 0.35` |

For travel, maximize unnormalized cross-correlation with both signals
cropped to the named window and zero extended. Search every integer output
lag up to half the window length in both directions. Report the full signed
lag in seconds and in cycles of the new carrier. A zero series, equal
maxima or a maximum at the edge of the search fails. The signed carrier
projection phase is descriptive.

The spurious-direction limit is `0.03 A` in peak pointwise
reference-subtracted elevation. Apply it to left-going U in O from 0 to
128 s, and right-going D in W from 125 to 203 s. The W reference in that
direction reaches `0.00981 A` in the test window. Both left-going return
passage rows must also meet the signal gates.

Run the clean O and W controls and require all signal gates and zero lags
with roundoff-scale spurious subtraction. Before any candidate replay,
the adverse controls must reject the absent W return at U, a zero-filled
one-carrier delay at D in O, and substitution of hydrostatic O bed pressure.
Constant O discharge must fail directional amplitude and history with
unchanged raw elevation and pressure. An additional O native left-going
mode outside the launch spectrum must fail the reflection gate with the
passage gates intact. Retain the control verdicts. The trial measures
signals from uniform columns. Its evidence is limited to this packet,
these geometries and the declared observations.

## Replay

From the repository root with Python and NumPy, produce the reference,
eligibility and analytical control reports on standard output.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -I -B scripts/research/challenge_reference.py
python3 -I -B scripts/research/challenge_scoring.py
```

The [reference](../../scripts/research/challenge_reference.py) exposes
`fields`, `times`, `grid` and `probe_reference`. The
[scorer](../../scripts/research/challenge_scoring.py) exposes
`score_native(geometry, eta, q, pressure, time=times)` for structured
signal results and `observed_from_native` for full probe and mean histories.

See the [eligibility report](../../validation/reports/research/packet-reference.json)
and [control results](../../validation/reports/research/packet-controls.json).

## Candidate and independent cross-check

Lock the [unchanged uniform symbols](../../scripts/research/uniform_packet.py)
from `078c7eb0cc57387671fbf79ba4989beda6033188`. Evaluate both odd degrees
3 and 5, in this order, without changing the horizontal difference, launch,
pressure reconstruction or midpoint step. No other degree is eligible.
Require explicit known zero shear. Refuse missing, nonzero or invalid shear.
The same initial elevation and discharge must be reproduced to `1e-11`
in SI units at every cell. Apply the observation operator to all saved
native cell averages. The old U4 packet remains a regression case.

Verify the motion separately by direct integration of the polynomial
moments and a step-by-step midpoint recurrence. Compare against the
candidate's saved raw elevation, discharge, pressure and both directions
at both probes at every save. Require the maximum discrepancy in each
field to stay below `1e-10` of its natural wave scale. This is the U4
analytical identity tolerance, distinct from physical error. Reject an
injected change to one pressure sample and an omitted return. Archive
digests of native histories and retain the full probe series outside Git.
A missing or inconsistent cross-check makes the diagnostic inconclusive.

A column must pass all passage and reflection gates in both geometries to
warrant further study. Report each outcome separately, including failures.
A favourable result concerns only the declared spectrum and windows.
This analytical calculation exercises neither the work at a transition
nor the cost of evolving one state. It cannot establish that local
enrichment is useful, that the physical model is validated or that an
error request can be guaranteed for a general study.

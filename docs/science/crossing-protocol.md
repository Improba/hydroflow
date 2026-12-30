# Crossing-band uniform packet protocol

Q12-R adds a third packet at wavenumbers disjoint from Q12-C and Q12-H.
Freeze the Airy reference, windows, eligibility and signal controls
before candidate replay. Apply the original signal gates to the reduced,
cubic and quintic uniform columns. The three packet journeys are required
by the [reduced vertical space research plan](../plans/adaptive-physics.md#reduced-vertical-space).
Retain the original [Q12-C](packet-challenge.md) and [Q12-H](detail-protocol.md)
references and scores.

## Frozen inputs and observations

Use the Q12-C unit-depth, unit-gravity, unit-density, unit-width linear
still-water setup with zero shear. O is periodic on `[0,130)` m. W spans
`[0,65]` m with rigid slip end walls. The launch position is 10 m. Probe U
is at 20 m and D is at 48 m. Use binary64 native cell averages with
`Δx = 1/16 m` and `Δt = 1/32 s`. Save every `1/8 s`, including launch and
the final step. Pressure is the gauge bed-pressure perturbation.

Use positive modes 37 through 49 inclusive with `k = 2πj/130`. The carrier
is index 43, the index nearest `kH = 2.1`. Normalize the positive Gaussian
weights of width `0.22 m⁻¹` around the carrier to sum to `A = 0.001 m`.
Each Airy harmonic has `ω = sqrt(g k tanh(kH))`. The discharge and bed
pressure gains relative to elevation are `ω/k` and `ρg/cosh(kH)`.
Evaluate the right-going phase as `k(x − 10 m) − ωt`. In W evaluate
the image at `−x`, add its elevation and pressure, and subtract its
discharge. Retain the full periodic and image tails at every save.

The exact native cell average multiplies each harmonic by
`sinc(k Δx/2)` with `sinc(v) = sin(v)/v`. A probe averages its two
adjacent native cells. This multiplies the cell-averaged harmonic by
`cos(k Δx/2)`. Apply the same observation to elevation, discharge and
bed pressure. Compute both directional elevations from full native
elevation and discharge. In W extend elevation evenly and discharge
oddly. At each nonzero Fourier wavenumber use
`c = sqrt(g tanh(|k|H)/|k|)` and split elevation as
`(η̂ ± q̂/c)/2`. Retain native and extended means as diagnostics,
including the physical native half-domain discharge mean in W.

## Save windows and eligibility

Compute the Airy carrier group speed as
`c_g(k) = g [tanh(kH) + kH/cosh²(kH)]/(2ω)`.
Multiply the original Q12-C window edges and horizons by the ratio of
group speeds at index 28 on the 128 m period and at index 43 on the
130 m period. The wall is one metre farther from both probes, adding
two metres to the reflected path. At both ends of each W return window
and of the W spurious-reflection window, and for the W horizon, add
`2 m/c_g(k₄₃)` after scaling. Round each resulting value once to the
nearest save, with ties to even save indices.

| Geometry | Passage | Direction | Probe | Inclusive window (s) |
|---|---|---|---|---|
| O and W | Incident | Right | U | 0 to 70.125 |
| O and W | Outbound transmitted | Right | D | 56.125 to 161.375 |
| W | Wall reflected | Left | D | 152.5 to 257.625 |
| W | Return transmitted | Left | U | 236.625 to 341.875 |
| O | Spurious reflection | Left | U | 0 to 179.5 |
| W | Spurious reflection | Right | D | 180.5 to 290 |

O ends at 179.5 s with 5,744 steps, 1,437 saves and 2,080 native cells.
W ends at 341.875 s with 10,940 steps, 2,736 saves and 1,040 native cells.

Verify the mode indices, nearest carrier, disjoint wavenumbers, time
rounding and complete native grids. Check the dispersion, cell averages,
probe operation, directions, wall conditions, zero elevation mean and
zero extended discharge mean to `1e-10` in the relevant wave units.
Check the wall conditions and native observation at every saved time.
Each passage requires a unique interior directional absolute peak of
at least `0.2 A`, a unique interior autocorrelation maximum at zero lag,
and finite nonzero directional elevation, directional pressure and raw
pressure history norms. Record the signed elevation and envelope at the
window edges, both directions' `0.2 A` contours, and simultaneous envelope
support as diagnostics on the fixed windows.

## Signal gates and controls

Apply the unchanged [Q12-C gates](packet-challenge.md#u4-signal-gates-and-controls).

| Signal | Limit |
|---|---|
| Directional elevation absolute peak ratio | `[0.90, 1.10]` |
| Directional elevation relative L2 history error | `≤ 0.35` |
| Signed time lag magnitude | `≤ 1/8` of the index-43 carrier period |
| Difference of largest signed raw saved depths | `≤ 0.10 A` |
| Difference of raw pressure RMS values | `≤ 0.05 ρg A` |
| Raw pressure relative L2 history error | `≤ 0.35` |
| Peak pointwise reference-subtracted directional elevation in a spurious-reflection window | `≤ 0.03 A` |

For lag, take the maximum unnormalized cross-correlation with both
directional histories cropped to the window and extended with zeros.
Search integer save lags through half the window length in both
directions. A zero series, equal maxima or a maximum at either search
endpoint fails. Report signed lag in seconds and carrier cycles.
Carrier projection phase is descriptive.

Clean native O and W replays must pass every signal gate, with unique
zero lags and roundoff-scale spurious subtraction. Replay the Q12-H
adverse controls with the new geometry, windows and carrier.

- Zero the W left-going U signal across the return window. Require
  directional amplitude and history failures with both outbound
  passages passing.
- Delay the O outbound D directional elevation by one carrier period
  rounded to the nearest save, with zero fill. Require a directional
  history or travel failure.
- Use hydrostatic O bed pressure. Require a pressure failure.
- Replace O native discharge with a constant. Require directional
  amplitude and history failures in both passages while raw elevation
  and pressure remain identical.
- At 60 s in O add the native left-going mode 73 with amplitude
  `0.05 A`. Require a spurious-reflection failure with all passage
  gates passing.

Abstain on an ineligible reference or a failed control.

## Replay and evidence

Run both scripts from the repository root with Python and NumPy. Each
writes JSON to standard output and exits with failure if its checks fail.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python3 -I -B scripts/research/crossing_reference.py > validation/reports/research/crossing-reference.json
python3 -I -B scripts/research/crossing_scoring.py > validation/reports/research/crossing-controls.json
```

The [Airy reference](../../scripts/research/crossing_reference.py) provides
`grid(geometry)`, `times(geometry)`, `spectrum()`,
`fields(x, t, geometry)`, `probe_reference(geometry)` and
`probe_components(geometry)`. The last returns complex right and left
components for each field in U, D order. The
[scorer](../../scripts/research/crossing_scoring.py) provides
`observed_from_native(geometry, eta, q, pressure, time=times)` and
`score_native(geometry, eta, q, pressure, time=times)`. All native
inputs must cover the complete grid at every frozen saved time.
See the [eligibility report](../../validation/reports/research/crossing-reference.json)
and [control results](../../validation/reports/research/crossing-controls.json).

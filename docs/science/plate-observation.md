# What the FloWave plate can test

**Withhold scores.** The [laboratory eligibility check](../plans/adaptive-physics.md#laboratory-load-eligibility)
identifies a possible test of the load given a measured surface wave.
The installed force response and its uncertainty remain unresolved.
The records alone also leave incident forcing and relative sample timing
underdetermined. This technical note leaves U4 rejected and U5 deferred.

## Physical observation

In the [FloWave empty-tank data](https://doi.org/10.7488/ds/3120),
`WG4` (column 4, mm) measures surface elevation above the centre of a
horizontal, flush plate in 2 m of water. Convert to metres. The force
plate reports `Fz` (column 3, N) after zeroing while submerged. A still
water tare removes a constant load. The wave signal includes the change
in hydrostatic head as well as the correction from vertical acceleration.

Read [Gabl et al. (2021), §2.1, Figs. 2a and 3c, Tables 1, 5 and 6](https://www.mdpi.com/2306-5729/6/10/103)
with tank +x pointing up the plan and +y to the left. The plate centre
is at (−1.642, −0.552) m. The 0.508 m side runs at α = +22.5° from
+x towards +y, the 0.464 m side perpendicular to it. This is a reading
of the dimensioned drawing. The gauge offsets in Table 1 follow tank
axes. The authors already transformed the force channels into that
frame. Rotate the footprint once and leave the vertical channel alone.

## From a surface mode to a force

Assume small gravity waves in an inviscid, incompressible fluid with
irrotational motion, no background current or shear, a flat impermeable
bed and constant atmospheric pressure. Take z upwards from still water,
depth H and density ρ. For a horizontal wavevector K of magnitude k,
use the real part of each amplitude times `exp(i(K·r − ωt))`, with r
measured from the plate centre. Let a be the complex elevation there.
The potential amplitude Φ solves Laplace's equation with no bed flux
and linear surface conditions.

    Φ″ − k²Φ = 0,    Φ′(−H) = 0
    −iω Φ(0) = −g a,    Φ′(0) = −iω a
    Φ(z) = (g a / iω) cosh(k(z+H)) / cosh(kH)
    ω² = g k tanh(kH).

Linear Bernoulli gives the bed pressure change at the centre in Pa,
`iρω Φ(−H) = ρg a sech(kH)`. The hydrostatic contribution `ρg a` is
already included. To obtain the downward force D on the top face, let
L and W be the long and short sides, with orthogonal unit vectors u
and v along them. Integrate the spatial exponential in each coordinate.

    sinc(q) = sin(q)/q,    sinc(0) = 1
    ∫[−L/2,L/2] exp(i s K·u) ds = L sinc(L K·u / 2)
    B(K) = sinc(L K·u / 2) sinc(W K·v / 2)
    D̂ = ρg LW a sech(kH) B(K)      [N].

For propagation at angle θ from +x towards +y the projections are
`k cos(θ−α)` and `k sin(θ−α)`. A gauge displaced by d from the centre
samples `a exp(i K·d)` for that mode. Remove that phase before
applying the transfer. Uniform pressure gives force
equal to pressure times area. A full projected wavelength across either
side gives cancellation. Dividing by area returns an average pressure.

With z up, water on the top face contributes `−D` vertically. A reaction
has the opposite sign. The [methods, §2.1 and §4](https://www.mdpi.com/2306-5729/6/10/103)
describe a custom top plate with a perimeter gap. They do not establish
which load polarity the files report or bound contributions from pressure
below the plate, mounting or channel coupling. Equating `Fz` to `±D`
requires an independent sign check and an installed response calibration
or bounds on these effects. For example, an unknown instrument gain
multiplies the pressure transfer. One observed load-to-elevation ratio
cannot identify both factors.

## Independence of a future test

- **Conditional load.** Use the surface array alone to establish the
  wave field, keeping `Fz` unseen. At one frequency opposite travelling
  modes have identical B and k, so their summed centre elevation suffices
  for the ideal load even with collinear reflection. It cannot separate
  the two amplitudes. Other directions generally give different B.
  Then sum the individual loads and require an identifiable directional
  decomposition or bound the ambiguity. Avoid ratios near surface nodes.
  A test conditioned on WG4 cannot validate WG4 or travel time to it.
  Inferring k from a dispersion law makes that law an assumption.
- **Incident forcing.** To test propagation, obtain calibrated paddle
  histories and boundary conditions, or resolve incoming waves from
  separate gauges with uncertainty and independent reflection checks.
  Reserve downstream gauges and force for evaluation. The requested
  0.03 m amplitude supplies neither local amplitude nor phase. Use the
  generated frequencies in [Table 2](https://www.mdpi.com/2306-5729/6/10/103)
  for ETA and ETB. Table 3 gives only a requested frequency for ETC.
- **Wall return.** The circular tank has generating and absorbing
  paddles. Incidental reflection supplies no prescribed rigid-wall
  packet return. The 32 s repeat describes the forcing sequence.

## What the archive establishes

Rebuild the [inventory](../../validation/reports/research/flowave-inventory.json)
using the [offline inspection steps](../data/sources.md#10-flowave-wave-elevations-and-bottom-loads).
Compare the result with `cmp`. The report records file sizes and digests,
instrument fields and units, and sample counts against nominal values.
Condition labels follow the experiment design. The two nominally quiet
runs are controls, with no waves and zero drive.

| Captures | Runs | Surface rows | Force rows | Velocity rows |
|---|---:|---:|---:|---:|
| 80 s, waves with or without current, except ETG0001 | 61 | 10,237 | 20,480 | 8,000 |
| 80 s, ETG0001 | 1 | 10,237 | 40,960 | 8,000 |
| 300 s, current only or quiet | 12 | 38,397 | 76,800 | 30,000 |

All 74 runs have three measurement tables. The surface counts differ
from duration times nominal rate by three rows throughout. Set aside
ETG0001. Its force count is twice the nominal value. Neither a doubled
sampling rate nor a duplicated record can be inferred from that fact.

## Remaining requirements

[Sections 2 to 4 of the methods](https://www.mdpi.com/2306-5729/6/10/103)
give a common trigger, 128 Hz gauges, 256 Hz force and 100 Hz velocity.
The wave capture lasts 80 s with 64 s of drive. The gauge and force
tables lack timestamps. The gauge count falls three samples short of
the nominal duration. Neither the location of that difference nor
inter-channel latency and drift follow from the trigger. A relative
time error Δt introduces a phase error of magnitude `ω|Δt|` radians.
At a single frequency a half-period shift mimics a polarity reversal.
Do not align by matching peaks or repair the counts. Even an unsigned
amplitude test needs a demonstrably stable common interval. Bound the
ramp and reflection arrivals separately for each run.

The authors report gauge accuracy better than 1 mm and quote plate
hysteresis and nonlinearity each at ±0.2% of full scale (vertical
capacity 1000 N), with cross-talk below 2%. These specifications leave
the uncertainty of a harmonic amplitude and phase open. Section 3.1
reports decreasing signal relative to noise at higher frequencies.
Use the quiet ETD0001 and ETD0012 controls only to check noise and
drift. Include calibration, geometry, density, depth, timing, residual
motion, model
assumptions and finite-window effects in the uncertainty budget.
Zero drive RPM in ETA, ETB and ETC cannot establish a zero-shear
profile. The velocity probe samples one point away from the plate,
0.2 m below still water, and §3.2 reports seeding problems. Exclude
current runs from this at-rest derivation.

Before any comparison, freeze a separate protocol with independent
inputs, held-out channels, eligible runs and windows, processing,
uncertainty bounds, observability checks and numerical decision limits.
Abstain wherever the necessary evidence is missing. Never select a
polarity, gain, delay or window from agreement with the target loads.

## Synthetic check

The [plate check](../../scripts/research/check_plate.py) uses the nominal
long edge as its first axis. It integrates a complex travelling wave in
tank coordinates by tensor Gauss quadrature over a rotated rectangle.
It compares the normalized load with the analytic expression at five
wavenumbers and five angles. Reversing the wave leaves the result
unchanged. The zero wavenumber case is the limit for a uniform load.

A separate control superposes two plane waves of opposite amplitude,
one along each plate edge. Their surface elevations cancel at the
centre but the integrated bed load remains nonzero. Even a perfect
reading at the centre cannot determine the load for an unknown mixture
of directions. The [computed controls](../../validation/reports/research/plate-controls.json)
use a numerical tolerance only. They neither read experimental samples
nor set any acceptance bound on instrument error.

Reproduce with Python and NumPy 2.6.0 from the repository root.

```sh
python -I -B scripts/research/check_plate.py
```

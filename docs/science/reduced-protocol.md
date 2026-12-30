# One fixed vertical subspace across three spectra

The [reduced column](reduced-column.md) uses exactly two independent
coefficients. The shape paired with the surface discharge has one fixed
ratio of higher terms, chosen algebraically. Its full energy and pressure
match the quintic at one staggered wavenumber. This identity gives no
uniform guarantee. In particular the long-wave behaviour must be checked.
The [plan](../plans/adaptive-physics.md#reduced-vertical-space) fixes the
space before the new packet or any candidate measurements.

## Inputs and sequence

Freeze this protocol, the column, the analytical references, eligibility,
controls and scorers before evolving the candidate.

1. Reproduce the [lower](packet-challenge.md) and [higher](detail-protocol.md)
   reports byte for byte, including the original cubic and quintic signal
   outcomes. Keep their comparison against independently computed fields.
   Use the [new crossing packet](crossing-protocol.md) as the prospective
   challenge. It straddles the original lower cut on a different period.
   The 130 m and 128 m harmonic indices cannot yield the same positive
   wavenumber in these bands. Equality requires the new index to be a
   multiple of 65 and the old one a multiple of 64.
2. Run the cubic, quintic and reduced column on the same initial conditions
   and observations for each packet. There are two geometries per packet.
   Refuse missing, non-real, Boolean, nonfinite or nonzero shear. Use the
   original staggered difference and midpoint step. Recover endpoint
   pressure from the spatial operator. Keep both discrete launch branches
   and the wall image. Use all saved native cells. Do not prescribe a
   direction or remove tails in the scored observations.
3. Separately replay the [original U4 packet](patch-protocol.md) as a
   regression with its own launch, probes, windows and scoring. Compare
   both uniform polynomial histories with the prior [diagnostic](uniform-packet.md)
   and retain every missed check. No budget or patch decision is repeated.
   Report this regression separately. A failure remains an explicit
   obstacle to claiming general use.

## Checks and decision

For each geometry and space check the native cell elevation and discharge
against the prescribed launch. Independently integrate the polynomials,
advance a midpoint recurrence and compute every saved U and D probe
directly. Compare elevation, discharge, instantaneous bed pressure and both
directions in the same natural scales as the earlier packets. Verify that
altering the final pressure sample is detected. Require maximum differences
at most `1e-10` in wave scales, exact saved times and finite complete
coverage. Require the previous signal decisions for each historical
control. Archive full probe files in the Q12-P row order and retain
digests for the native fields and scripts.

Use all the original passage and reflection gates. No favourable result
is required of either comparator. Abstain on any inconclusive reference,
missing control, verification failure or regression disagreement between
implementations. Reject the reduced representation if either bed transfer
is nonpositive inside the specified band or any signal gate fails for
any of the three packet experiments. The κ = 6 sign check is an adverse
observation outside the band. It cannot qualify shorter waves.

A pass would justify measuring actual computational work against the
least expensive qualifying uniform alternative. Counting coefficients
alone cannot establish savings. The study is linear, fully wet, flat,
inviscid and at rest. It makes no claim about nonlinear evolution, dry
cells, shear, observational accuracy, mixed spaces or a moving refinement
decision. The failed U4 study stands. U5 remains deferred.

## Frozen records

Run the [preflight](../../scripts/research/reduced_preflight.py) with
the [same environment](region-results.md#checks-and-reproduction). It
compares the new reference and scorer with the frozen
[eligibility](../../validation/reports/research/crossing-reference.json)
and [scoring controls](../../validation/reports/research/crossing-controls.json).
Compare its standard output with the
[column and control record](../../validation/reports/research/reduced-controls.json).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python -I -B scripts/research/reduced_preflight.py
```

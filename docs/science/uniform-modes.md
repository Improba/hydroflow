# Uniform vertical modes on one CPU

This U3 research trial tests one [piecewise-linear closure](vertical-closure.md)
against the [frozen protocol](vertical-protocol.md). The geometry is a flat,
fully wet channel with a prescribed signed linear current. The waves are
infinitesimal. Neither the production solver nor the Studio uses this prototype.

## Frozen choices

- [Column solver](../../scripts/research/column_mode.py). Use real binary64
  with `g=H=1`. Assemble the linear finite-element stiffness plus the consistent
  mass multiplied by the squared horizontal symbol. Set the shape to zero
  at the bed and one at the surface. Eliminate the positive definite interior
  block by a tridiagonal direct solve without pivoting. Order one has no
  interior unknown. Use 1, 2, 4 and 8 equal vertical intervals.
- With upward reactions `R` at the surface and `b` at the bed, the intrinsic
  speeds satisfy `R c² + s c = 1`. Compute the larger magnitude root without
  cancellation and the other by the product. Score the positive intrinsic
  root continued from rest, with `ω=k_eff (s/2+c)` and pressure transfer
  `(c+s)c b`. Refuse missing signed shear. Use the independent vertical
  integral for pressure traces and the horizontal momentum pressure for
  layer fluxes. Check their mean defect, the flux balance, the energy
  identity and the two real modes. Residuals are absolute in the scaled
  equations except for the scorer's scaled dispersion balance.
- Apply `k_eff=k` for continuous space and `k_eff=k sin(2π/n)/(2π/n)`
  for a centered derivative on `n` cells per wavelength, including in
  the controls. Use the exact semidiscrete frequency in time. Hold the
  grid at 128 and sweep 32, 64 and 128 at order eight. The hydrostatic
  reduction (0) and depth-averaged Serre-Green-Naghdi control (-1) both
  omit the signed profile. The hydrostatic control tests the linear D1
  limit. A complete finite-volume step is a separate U4 check.
- [Scoring program](../../scripts/research/measure_modes.py). Apply both
  limits per row, retaining unwrapped phase at `8π`. Select the lowest
  fixed order passing all rows in both primary tables. Run a single
  thread pinned to one logical CPU. Warm up once per configuration, then
  take the median of five batches of 25 repeats of the full 128-cell
  suite. Include assembly, both modes, checks and output in every call.
  Measure peak Python allocation separately with `tracemalloc`. This
  excludes interpreter startup, external scoring and the resident process.
  There are no pressure iterations, device transfers or error estimates.

## Development

The nine development pairs admitted orders four and eight in both tables.
An invalid full-suite pin was rejected before scoring. The six remaining
pairs are reserved for the committed solver and settings above.

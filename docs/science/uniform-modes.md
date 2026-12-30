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

## Frozen replay and decision

Advance **one piecewise-linear candidate** to the fixed-patch experiment.
Four is the lowest uniform order that met both requests in both tables.
It is a comparison setting for U4, not a layer count for production.
The [full measurement](../../validation/reports/research/uniform-modes.json)
includes all failures, both roots, input digests, reference and adverse
control replays, and a lowest passing order for every pair.

Maximum errors over 15 pairs are in unwrapped cycles for phase and in
units of `ρg|η̂|` for pressure. Limits are 0.125 and 0.05 respectively.
The count is the number meeting both requests at 128 cells.

| Configuration | Continuous phase | Continuous pressure | 128 phase | 128 pressure | Count |
|---|---:|---:|---:|---:|---:|
| Hydrostatic | 3.398754 | 0.852046 | 3.395542 | 0.852046 | 3 |
| Depth-averaged dispersive | 1.435962 | 0.206373 | 1.436863 | 0.206078 | 7 |
| 1 interval | 0.437196 | 0.153400 | 0.437225 | 0.153027 | 9 |
| 2 intervals | 0.128996 | 0.026411 | 0.129370 | 0.026165 | 14 |
| 4 intervals | 0.033806 | 0.006060 | 0.034290 | 0.005829 | 15 |
| 8 intervals | 0.008555 | 0.001483 | 0.009068 | 0.001255 | 15 |

In each primary table, nine rows first passed at one interval, five at
two and one at four. At `k=2, s=-0.5` two intervals missed the phase
limit despite sufficient pressure accuracy. No row required eight.
All eight missing-sign probes were refused. Both branches passed the
identity checks. The worst residual over the trial was below `1.5e-14`.
The hydrostatic reduction at rest passed and all three adverse controls
failed as required.

Holding order eight and increasing the grid from 32 to 64 to 128 cells
gave maximum phase errors of 0.036438, 0.012330 and 0.009068 cycles.
Pressure errors were 0.003393, 0.000570 and 0.001255. The intermediate
grid's lower error illustrates why a single grid difference cannot
stand in for an independent reference.

Only orders four and eight met the same two requests everywhere.
On one logical CPU of the Core Ultra 7 155H under CPython 3.12.3, the
median times per solve were 15.58 and 26.13 microseconds respectively.
Peak traced incremental allocations were 368 and 408 bytes. Both made
375 direct solves per timed batch. The machine was shared with the
public Studio assessment. These short measurements cannot predict
time per simulation step, spatial pressure work or GPU performance.

## Reproduction

In a clean detached worktree at the exact revision below on Linux with
Python 3.11 or later, run from its root.

```sh
python3 -I -B scripts/research/measure_modes.py --all --pin 43448dd5dfe7cee6ba75b26306851ba388cf0970
```

Check `complete` and `candidate_qualifies` separately. A complete report
can record a failed experiment. Timings and allocation counts can vary.

This test prescribes the shear and uses uniform order. It cannot establish
that changing the representation locally conserves a wave, preserves the
return signal or saves time. U4 must test these conditions before making
any claim about local refinement.

# Shallow water everywhere, more physics where it matters

**Prototype result, 30 December 2026.** One state can carry both levels of
physics and change level by place and time. On two smooth cases it reproduces
the run enriched everywhere for a fraction of its cost. The comparison is
between models. A first [comparison with flume measurements](#against-flume-measurements)
fails behind a submerged bar.

## Why earlier trials could not answer

They compared pressure solves over the whole channel with slightly smaller
pressure solves over the whole channel. In the [mixed trial](mixed-results.md)
the layout kept 14,849 of 16,384 coefficients, 90.6% of them, which left little room for a
10% time saving. The useful comparison is plain shallow water over most of a
valley, with a pressure solve on a small part of it.

## Formulation

Each cell stores depth, both horizontal momenta and vertical momentum. All cells
use the same second-order shallow-water balances. Enriched cells add a bed
pressure q, linear in height, that enforces `h div(u)/2 - u.grad(b) + w = 0`. The
force on the water is the transpose of that constraint. Removing the unknowns q
in a cell returns shallow water there, with no transfer between two states.

The pressure operator behaves like `1 - (h/2)² Laplacian`. Its reach is about
half a depth, which is why a local solve is enough. With no enrichment the wave
speed is hydrostatic. With enrichment on flat ground it is
`sqrt(gh / (1 + (kh)²/4))`.

The adaptive rule enriches cells where the neglected vertical acceleration
exceeds a chosen fraction of g, plus a margin of three depths.

## Results

Errors are relative L2 differences from the run enriched everywhere, over the
four probes at and behind the obstacle. Times are single runs on one thread
of a shared two-core cloud machine.

| Case | Run | Enriched cells | Error | Time (s) |
|---|---|---:|---:|---:|
| 1D bar, 1 m cells | Shallow water | 0 | 2 to 27% | 1.5 |
| | Adaptive, 0.002 g | 9% | 2 to 5% | 3.7 |
| | Everywhere | 100% | reference | 22.9 |
| 2D shoal, 4 m cells | Shallow water | 0 | 4 to 13% | 19.2 |
| | Adaptive, 0.0005 g | 7% | 2% | 25.0 |
| | Everywhere | 100% | reference | 88.7 |

- **Speed of standing waves** matches the formula above within 0.0001 of the
  hydrostatic speed at kh = 0.5, 1 and 2. Against exact linear waves the enriched
  model is 0.9%, 2.5% and 1.8% too fast. Shallow water is 4%, 15% and 44% too fast.
- **Reflection from the boundary of a region** on flat ground is 0.13% of the
  incident wave.
- **Return after a wall.** The adaptive run stays within 4 to 7% on the way back.
  Shallow water is off by 34 to 41%.
- **Volume** drifts by less than 1e-13. A lake at rest stays below 1e-13 m/s.
- **Finer grid.** With 0.5 m cells in 1D the errors stay between 2 and 5.4%.

**Rule fixed beforehand.** The upstream limit of 1% was missed, at 1.1 to 1.8%.
Shallow water alone shows the same difference because it does not disperse the
incoming wave. The 5% error limit held in 2D and was exceeded at one probe on
the fine 1D grid (5.3%). The 2D pressure solver first stalled on a
checkerboard mode. A second-order penalty fixed it before the 2D comparison.

## Against flume measurements

Regular waves over a submerged bar (Dingemans 1994, case A, measured at Delft),
scored by `check_flume.py` with a rule fixed before the first run. The error is
relative to the measured signal, at gauges 1 to 6 along the flume.

| Run | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---:|---:|---:|---:|---:|---:|
| Shallow water | 0.18 | 0.38 | 0.93 | 1.14 | 1.19 | 0.98 |
| Enriched everywhere, one layer | 0.11 | 0.12 | 0.23 | 0.94 | 1.36 | 1.43 |

**The rule is not met** at gauges 4 to 6, on and behind the bar. The first two
harmonics have amplitudes close to the measured ones there. Their phases are
wrong. The cause is open. The adaptive run did not finish within its time limit,
so the second part of the rule is untested.

## Limits

Smooth, fully wet, frictionless waves with one pressure unknown per column.
Untested: breaking, dry fronts, friction, strong shear and flow over steep
structures. A free surface that overturns has no single depth, so jets, falling
sheets and flow under gates stay outside this family. A wave train that stays
short over the whole domain needs enrichment everywhere and gains nothing.

The production engine is first order. In the 1D case, first-order fluxes erase the
wave train behind the bar and lower its last peak from 1.07 to 0.77 m. Second
order is a prerequisite.

## Reproduce

```sh
rustc --edition 2024 -O -C target-cpu=native scripts/research/unified/main.rs -o .work/unified
.work/unified bar full .work/bar-full
.work/unified bar adapt:0.002 .work/bar-adapt
.work/unified shoal adapt:0.0005 .work/shoal-adapt
```

Each run prints its cost and writes the water level at the probes. Background
literature is in the [adaptable accuracy note](precision-adaptable.md).

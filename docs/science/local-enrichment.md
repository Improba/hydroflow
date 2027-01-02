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

The licence of these measurements is not established. They are kept outside the repository,
which holds only the errors below and the geometry, wave period and gauge positions.
Without a licence, the [data manifest](../../data/manifest.toml) has no entry for them.

| Run | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---:|---:|---:|---:|---:|---:|
| Shallow water | 0.18 | 0.38 | 0.93 | 1.14 | 1.19 | 0.98 |
| Enriched everywhere, one layer | 0.11 | 0.12 | 0.23 | 0.94 | 1.36 | 1.43 |

**The rule is not met** at gauges 4 to 6, on and behind the bar. The waves arrive
too early there. Two separate causes were found on 31 December 2026.

**The time step was first order.** Each stage was projected and then averaged, so the
pressure acted with the geometry of a later time. The pressure now follows a
trapezoidal rule, and the final state satisfies the constraint. The table gives the
error against a potential-flow solver that shares no code with the prototype.

| Layers and cells | 4 | 5 | 6 |
|---|---:|---:|---:|
| 4 layers, 5 cm, before | 0.09 | 0.41 | 0.62 |
| 4 layers, 2.5 cm, after | 0.04 | 0.05 | 0.04 |
| 2 layers, 2.5 cm, after | 0.10 | 0.18 | 0.26 |
| 1 layer, 2.5 cm, after | 0.62 | 0.84 | 1.32 |

**The measurements differ from potential flow.** With the published geometry that solver
misses the measurements by 0.36, 0.59 and 0.70 at gauges 4 to 6. The four-layer
model gives 0.34, 0.56 and 0.67. A second potential solver shows the same lead at
gauge 4. Grid, slope limiter and return current do not explain it. About 1 cm less water
over the crest would remove most of it at gauge 4. Nothing documents such a difference,
so no parameter was changed. The cause in the flume is open.

A single layer is not accurate enough behind the bar. Where the pressure region moves,
the new pressure takes 0.55 of the step instead of 0.5. At 0.5 the pressure rang and the
region tripled in size. The scheme is therefore slightly off second order there.

## Fewer layers for the same accuracy

The mean vertical velocity of a layer misses the kinetic energy of its variation inside
the layer, so waves run too fast. Multiplying the vertical inertia corrects most of it.
The factor is fitted to the frequency of Airy waves, never to the measurements.

| Layers | Factor | Fitted up to | Largest frequency error, before and after |
|---|---:|---|---|
| 1 | 1.127 | k h = 2 | 2.8%, 1.3% |
| 2 | 1.018 | k h = 4 | 0.7%, 0.4% |

At Delft the errors against potential flow at gauges 4 to 6 become 0.05, 0.08 and 0.13
with two layers and 2.5 cm cells, for half the time of four layers. With one layer they
become 0.28, 0.34 and 0.56. One layer stays too crude behind the bar.

On the smooth 1D bar, against four layers, at the last three probes:

| Run | Errors | Time (s) |
|---|---|---:|
| Shallow water | 15, 19, 29% | 2.5 |
| One layer, adaptive | 9, 13, 18% | 7.3 |
| One layer, adaptive, factor 1.127 | 8, 9, 11% | 6.5 |
| One layer everywhere, factor 1.127 | 5, 5, 8% | 30.0 |
| Two layers everywhere, factor 1.018 | 1, 1, 2% | 11.5 |

The layered runs use a direct solver that exists in 1D only, so their times do not carry
over to 2D. Unequal layer thicknesses bring no gain. The factors are off by default
(`INERTIA`).

## Two layers in 2D

The prototype now takes two equal layers per enriched column in 2D (`LAYERS=2`), with the
moving region, breaking, friction and dry fronts. The mean flow keeps its equations. A cell
that leaves the region drops the difference between its layers.

It matches the 1D two-layer solver within 0.1% on the smooth bar and gives the same result
along either axis. On the 2D shoal, 4 m cells, against two layers everywhere, at the last
four probes. Times are single runs on one thread, on a loaded machine: read them as orders
of magnitude.

| Run | Enriched cells | Errors | Time (s) |
|---|---:|---|---:|
| Shallow water | 0 | 4, 7, 9, 14% | 67 |
| One layer, 0.0005 g, factor 1.127 | 7% | 3, 3, 3, 3% | 62 |
| Two layers, 0.0005 g, factor 1.018 | 7% | 3, 2, 2, 2% | 112 |
| Two layers, 0.0002 g, factor 1.018 | 17% | 1, 1, 0.5, 0.5% | 165 |
| One layer everywhere, factor 1.127 | 100% | 0.4, 1, 1, 2% | 192 |
| Two layers everywhere, factor 1.018 | 100% | reference | 423 |

With a small region the choice of cells limits the accuracy, more than the number of
layers. The second layer pays only with a lower threshold.

In the 1D solver a solitary wave travels within 0.0004 of the Euler speed, against 0.002
with one layer. The 2D channel was too short for the wave to settle. In 2D, on
the breaking beach with friction the profile errors are 0.08, 0.14, 0.05 and 0.05, and the
run-up is 0.94 of the laboratory fit.

The hard cases give 322 passes and 21 failures, against 325 and 18 with one layer. Four of
the 21 compare with the exact solitary wave of the one-layer model, which two layers should
not reproduce. The others are the known groups: degraded variants, frictionless beach,
coarse grids and thin films. One threshold is still missed in adaptive mode, a run-up 6%
above the fully enriched run.

## Solitary wave breaking on a beach

Without friction the run-up is twice the laboratory fit. A Manning coefficient of 0.019 at
10 m depth stands for about 0.0095 in the 0.15 m flume, a smooth wall. With it the
run-up is 0.93 of the fit. Against the profiles of Synolakis (1987) at H/d = 0.3, the
error relative to the wave height is 0.14, 0.15, 0.06 and 0.05, against 0.21, 0.16, 0.08
and 0.06 for shallow water.

## Malpasset

The 1959 dam break runs through the prototype with `valley:<folder>`. The terrain stays outside
the repository because its redistribution rights are not established. Friction is Strickler 30
and the breach is instantaneous. The simulated time is 2600 s.

**Two layers need turbulent mixing.** Nothing slowed the difference between the layers in the
gorge. Levels moved by 1.2 m RMS from shallow water and by more than 2 m in 450 of 15,700 wet
cells. `MIX=1` adds an eddy viscosity of kappa u* h / 6, with u* from Manning. No coefficient
was fitted. The term was added after reading the first runs, because the models disagreed with
each other. With it, 6 cells differ by more than 2 m.

Change against shallow water on 40 m cells, at the 26 observation points:

| Run | Wet cells enriched | Levels, RMS | Arrivals, RMS |
|---|---:|---:|---:|
| One layer, 0.002 g | 19% | 0.19 m | 3 s |
| One layer everywhere | 100% | 0.19 m | 3 s |
| Two layers with mixing, 0.002 g | 19% | 0.32 m | 4 s |
| Two layers with mixing, everywhere | 100% | 0.33 m | 4 s |

The adaptive rule matches full enrichment within 0.01 m with one layer and 0.03 m with two.

**The effect grows on a finer grid.** The same comparison at 20 m, with 23% of wet cells enriched:

| Run | Levels, RMS | Arrivals, RMS | Cells changed by more than 2 m |
|---|---:|---:|---:|
| One layer, 0.002 g | 0.37 m | 13 s | 0.3% |
| Two layers with mixing, 0.002 g | 1.25 m | 6 s | 2.4% |

With two layers the levels rise by 2 m on average between 1 and 2 km below the dam, against
0.1 m at 40 m. The largest difference between the layers doubles. This result is not
converged, and whether it is physical is unknown. **Two layers are not reliable in a violent
current yet.** One layer stays moderate at both resolutions.

**The observations cannot decide.** Refining shallow water from 40 to 20 m moves the levels by
1.4 m. In the production engine, Strickler 35 instead of 30 moves them by 0.4 m and arrivals by
50 s. At 20 m the RMS errors at the police marks are 3.5 m for shallow water, 3.3 m with one
layer and 2.7 m with two. At the model gauges they are 3.7, 3.8 and 4.0 m. Malpasset neither
supports nor refutes the richer physics. It shows that the method runs through a real valley.

**Cost.** On one quiet core at 40 m, over the first 400 s, shallow water takes 10 s, one adaptive
layer 20 s and two adaptive layers 22 s. Over 130 s, two layers everywhere take 14.6 s, two
adaptive layers 6.6 s and shallow water 2.9 s.

## In the engine

The one-layer method runs in the production engine since 31 December 2026, off by default.
The [scheme sheet](models/second-order.md) describes it. Error against the run enriched
everywhere, at the five probes:

| Case and scheme | Enriched | Error, % |
|---|---:|---|
| Bar, first order | 0% | 2.0, 3.7, 11.7, 15.0, 23.6 |
| Bar, second order | 0% | 1.1, 2.5, 14.2, 18.4, 27.8 |
| Bar, enriched above 0.002 g | 10% | 1.1, 2.5, 5.1, 4.7, 3.7 |
| Shoal, second order | 0% | 1.1, 4.2, 6.7, 8.1, 13.2 |
| Shoal, enriched above 0.0005 g | 12% | 0.9, 2.1, 1.9, 1.8, 1.7 |

A wave close to the threshold used to switch the region on and off at every choice. Cells now
stay enriched down to half the threshold. On the bar at 0.005 g the last error falls from 8.9
to 6.5% for the same cost.

Malpasset with the engine, same data and rules as above. RMS errors against observations:

| Scheme | Cells | Police marks | Gauges | Arrivals |
|---|---:|---:|---:|---:|
| First order | 40 m | 3.46 m | 3.60 m | 156 s |
| Second order | 40 m | 3.22 m | 3.89 m | 83 s |
| Enriched above 0.002 g | 40 m | 3.22 m | 3.71 m | 79 s |
| First order | 20 m | 3.11 m | 3.69 m | 118 s |
| Second order | 20 m | 3.67 m | 3.63 m | 78 s |
| Enriched above 0.002 g | 20 m | 3.54 m | 3.69 m | 67 s |

Second order brings arrivals closer. Levels do not improve. Enrichment moves levels by 0.24 m at
40 m and 0.29 m at 20 m, less than the 1.2 m due to the grid. Again the observations cannot
separate the models. The adaptive run stays within 0.01 m of full enrichment at 40 m. Its levels
differ from the prototype's by 0.34 m at 40 m and 0.42 m at 20 m, and plain second order by
0.21 and 0.45 m. The engine treats thin water differently, which may explain it.

## Limits

Three and four layers exist in 1D only, without friction, breaking or a moving region.
Untested: flow over steep structures. A free surface that overturns has no single depth, so jets, falling
sheets and flow under gates stay outside this family. A wave train that stays
short over the whole domain needs enrichment everywhere and gains nothing.

First-order fluxes erase the wave train behind the bar in the 1D case and lower its
last peak from 1.07 to 0.77 m. Enrichment therefore requires second order.

## Reproduce

In the engine, with the valley folder kept outside the repository:

```sh
cargo run --release -p hydroflow-engine --example enrichment -- bar 0.002 .work/bar
cargo run --release -p hydroflow-engine --example valley -- FOLDER 0.002 OUT 0.03333 2600 4
```

With the prototype:

```sh
rustc --edition 2024 -O -C target-cpu=native scripts/research/unified/main.rs -o .work/unified
.work/unified bar full .work/bar-full
.work/unified bar adapt:0.002 .work/bar-adapt
.work/unified shoal adapt:0.0005 .work/shoal-adapt
```

Each run prints its cost and writes the water level at the probes. Background
literature is in the [adaptable accuracy note](precision-adaptable.md).

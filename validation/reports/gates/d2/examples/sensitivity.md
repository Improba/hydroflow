# Sensitivity of the fictional gorge

These are **numerical experiments on present-day terrain**. The assumed
reservoir, release and roughness have no observation-based calibration.
They do not reconstruct an event or establish a safe water level.
Use the [input manifest](../../../../../data/examples/reyran/manifest.json),
[preparation and replication steps](../../../../../data/examples/reyran/README.md)
and [six records](sensitivity.json) together.

## Boundaries and mass

The baseline closes the north side and the northern 130 western faces.
The rest of the west side and the east and south sides are free outlets.
This keeps a wall beside the reservoir and lets the channel drain.
The [preflight](../../../../../docs/science/gorge-boundaries.md) explains
the split. The exercise loses 90 km² of downstream coverage. The sea is
outside the grid. It contains neither a coastal fill nor a tide. A sensitivity
to sea level or a coastal hazard cannot be inferred. For the larger
prototype see the [coastal test](../../r0/reyran-vallee-mer.json).

The initial connected area is 384,725 m² and the initial volume is
8,029,167.75 m³. The [R0 trial](../../r0/reyran-gorge-prototype.json)
used a different representation of the upstream wall and rounded terrain.
Here the boundary lies on cell faces, all cells are retained and the
elevations are the 5 m means. Neither preparation used reservoir observations.

| Control | Updates | Gross return through outlets (m³) | Final water at 1,800 s (m³) | Newly wet area (m²) |
|---|---:|---:|---:|---:|
| Original | 30,383 | 349,575 | 1,225,680 | 837,025 |
| Higher friction | 29,956 | 295,079 | 1,365,751 | 828,625 |
| West closed | 29,649 | 0 | 4,254,091 | 902,650 |
| A8 restricted | 30,365 | 350,271 | 1,235,132 | 835,450 |
| Lower bed | 30,782 | 351,034 | 1,234,946 | 836,150 |

Newly wet area uses all cells initially dry and wet at any saved instant.
It includes uncertain cells, so treat it only as a numerical diagnostic.
Depth never fell below zero. The final relative residual in these five
runs was at most 2.8 × 10⁻¹⁴. Backflow began after 567.99 s in the
original and 521.18 s with higher friction. An open face copies the
interior state, which can admit water without a specified upstream source.

**Opening the entire west side failed.** Backflow began at 0.063 s.
At 772.335 s, the worker exhausted its 100,000 updates with gross
backflow of about 74.57 billion m³, over 9,000 times the original storage.
The relative residual was still only 3.62 × 10⁻¹⁴. Accurate accounting
cannot make this boundary physically credible. The run is unconverged.
Only 13 frames through 720 s exist. The table excludes it, as do the
probe comparisons. Do not rank it against completed studies.

## What changes at the probes

The following changes are relative to the original at the same probe.
Each peak is the maximum over its own 31 saved times. Absolute changes
compare depths at matching times, including the initial condition.
All entries are metres, rounded here to three decimals.

| Control | Upper peak change | Lower peak change | Largest absolute change, upper | Largest absolute change, lower |
|---|---:|---:|---:|---:|
| Higher friction | -0.243 | +0.164 | 0.675 | 1.908 |
| West closed | 0.000 | +0.720 | 1.210 | 9.898 |
| A8 restricted | 0.000 | -0.055 | 0.019 | 0.192 |
| Lower bed | +0.978 | +1.018 | 0.980 | 1.155 |

- **Upper gorge** has an original saved peak of 27.956 m at 120 s.
  Closing the west side preserves that sampled peak but changes the
  later history. Do not infer independence from the boundary.
- **Lower gorge** has an original saved peak of 15.316 m at 540 s.
  Closing the west side moves its saved peak to 840 s. Higher friction
  changes the two gorge peaks in opposite directions.
- **Outlet approach** is especially sensitive to the truncation.
  Closing the west side raises its peak by 5.009 m. Interpret only as
  a boundary diagnostic.
- **Reservoir** peaks at 35.469 m initially. Its saved maximum primarily
  measures the imposed water level and terrain.
- **A8 crossing** is excluded. No peak or ranking is reported there.
  The illustrative 100 m mask cannot bound upstream or downstream influence.

The bed control lowered 741 downstream cells along the BD TOPAGE axis,
including both gorge probes, by 1 m. Add bed elevation to depth before
comparing maximum surface elevations. Their differences are -0.022 m
upstream and +0.018 m downstream. This distinction matters even with
unchanged initial water. The lowered bed is a sensitivity test only.

The A8 control raised 66 cells in a 95-cell patch, leaving an assumed
10 m opening. The number below 34 m NGF fell from 27 to 16. The lowest
four-neighbour connection levels at the two crossings remained 33.670
and 34.060 m NGF. Connectivity alone cannot establish flow capacity.
These checks resolve neither the deck nor pressure flow beneath it.

## Audit trail

The six runs used the same release CLI and worker from `f46ad80` with
22 workers, identical to the final example solver sources. Their
[digests](control-build.txt) identify the local binaries. Each archived
study and artefact was checked against its digest. The first driver stopped
on the nonzero exit from the fully open control. We kept the four archives,
rechecked them using the revised reader and executed only the remaining
two controls. For those first four records `elapsed_s` uses GNU time to
0.01 s. The last two use a monotonic clock around the same command.
Within `diagnostics`, `elapsed_s` always denotes simulated time.
The revised driver retains the unconverged record and exits unsuccessfully
after writing the other results.

An independent reviewer checked all six inventories, then reproduced the
five complete footprints and the saved samples without using the driver's
sampling code. This checks the recorded comparisons. The uncertainty of
the truncation, assumed bed, bridge representation and vertical structure
remains unquantified.

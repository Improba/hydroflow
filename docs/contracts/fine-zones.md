# Fine zones

Design note and contract. A study with the [staggered scheme](../science/models/staggered.md#8-grid-divided-in-places)
may refine the grid in places. Without `domain.refinement` nothing changes, to the bit.
The program never chooses a zone or a level.

## What a study declares

```json
"refinement": {
  "zones": [{"id": "Mill", "outline": [[700012, 6600006], [700024, 6600006], [700024, 6600016]], "level": 2}],
  "ground": {"first_row": 2, "first_column": 5, "rows": 9, "columns": 9, "divisions": 4, "elevation_m": []}
}
```

| Field | Meaning |
|---|---|
| `outline` | Simple polygon, easting then northing, 3 to 1,000 points inside the grid. It closes by itself |
| `level` | Each level halves the cell side. Required, 1 to 12 |
| `ground` | Optional finer elevations on a rectangle of starting cells, `divisions` samples along each cell side. Rows run from north to south, in the vertical datum of the study |

`hydroflow zone-ground STUDY ELEVATION.tif OPTIONS.json OUTPUT_FILE` writes the study again with its `ground` read from a GeoTIFF.
The raster must fall on the grid and cover the divided cells. `OPTIONS.json` is that of a [terrain import](terrain.md).
Its vertical reference follows the rule of that import. Both here and in `validate`, a ground with a `provenance` is refused when `domain.vertical_datum` is unknown or differs.

A crop in the Studio keeps the zones at their coordinates, and cuts and moves the ground with the grid. It is refused when it cuts a zone. Replacing the terrain clears both, and says so before.

## Rules

1. **Rounding.** Every starting cell that shares more than one millionth of its area with an outline is divided. This tolerance only
   absorbs the rounding of projected coordinates along cell sides. A point up to one micrometre outside the grid counts as on its side. Where zones overlap the highest level wins.
2. **Transition.** Two neighbours differ by one level at most. Cells are added around a zone until this holds.
3. **Ground.** A fine cell takes the mean of the samples that it covers, by area. Samples larger than the cell give their own value:
   no detail is invented, and the run says so. Without `ground` the elevation of the starting cell is used. Cells that are not divided keep `domain.terrain`.
4. **Initial water.** A wet starting cell gives its water level to its fine cells. A dry one gives dry cells, even where their ground lies below the
   water level beside it. They are not filled: water may enter them from the first step. So a lake at rest stays at rest only where no such cell
   lies along its shore. Speed is kept. The volume can therefore change with the ground. The estimate and the run state how many dry fine
   cells lie below the level of a neighbouring starting cell and the largest depth, and the estimate states the change of volume.
   This count looks only at the four neighbouring starting cells, and only at the initial water: a dry hollow further away is not counted.
5. **Roughness** comes from the starting cell. So does the condition of a side: give its segments on the study cells.
6. **Shared edges.** A point on the edge between two fine cells belongs to the one stored last, as between two study cells: the eastern one, or the southern one.

## Path of a run

`Study::hydraulic_study` turns zones into levels, grounds and depths per fine cell. The engine drives `divided::Divided` in the loop of the staggered scheme:
same clock, output times, signals, deadline, cancellation and checkpoint. The checkpoint adds the depth of each fine cell and the speed of each face.
The engine only gains the means to change its side values and its share of the largest step, as the undivided one has. Its equations do not change.

## Results

Fields, maps, sections and exports all read one value per cell of the study grid. A divided cell stores there the **mean depth** of its fine cells, and its
mean discharge over that depth as its speed. This keeps the volume of water, so the balance still adds up. The alternatives were worse:
fields on the finest size everywhere multiply every file by `4^level` and break each reader of `domain.grid`, and a second grid of fields needs new screens.

A mean is right only for quantities that add up: volume, depth times area, discharge. A water level is never derived from means.

**Level of a divided cell.** It is the mean by area of ground plus depth over its wet fine cells, those deeper than `numerics.dry_depth`.
There is none when no fine cell is wet. For a highest level each fine cell takes its own ground and its own highest depth.
So in a divided cell `max_level` is the mean of the highest levels of its fine cells, which may occur at different times. It is not the highest value over time of the cell's level.
One function, `divided_levels`, gives it to every reader.

A mean hides detail, so the detail is kept apart:

- `hydroflow export refined ID OUTPUT.csv` gives one line per fine cell: centre, size, ground, highest and last depth;
- a [probe](README.md) in a divided cell adds its own fine depth to `series.csv`, as `probe_K_refined_depth_m`, `K` being its position in the study;
- `fields/divided_level` holds the level of each divided cell at each saved instant, NaN elsewhere. It exists only with zones and a saved depth.

What each output of a divided cell rests on. The run's warnings and the description of each map say so for the third kind:

| Basis | Outputs |
|---|---|
| Exact as a mean | Volume of water and its balance; saved depth, as the volume of the whole cell over its area |
| Read on the fine cells | At their own place: `export refined`, `probe_K_refined_depth_m`. One value for the whole cell: water surface of a profile, and `max_level`, the mean of the highest levels of the fine cells |
| A mean, announced as such | Saved depth read at a place in the cell, on a map, at a point or at a probe, and its peaks; speed (mean discharge over mean depth) and its peaks; discharge through a section, its peaks and any volume summed from it; wet or dry; peak maps; inundation extent; every other hazard map (highest depth and speed, depth times speed, times, durations, thresholds); diagnostics by cell, and the extreme depths and speeds of the run; ranges in a run summary; differences between two runs |

A section takes, in each cell that it crosses, the mean discharge of the cell times the length crossed. In a divided cell this is exact only if the flow is even across
the cell. A section from side to side gives the mean over the width of the cell, which is the discharge through the line only if that does not change from one
fine cell to the next along the flow. A section that stops inside the cell, or cuts a corner, can be far off: two halves that carry 0 and 2 m³/s both read 1.
Extend the section to the limits of the study cells, or place it outside the zone. The run warns when a declared section meets a divided cell, and a reading
of any such line carries a `note`. The columns and labels of the CSV export do not change.

No hazard classes are published. The Studio reads the same saved values: `results/chart-data.ts` draws the surface of the server, `results/fields.ts`
derives speed and extent from means, `studio/grid.ts` and `map/` only order and colour values, and no screen adds a bed to a depth.
The bed of a profile and the terrain of a map stay the elevation of the study cell.

A run made before `divided_level` existed opens as before. Its profiles give no surface in a divided cell. Its `max_level` is right, because `maxima.json` already held the highest depth of each fine cell.

`compare` reads means, so a difference between the fine cells of a divided cell is not seen. Its `note` says so.

## What the user is told

**Before a run**, `estimate` has a `refinement` object and one plain sentence per zone: area drawn, area refined, the cells really used where a finer zone overlaps it, cells added by rule 2, cells in total,
the ratio of cell updates as a [range](study-estimate.md#calibration-and-extrapolation), and as an indication the runtime with and without the zones. Its ends are two
scenarios, not guarantees: the step of the study without zones, and a step shorter by the ratio of sides. A run can fall between them. The program cannot tell where before the run. Time uses the measured cost of the divided grid, on one thread.

**In the run**, warnings state the cells computed, sections that meet a divided cell, any missing detail of the ground and the dry fine cells of rule 4. One last sentence
points here for what holds with every zone, [S-21](../science/limits.md). In a divided cell, maps, probes, speeds, times, hazard and diagnostics rest on means, and water levels are read on its wet fine cells.
A front on wet ground that crosses a zone edge leaves a ripple: in a trial its error was 1.25 times that of a whole grid. A flow on a slope oblique to the grid is less accurate where cells change size: in a trial
its speed was 1.1% off. Stability where cells change size was observed in trials, and is not proven.
Beside a change of cell size, the slope of the water surface along each small face adds a third of itself to the gradient that drives the face, with opposite signs on the two faces of a pair. Their acceleration is off by `g/3` times that slope: this does not shrink with the cells, though it cancels over the pair at first order, so read results away from that edge.
As without zones, others appear during the run where water [enters beside water that leaves](../science/models/staggered.md#6-limits).

## Refused

**Declared structures**, the main limit: a dyke, weir, gate or bridge cannot be used together with a zone, even far from it.
Also another scheme, more than one thread, a grid of one cell, more than 4,000,000 cells in total, an outline that crosses itself or leaves the
grid, and a `ground` that misses a divided cell. CUDA refuses the scheme itself. Rain does not exist in a study.

**One thread.** A run with a zone uses one thread. On one laptop (Core Ultra 7 155H) and one wet grid of 590,000 cells, one cell and step then took 4.3 times as long as on a
whole grid with 4 threads, and 7.2 times with 10. An independent measure with 4 threads gave 3.26. Expect other figures on other machines and grids.

## Checks

Limits set before any run.

| Check | Limit |
|---|---|
| Study without zones, against the same study before this change | Same bits |
| One zone through the product, against `Divided` called directly | Same bits |
| Water balance with a discharge entering and a level | 1e-12 relative |
| Run stopped and resumed, against the run in one go | Same bits |
| Lake at rest over a fine ground, no dry fine cell below its level | 1e-12 m/s |
| Lake at rest over uneven fine grounds: level published for a divided cell | That of the lake, within 1e-12 relative. Equal levels can differ by rounding once averaged |
| Side cut in equal segments, against the whole side | Same bits |
| Discharge through a divided side, against discharge × width × time | 1e-12 relative |
| Each refusal | Its own message |
| File to results through the command line | Completes, balance within 1e-12 |

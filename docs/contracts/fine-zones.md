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
| `ground` | Optional finer elevations on a rectangle of starting cells, `divisions` samples along each cell side. Rows run from north to south |

`hydroflow zone-ground STUDY ELEVATION.tif OPTIONS.json OUTPUT_FILE` writes the study again with its `ground` read from a GeoTIFF.
The raster must fall on the grid and cover the divided cells. `OPTIONS.json` is that of a [terrain import](terrain.md).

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
5. **Roughness** comes from the starting cell.

## Path of a run

`Study::hydraulic_study` turns zones into levels, grounds and depths per fine cell. The engine drives `divided::Divided` in the loop of the staggered scheme:
same clock, output times, signals, deadline, cancellation and checkpoint. The checkpoint adds the depth of each fine cell and the speed of each face.
The engine only gains the means to change its side values and its share of the largest step, as the undivided one has. Its equations do not change.

## Results

Fields, maps, sections and exports all read one value per cell of the study grid. A divided cell stores there the **mean depth** of its fine cells, and its
mean discharge over that depth as its speed. This keeps the volume of water, so the balance still adds up. The alternatives were worse:
fields on the finest size everywhere multiply every file by `4^level` and break each reader of `domain.grid`, and a second grid of fields needs new screens.

A mean hides detail, so the detail is kept apart:

- `hydroflow export refined ID OUTPUT.csv` gives one line per fine cell: centre, size, ground, highest and last depth;
- a [probe](README.md) in a divided cell adds its own fine depth to `series.csv`, as `probe_K_refined_depth_m`, `K` being its position in the study;
- [hazard maps](hazard.md) and [diagnostics](diagnostics.md) by cell use the means. The run says so.

## What the user is told

**Before a run**, `estimate` has a `refinement` object and one plain sentence per zone: area drawn, area refined, cells added by rule 2, cells in total,
the ratio of cell updates, and as an indication the runtime with and without the zones. Steps follow the smallest cell. Time uses the measured cost of the divided grid, on one thread.

**In the run**, warnings state the means, any missing detail of the ground, the dry fine cells of rule 4, and [S-21](../science/limits.md) in
three sentences: a front on wet ground that crosses a zone edge, a flow on a slope oblique to the grid, and a stability observed but not proven.

## Refused

**Declared structures**, the main limit: a dyke, weir, gate or bridge cannot be used together with a zone, even far from it.
Also another scheme, more than one thread, a grid of one cell, more than 4,000,000 cells in total, an outline that crosses itself or leaves the
grid, and a `ground` that misses a divided cell. CUDA refuses the scheme itself. Rain does not exist in a study.

## Checks

Limits set before any run.

| Check | Limit |
|---|---|
| Study without zones, against the same study before this change | Same bits |
| One zone through the product, against `Divided` called directly | Same bits |
| Water balance with a discharge entering and a level | 1e-12 relative |
| Run stopped and resumed, against the run in one go | Same bits |
| Lake at rest over a fine ground, no dry fine cell below its level | 1e-12 m/s |
| Each refusal | Its own message |
| File to results through the command line | Completes, balance within 1e-12 |

# Hazard maps

Set `outputs.hazard` in a hydraulic study to record, for each cell and over
every accepted solver step, the greatest depth, level, speed and depth times
speed, and when the water came and how long it stayed. Omit it and the run
keeps the same files with the same bytes.

```json
"outputs": {
  "every_steps": 60,
  "fields": [{"name": "depth", "unit": "m", "dimensions": {"kind": "horizontal_grid", "vertical": {"kind": "depth_average"}}}],
  "hazard": {"depth_thresholds_m": [0.05, 0.5, 1.0]}
}
```

`depth_thresholds_m` lists 1 to 8 strictly increasing depths in metres. None may
be below `numerics.dry_depth`. Nothing is chosen for you. Unknown fields and
explicit `null` are rejected.

## What is recorded

| Map | Unit | Value in a cell |
|---|---|---|
| `max_depth` | m | Greatest depth |
| `max_level` | m | Bed elevation plus greatest depth, in the study's vertical datum. In a cell divided by fine zones, mean of the highest levels of the fine cells |
| `max_speed` | m/s | Greatest `hypot(qx/h, qy/h)` |
| `max_depth_speed` | m²/s | Greatest depth times speed at the same instant |
| `max_depth_time` | s | First time the greatest depth occurs |
| `arrival_time_<depth>m` | s | First recorded time with depth above the threshold |
| `duration_<depth>m` | s | Total time with depth above the threshold |

- With [fine zones](fine-zones.md), `max_level` of a divided cell is the mean over its wet fine cells of their own ground plus their own highest
  depth. It can exist where the mean depth never exceeds the dry depth. Every other map rests on the means of the cell. Each raster says which in its
  description and in `divided_cells` of `hazard.json`.
- The initial state counts. A cell already above a threshold arrives at 0 s.
  Times are simulated seconds since `conditions.start_time_utc`.
- "Above" means strictly greater, for the thresholds and for the dry depth.
- **Thin water.** A cell is wet when its depth exceeds `numerics.dry_depth`, as
  in the [diagnostics](diagnostics.md). At or below it, speed is zero and the
  depth is not recorded. A cell that never exceeds it has no value in any map,
  except `max_level` in a cell divided by fine zones, as above.
  Just above it, speed is discharge divided by a very small depth and can be
  large. Read `max_speed` together with `max_depth_speed`.
- **Duration.** A step from `t0` to `t1` counts in full when the state at `t0` is
  above the threshold, and not at all otherwise. An interval therefore runs from
  the first state above to the first state no longer above, or to the last state
  of the run. The program adds these intervals, not the separate steps, so a cell
  that stays above has exactly the end time minus its arrival time.
- A wet cell that never exceeds a threshold has a duration of 0 and no arrival.

The solver sees arrivals only at its own steps, so an arrival is late by less
than one step. The maxima cover the steps, not the values between them.
[Limits](../science/limits.md) of the scheme apply, especially at wet fronts.

## Read at a place

```sh
hydroflow --root runs at RUN_ID 700222 6599942
hydroflow --root runs at RUN_ID Village
```

Give an easting and a northing in the study's projected coordinates, or the `id` of a declared probe. The command
prints one JSON object, and the same in plain words on standard error. Its values are those of the maps in the study
cell that holds the place: `max_depth_m`, `max_level_m`, `max_depth_time_s`, and for each entry of `thresholds` its
`arrival_time_s`, `duration_s` and `open_at_end`. When `open_at_end` is true the depth was still above the threshold
in the last state, so the duration is a lower bound. A value that does not exist is omitted, as `max_depth_m` is in a cell
that never exceeded the dry depth. `divided_cell` is true where fine zones divide the cell: its values then rest on
means, as above, its level counts only its wet fine cells, and `export refined` gives each fine cell.

The MCP tool `read_place` and `POST /api/v1/runs/place` return the same object.

A place outside the grid, an unknown probe, a run that is still active and a run without `outputs.hazard` are refused.
A maximum can still change with the size of the cells: see S-23 in the [limits](../science/limits.md). With the staggered
scheme it can be too high where a steep front reflects or meets slow water, on any cells: S-24. `maximum_note` recalls it, here and in `hazard.json`.
`at_end_note` is given when `max_depth_time_s` is the end of the run: a longer run could give more.
In a divided cell it speaks only of the mean water depth, as the highest level can come earlier.

## Continuing a run

The values live in `hazard/cells.bin` in the [run directory](run-directory.md).
An interrupted run stores them for the same step and time as its checkpoint.
[Resume](resume.md) checks them against the restored state and continues from
them. The file is identical for any worker count and for a run that was
interrupted. A cancelled or failed run keeps the values up to its last accepted step.

## File layout

The file starts with one line of JSON ended by a line feed. It gives
`schema_version`, `nx`, `ny`, `block_cells`, `dry_depth_m`, `depth_thresholds_m`,
`step_count`, `elapsed_s` and `stored_blocks`. Cells are numbered from the
southwest, eastward then northward, and grouped in blocks of `block_cells`. The
last block can be shorter. Only blocks with a cell that was wet are stored, in
ascending order.

Each stored block is a little-endian `u64` block index followed by columns of
little-endian float64 values, one value per cell. The columns are greatest depth,
its time, greatest speed and greatest depth times speed. Each threshold then has
three columns, the arrival, the length of the finished intervals and the start of
the interval still open. NaN means absent. A greatest depth of 0 marks a cell that
was never wet. The file is at most 1 GiB. A stored cell takes 32 bytes plus 24 per
threshold, in memory and on disk.

On 1.6 million cells with 3.5% wet, a first-order step on two workers took 15.4 ms.
Two thresholds added 1.3 ms and eight added 2.3 ms, in one local trial on a busy machine.

## Raster export

```sh
hydroflow --root runs export hazard RUN_ID maps
```

The command creates the directory `maps`, which must not exist, with one GeoTIFF
per map and `hazard.json`. That file gives the run, its state and quality, the
time covered, and the unit, threshold, size and SHA-256 of each raster. The
command prints the same object. An interrupted run has `partial` quality.

Each raster has one band of uncompressed float64 values equal to the recorded
ones. It is north-up and in the study's projected CRS. Its origin is the outer
corner of the northwest cell, for both pixel registrations. Cells without a value
hold the declared nodata value, `-9999`. The band carries its name and unit. The
vertical datum is only in `hazard.json`. A CRS code of 32767 or more does not fit
in a GeoTIFF and fails.

The study ZIP of [verified exports](exports.md) includes `hazard/cells.bin`.

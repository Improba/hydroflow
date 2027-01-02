# Hydraulic run diagnostics

A hydraulic run observes the initial state and each accepted solver update.
The optional `diagnostics` object in `manifest.json` describes the last
observed state, including observations between scheduled outputs. Use
`elapsed_s` for simulated seconds and `step_count` for accepted updates.
An interrupted run carries its history into its successor. The successor
starts counting from the saved step. The parent run ID appears in
`resumed_from`.

## Reading the volume balance

`initial_volume_m3` and `final_volume_m3` are the volumes at initialization
and at the current observation. Both include retained water in dry cells.
Depths are summed in contiguous blocks of 256 solver cells in southwest
row order using compensated binary64 sums. Block totals and their
corrections enter the final compensated sum in ascending block order.
Multiplication by cell width and height converts the sum to cubic metres.

`inflow_m3` and `outflow_m3` accumulate the volumes actually passed by
boundary faces, including face width and accepted step duration. Each has
positive sign. A `river_level` that turns the flow within a step adds to both.
Shorter steps change these volumes where the water sloshes, not only the depths.
The cumulative part of inflow admitted at free outlets appears separately in
`backflow_m3`.
The signed `residual_m3` equals final volume minus initial volume minus
inflow plus outflow. Its `volume_scale_m3` is the largest of the four
volume terms. When the scale is positive, `relative_residual` gives the
absolute residual divided by this scale. A zero scale omits the ratio.

`max_abs_residual_m3` records the largest absolute residual since
initialization. `max_residual_step` and `max_residual_scale_m3` give the
first step reaching that peak and its scale. For a registered closed-basin
case with positive initial volume, divide the peak by the initial volume
to compare against its registered drift threshold.

## Water through structures

With declared [structures](hydraulic-study.md#structures), `structures` has one entry per opening, in the order of the study. Walls have none.
Discharges are **positive from the left to the right of the line, walked from its first point to its last**.

| Member | Meaning |
|---|---|
| `structure`, `opening` | Name of the structure and zero-based position of the opening in it |
| `width_m` | Width that the grid gives to the opening: its cell sides above the ground, seen along the jet. It can differ from the [surveyed length](../science/models/staggered.md#7-structures) |
| `discharge_m3_s` | Mean discharge over the last accepted step |
| `volume_m3` | Net volume since initialization. Water that comes back is subtracted |
| `peak_m3_s` | Discharge of the accepted step where it was largest in either direction, with its sign |
| `peak_time_s` | End of that step. Omitted while no water has passed |

`series.csv` stores the first two quantities at each output as `structure_K_discharge_m3_s` and `structure_K_volume_m3`,
where `K` is the zero-based position of the entry in this list. These volumes stay inside the domain and do not enter its balance.

## Depth, time steps and relief

`min_depth_m` includes every cell at every observation. An invalid
negative depth stops the solver. The minimum over accepted states describes
the last valid trajectory. `min_dt_s` and `median_dt_s` use the differences
between consecutive accepted absolute times, including shortened steps at
output times. At even counts the median is the midpoint of the two central
values. Both statistics first appear after step one is accepted.

For a wet cell (`h > dry_depth`), the bed-step ratio is the greatest absolute
bed jump across its four faces divided by its depth. A periodic seam uses
the adjacent cell and the corresponding bed offset. Only faces with a
neighbour contribute. The Froude number is the full horizontal speed
divided by the gravity wave speed, `hypot(qx/h, qy/h) / sqrt(g h)`.

`affected_volume_fraction` divides the water volume in wet cells whose
bed-step ratio exceeds one by the total water volume, including retained
dry-cell water. An empty domain gives zero. `max_affected_volume_fraction`
takes the maximum of these simultaneous fractions across observations.
A ratio above one identifies places where a bed step exceeds local water
depth. Its effect on accuracy depends on the bed shape and the flow.

## Files and sampling

`diagnostics/maxima.json` has integer `nx` and `ny` and two flat,
dimensionless arrays of length `nx * ny`. `max_bed_step_ratio` and
`max_froude` contain per-cell maxima over all observations. Rows run from
north to south and columns from west to east, matching the study and field
archives. A cell that stays dry has zero in both maps. For the greatest depth,
level and speed, arrival times and durations, ask for [hazard maps](hazard.md).

With [fine zones](fine-zones.md) both maps use the mean of each study cell, and `refined` adds `max_depth_m` and `last_depth_m`, with one
value per computed cell. Study cells follow from south to north and west to east, and so do the fine cells inside each. `export refined`
gives these depths their positions. `series.csv` adds `probe_K_refined_depth_m` for each probe in a divided cell.

`series.csv` includes the summary at initialization and each scheduled
output time. At each time, rows use the manifest field names in ascending
lexical order. The `elapsed_s` column gives the sample time. Omitted
diagnostics have no row. Warnings describing boundary behavior appear in
the manifest and run events. Consult the [model sheet, section 7](../science/models/shallow-water-2d.md#7-diagnostics)
for the scope of these indicators.

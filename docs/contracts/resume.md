# Hydraulic execution and restart

The shared application can execute a [resolved study](../../crates/hydroflow-model/examples/hydraulic.json)
with `model` set to `swe_2d` through the [CLI](../guides/cli.md),
[HTTP](http.md) and [MCP](mcp.md). The [verification CLI](hydraulic-study.md) uses
its own input order and records every accepted step for scientific tests.

The manifest identifies hydraulic runs with `model: "swe_2d"`.
An omitted model denotes the original synthetic format. The reader
checks the model against the resolved study. A root can hold both
models. HTTP and MCP summaries identify each run's model explicitly.
Only runs of the same model can be compared.

## Organize the input

Read [Study v1](README.md) for units, grid origin and coordinates.
The hydraulic study stores its first row in the north. Within each row,
columns run from west to east. Give one value per cell in the same order
for each of the following arrays.

| Study field | Meaning |
|---|---|
| `domain.terrain.elevation_m` | Bed elevation relative to the study datum. Use terrain kind `grid` |
| `conditions.initial.depth_m` | Nonnegative water depth in metres |
| `conditions.initial.qx_m2_s` | Discharge per unit width, positive east |
| `conditions.initial.qy_m2_s` | Discharge per unit width, positive north |
| `domain.structures` | Optional [hydraulic structures](hydraulic-study.md#structures). Not an array of cells. Their lines use projected easting and northing |
| `numerics.manning.zone_ids` | Optional roughness zoning when Manning friction uses a zone grid |

Set `numerics.scheme` to `{"kind":"staggered"}` in every new study. This [scheme](../science/models/staggered.md)
is experimental and refuses what it does not compute, such as cells that are not square.
Without the field the first-order scheme runs, as in earlier studies.
[Second order and local enrichment](../science/models/second-order.md) also serve earlier studies.
[Decision 0016](../architecture/adr/0016-one-calculation.md) gives the reasons.

The adapter reverses rows for the southwest-first solver, including the
roughness zones, and restores north-first order on output. Changing row
order leaves the vector signs intact.

Partition each edge exactly once without gaps, overlap or empty segments.
Each segment includes `start_index` and excludes `end_index_exclusive`.
North and south index columns from west to east. West and east index rows
from north to south. Both start at zero. List order has no effect on the
calculation. Two faces meeting at a corner belong to separate edges.

A full edge accepts `{"kind":"wall"}` or a `hydraulic` condition with a
[boundary prescription](hydraulic-study.md) in `value`. Segments of one edge can
hold any conditions except a periodic one. The [staggered scheme](../science/models/staggered.md#1-scope)
accepts only walls, free outflow, levels, inflow discharges, river inflows and normal depths. For example, on
a grid with 600 rows, the following two entries in `conditions.boundaries`
close the northern 130 faces on the west and open the southern 470.

```json
[
  {"edge":"west","start_index":0,"end_index_exclusive":130,"condition":{"kind":"wall"}},
  {"edge":"west","start_index":130,"end_index_exclusive":600,"condition":{"kind":"hydraulic","value":"outflow"}}
]
```

The other three edges still need complete coverage. A hydraulic value
of `"wall"` is also a mirror wall. The dummy model's `open` condition
has no hydraulic meaning. A periodic condition requires a single full segment
on both opposite edges.

A [river](hydraulic-study.md#rivers) enters through part of an edge like this.

```json
{"edge":"west","start_index":40,"end_index_exclusive":60,"condition":{"kind":"hydraulic","value":{"river_inflow":{"discharge_m3_s":{"constant":30.0}}}}}
```

Archives retain the original Study and its segment order. Each launch or
restart converts mixed edges to an internal mask in solver order, reversing
west and east indices. Uniform edges keep their whole-side representation.
The mask has no JSON form in the separate `verify-2d` format.

Give `gravity`, `cfl`, `dry_depth` and `threads` in `numerics`.
Choose 1 to 64 CPU workers. A single worker runs directly on the caller.
Larger requests create a private pool. The count describes computational
workers, even when the operating system schedules them on fewer cores.
If the requested pool cannot be created the calculation fails. Keep the
same count on resume. The manifest checks the resolved allocation.
Omitting `manning`
disables friction. Omitting `max_runtime_ms` disables the wall-clock limit.
A supplied limit must be a positive whole number of milliseconds.

## Choose a sampling period

For hydraulic studies, `outputs.every_steps` counts whole seconds of
model time. It must divide `conditions.duration_s`. For the dummy model it
continues to count fixed steps. Choose `depth` in metres and the desired
components `velocity_east` and `velocity_north` in metres per second.
Use horizontal grids with depth-average sampling. Stored velocities
vanish in inactive cells. The [diagnostics](diagnostics.md) also track
what happens between outputs.

The solver clips its step to the next output, signal knot or end time
whenever needed. A different sampling period can change the numerical
trajectory. A view change cannot.

## Size limits

| Limit | Value | Reason |
|---|---|---|
| Cells | 4,000,000 | The run needed 1.7 GB of memory, a 130 MB study file and a 310 MB resolved study at this size |
| Cells times output intervals | 500 million | Three binary64 fields take 12 GB before compression. This allows 26 hours of output every five minutes on 1.6 million cells |
| Output intervals | 100,000 | One file per field and output time |
| Accepted updates across all continuations | 1,000,000 | The clock history takes 24 MB of memory. A 10 m grid with 40 m of water makes about five updates per second of model time, so the previous 100,000 ended near five hours |

These limits bound resources. They say nothing about accuracy. A demanding
study can reach the update limit before its end time.

The following figures come from a synthetic valley of 1,587,920 cells
(1726 by 920 at 10 m, 2% wet at the start) on an Intel Core Ultra 7 155H with
three workers and a release build. The machine was shared, so read the times as
indicative.

| Stage | Time | Peak memory |
|---|---|---|
| `validate`, `estimate` | 1 s | 180 MB |
| `run`, start and publication | 3 s | 570 MB |
| One saved instant of three fields | 0.1 s, or 0.9 s with every cell wet and irregular | |
| Diagnostics at each update | 1.7 ms, next to 5.5 ms for the solver | |
| `resume`, before and after integration | 6 s | 670 MB |
| `inspect`, `export`, `study-summary` | 1 to 2 s | 250 MB |

Every command that reads a run checks all its files first, so `list` takes
this time for each run in the root. A server does so once for each finished run, then again after a change.

## Stop and continue

1. Use `Application::launch` with a validated study. Each worker writes
   the initial state, then every scheduled output.
2. A handled interrupt (`SIGINT` or `SIGTERM`) or a runtime limit asks
   the worker to stop at an accepted state. The deadline runs from
   integration start, including output work. It allows at least one
   advance per invocation. A long step and final archive publication can
   extend elapsed wall time beyond this limit. A completed final step
   takes precedence. Explicit cancellation ends the run without a restart.
3. Wait for the `interrupted` manifest and a verified
   [checkpoint](run-directory.md). An abrupt process loss, power failure
   or inability to write the archive may leave no resumable state.
4. Call `Application::resume` with the interrupted run ID. It creates a new
   run with `resumed_from` and its own runtime allowance. The parent stays
   immutable. To continue after another interruption, use the new ID.

Through the CLI use `hydroflow --root PATH resume ID`. Through HTTP
send `POST /api/v1/runs/{run_id}/resume` with no body. In MCP call
`resume` with `{"run_id":"ID"}`. Use the interrupted run's actual ID.

The [restart checks](../../validation/reports/gates/d1/restart/README.md)
record two Linux signal interruptions and a deadline replay.

The checkpoint contains versioned JSON in `checkpoints/latest.bin`.
Round-trip binary64 parsing preserves the accepted clock, depth and both
discharges, cumulative boundary volumes, the first place on each side where water entered beside water that left, the speeds, volumes and peaks of structures,
warning history and diagnostic state. It is bound to the study digest, parent ID and recorded engine
provenance, including compiler, machine description, precision and thread
count. Continue on the same installation. Both the launcher and the
worker check the archive and checkpoint before resuming. Digests detect
damage under a trusted manifest. They do not authenticate the publisher.

A study with [hazard maps](hazard.md) also continues from `hazard/cells.bin`, which
must match the restored step, time and depths.

The successor copies verified field and series bytes up to the saved
cursor. Its event stream describes its own execution. The restored
state is counted once. Compare field hashes, series, maps and diagnostic
values with an uninterrupted run. The parent link and separate events
make a continuation distinct from an independent replay.

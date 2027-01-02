# HydroFlow command line

To begin, follow the [first study](first-study.md). This page covers every command.

The CLI runs on Linux and stores each run in a local directory. Use
`swe_2d` for a [hydraulic study](../contracts/resume.md). Results are
for research. Use the [dummy model](../architecture/dummy.md) to test
the software with artificial values.

## Discover available models

Run `target/ci/hydroflow models` to see available study identifiers,
their interpretation and the documents available for each. Read a document
without starting a run or connecting to a server.

```sh
target/ci/hydroflow document sheet staggered
target/ci/hydroflow document limits
target/ci/hydroflow document matrix
target/ci/hydroflow document report
```

For a new study, use the [staggered scheme](../science/models/staggered.md), which is experimental, and read
its [limits](../science/models/staggered.md#6-limits). Start from the [channel example](../../crates/hydroflow-model/examples/channel.json).
The lake examples below keep the first-order scheme of earlier studies, described by `document sheet first_order`.

Read `content` as Markdown for the first three documents and parse the
last as JSON. The report is a [reviewed extended report](../../validation/reports/gates/d1/evidence/etendu.json).
Its commit identifies the build under test. Compare it with the current
run's provenance before interpreting a result. The matrix links to the same report. Inspect failed comparisons
and drafts separately. The former record an observed limitation. The latter
are still research and cannot count as successes.

`target/ci/hydroflow capabilities` prints the identifiers supported by this
engine build without creating a run. The response is

```json
{"capabilities":["dummy","swe-2d","bc-wall","wet-dry","manning","bc-discharge","bc-level","bc-supercritical-inflow","bc-outflow","bc-periodic","worker-count"]}
```

`dummy` identifies the synthetic model. `swe-2d` identifies the depth-averaged
solver with moving shorelines and optional zonal friction. The `bc-` entries
describe wall, inflow, stage, free outflow and shifted periodic boundaries.
A validation case that requires an unavailable capability cannot pass.

## Prepare a variant and estimate its run

The study's `domain.grid` defines the computational rectangle. Add
projected coordinates for [probes and sections](../contracts/study-geometry.md)
under `domain`, then validate the study before launching it.

```sh
cli=target/ci/hydroflow
study=crates/hydroflow-model/examples/hydraulic.json
mkdir -p .work/cli-example
"$cli" variant "$study" "Higher roughness" .work/cli-example/roughness.json
# Edit the intended parameters in roughness.json.
"$cli" validate .work/cli-example/roughness.json
"$cli" estimate .work/cli-example/roughness.json
```

`variant` requires a new output file and a distinct name. Edit the new
study file to apply your changes. [`estimate`](../contracts/study-estimate.md)
reports cell and frame counts and estimated ranges for steps, runtime in
seconds, memory and output in bytes. Read the assumptions with the ranges, especially for hydraulic
runs with adaptive steps. The estimate includes the resolved study hash
so you can compare it against the actual run.

## Record a hydraulic verification trace

The internal command `hydroflow verify-2d STUDY_JSON OUTPUT_DIR [--threads COUNT]` runs the
first-order shallow-water solver with configurable boundaries
and optional Manning friction. It reads a [version 1 hydraulic study](../contracts/hydraulic-study.md).
Omit `manning` for frictionless flow. Otherwise supply the default
coefficient, its source and any overrides. Retain the study with the
trace to preserve the zone map and sources.
The output directory must be new and its parent must exist. On success it
contains `trace.bin`.

Without `--threads` the command uses one CPU worker. To compare worker
counts on the same input, set `--threads` explicitly, including for the
single-worker control. It accepts integers from 1 to 64. The JSON summary
then includes `requested_threads` and `effective_threads`. Effective
count measures the configured pool size. It does not imply that every
worker has work in each step. The binary trace layout stays the same.

If the study supplies `boundaries`, the summary also includes `boundary_balance`.
Read `inflow_m3` and `outflow_m3` as positive gross volumes. `backflow_m3`
is the part of inflow entering through free outlets. Do not count it twice.
The optional events `first_backflow_s` and `first_approximate_outflow_s`
give the start time of the first affected step, or `null` if none.
Free outflow under subcritical or critical conditions uses an approximate
extrapolation. `first_loose_level_s` appears when water left a `river_level`
without obeying it, with the start time of the first such step. `torrential_inflow_s` appears with
the staggered scheme when a river entered a cell shallower than the critical
depth, with the start times of the first and last such steps. With that scheme the summary also lists in `warnings` each river that enters
without a `slope` or as a torrent, and `validate` prints the same on standard error. A `level`,
`discharge` or `supercritical_inflow` outside its admitted flow regime
stops the calculation and leaves no published trace, except with the staggered
scheme, which does not stop for the regime.

The trace has no header. Each record contains a little-endian `u64` step
index, a little-endian binary64 elapsed time in seconds, then the `h`, `qx`
and `qy` arrays as little-endian binary64 values. Each array has `nx * ny`
values, with x increasing first within each row and rows ordered south to
north. The file starts with the projected initial state at index and time zero and
continues with every accepted update, including the final one.

The command accepts regular JSON files up to 32 MiB, at most 240,000 cells
and at most 1,000,000 updates. It caps the trace at 1 GiB, including the
initial state. It publishes the trace after the solver reaches the requested
stop and completes the write.

For steady measurement comparisons, `hydroflow verify-2d-final STUDY_JSON OUTPUT_DIR`
uses one worker and stores only two records, the initial state and the
last accepted state at the target. It keeps the actual final step number
and clock. The same input, step and byte limits apply. Use the complete
trace whenever intermediate states contribute to a metric.

## Run and compare the example

From the repository root, build the CLI and its runner from the same
checkout. Keep both executables in the same directory.

```sh
cargo build --frozen --profile ci -p hydroflow-cli -p hydroflow-app --bins
cli=target/ci/hydroflow
study=crates/hydroflow-model/examples/hydraulic.json
runs=.work/cli-example/runs
mkdir -p .work/cli-example

"$cli" validate "$study"
"$cli" --root "$runs" run "$study" > .work/cli-example/first.json 2> .work/cli-example/first.log
"$cli" --root "$runs" run "$study" > .work/cli-example/second.json 2> .work/cli-example/second.log
first=$(sed -n 's/^run_id=//p' .work/cli-example/first.log)
second=$(sed -n 's/^run_id=//p' .work/cli-example/second.log)

"$cli" --root "$runs" list
"$cli" --root "$runs" inspect "$first"
"$cli" --root "$runs" events "$first"
"$cli" --root "$runs" compare "$first" "$second"
```

Each `run` launches a fresh worker, prints `run_id=ID` and the model label to
standard error, then waits for the terminal manifest. Comparing the two
example lake runs gives three frames, 18 paired values for each variable and
zero differences. After publication, `$runs/$first/study.resolved.json` can
serve as the study file for a fresh run.

Use the same explicit `--root PATH` before each run-related command. The
application creates the root on first use. Choose a directory on a local
filesystem where only trusted users can write. `validate` reads a study from
the supplied file and requires no run root. Commands never prompt for input.

## Run a large grid

`validate`, `estimate`, `run`, `resume` and `export` accept hydraulic studies up to
four million cells. A study file of 1.6 million cells takes about 50 MB. Read
the [size limits and measured costs](../contracts/resume.md#size-limits) first.

- Use a release build. Add `--release` in place of `--profile ci` in the build
  command above and take the executables from `target/release`.
- Write the JSON arrays without spaces or line breaks. The archive keeps its own
  indented copy, which is two to three times larger.
- Give `numerics.max_runtime_ms` or press Ctrl+C to stop with a checkpoint, then
  use `resume`. Each continuation costs a few seconds.
- Choose the output period with disk space in mind. `estimate` gives
  `output_bytes` for the whole run.

Studio and MCP take the same grids. The general HTTP API keeps its 2 MiB request limit.

## Summarize the two archived runs

Use the IDs from the example above. Either order produces the same file.

```sh
"$cli" --root "$runs" study-summary "$first" "$second" > .work/cli-example/summary.json
sha256sum .work/cli-example/summary.json
```

Check each run's quality, warnings and limitations before using its
figures. The ranges describe the **last saved frame**. An interrupted
run can stop before the requested end. Each range identifies the
archived field file you can check. The command verifies all selected
archives before writing JSON. If it fails, discard the redirected file.
See the [summary contract](../contracts/study-summary.md) for missing
data, source hashes and size limits.

## Monitor or stop a foreground run

While `run` is active, use its ID from standard error in another terminal.
The four-second lake study typically finishes before a manual stop.
Choose the CPU worker count in `numerics.threads` (1 to 64) and an
optional `numerics.max_runtime_ms` for the wall-clock allowance.
Inspect `diagnostics` in the manifest for the [volume balance, accepted
steps and warnings](../contracts/diagnostics.md).

```sh
cli=target/ci/hydroflow
runs=.work/cli-example/runs
id='replace-with-run-id'
"$cli" --root "$runs" inspect "$id"
"$cli" --root "$runs" events "$id"
"$cli" --root "$runs" cancel "$id"
```

Replace `replace-with-run-id` with the printed ID before running the commands.
`inspect` gives the current state and `events` gives the progress and warnings
recorded so far. Repeat either command to refresh its output. `cancel` confirms
the stop request. Read the original command's result or inspect the run again
for its final state. A run can finish while a stop request is being delivered.
Ctrl+C or SIGTERM sent to the foreground CLI requests an interruption. The
CLI waits for publication and the worker to exit before printing the terminal
manifest. For details on archives and stop handling, see the
[run directory contract](../contracts/run-directory.md) and
[local execution](../architecture/execution.md).

For an interrupted hydraulic study with a verified checkpoint,
`"$cli" --root "$runs" resume "$id"` starts a new run with the same
parameters, build and worker count. Use the new ID for further progress
checks. See the [continuation rules](../contracts/resume.md#stop-and-continue).
Cancelling a study precludes continuation.

## Export the results

Use the run ID from the terminal manifest.

```sh
"$cli" --root "$runs" export series "$id" .work/cli-example/series.csv
"$cli" --root "$runs" export fields "$id" .work/cli-example/fields.zip
"$cli" --root "$runs" export study "$id" .work/cli-example/study.zip
```

Each destination must be a new file. The CSV contains the available
stored series. The fields ZIP contains a gzip Zarr v3 directory. The study
ZIP contains the resolved study, verified data references, run manifest
and archived outputs. Use the export's `quality`, `state` and SHA-256 to
record which results you used. An interrupted or cancelled run has
`partial` quality. A run that exhausts the hydraulic step budget has
`unconverged` quality. Other failed runs have `failed` quality.

## Export hazard maps

Add depth thresholds in metres to the study before running it. Only runs
with this field record the values.

```json
"hazard": {"depth_thresholds_m": [0.05, 0.5, 1.0]}
```

Put it inside `outputs`, next to `fields`. Then export the maps of the
finished run into a new directory.

```sh
"$cli" --root "$runs" export hazard "$id" .work/cli-example/maps
```

Open the `.tif` files in QGIS. They carry the study's projected CRS and
position. `hazard.json` lists each map with its unit and the time covered.
Read [how thin water, arrivals and durations are counted](../contracts/hazard.md)
before using them. An interrupted run gives maps up to its last step.

To read one place without a map, give its easting and northing, or the name of a declared probe.

```sh
"$cli" --root "$runs" at "$id" 700222 6599942
```

See [what it returns](../contracts/hazard.md#read-at-a-place). A maximum can still change with the size of the cells.

## Refine the grid in places

Add [fine zones](../contracts/fine-zones.md) to a study with the staggered scheme. Put this inside `domain`, with your own outline and level:

```json
"refinement": {"zones": [{"id": "Mill", "outline": [[700012, 6600006], [700024, 6600006], [700024, 6600016]], "level": 2}]}
```

Give the zones the finer ground of a GeoTIFF, read what they cost, run, then export the fine cells.
`options.json` is that of a [terrain import](../contracts/terrain.md).

```sh
"$cli" zone-ground study.json elevation.tif options.json fine-study.json
"$cli" estimate fine-study.json
"$cli" --root "$runs" run fine-study.json
"$cli" --root "$runs" export refined "$id" fine-cells.csv
```

Without `zone-ground` the cells are smaller and the ground keeps the detail of the study.

## Standard output

Each result is a single UTF-8 JSON value followed by a newline. Diagnostics,
the early run ID, the model label and help text go to standard error. An
error before writing a result leaves standard output empty. A run that
publishes a failed, cancelled or interrupted manifest still prints it.
Manifest and event commands record the run's quality on standard error
as `result_quality=VALUE run_id=ID`.

`validate` also says there that the study is valid. `validate` and `estimate` warn of what a hydraulic study leaves
out: friction, scheme, maximum maps. Before it starts, `run` states its scheme, the same warnings, and when the estimate means
nothing. `run` and `resume` end with the other warnings of the manifest, as `warning: TEXT`. A standard error that
is full or closed changes neither the work nor the result.

| Command | JSON result |
|---|---|
| `models` | Object with a `models` array, each with `model`, `label` and `documents` |
| `document NAME` | Document identifier, repository source, media type and exact content |
| `resume ID` | New terminal manifest referencing the parent in `resumed_from` |
| `validate FILE` | Validated version 1 [study object](../contracts/study.schema.json) |
| `estimate FILE` | Cell and frame counts, step, runtime, memory and output ranges, assumptions and the resolved study hash |
| `variant FILE NAME OUTPUT_FILE` | Study object written to the new output file |
| `zone-ground FILE ELEVATION_TIF OPTIONS_JSON OUTPUT_FILE` | How the [fine zones](../contracts/fine-zones.md) fit the grid. The study with its ground is written to the new output file |
| `verify-2d STUDY_JSON OUTPUT_DIR [--threads COUNT]` | Object with integer `steps` and numeric `elapsed_s` for the final update, plus `boundary_balance` when boundaries are specified |
| `verify-2d-final STUDY_JSON OUTPUT_DIR` | Same summary with a two-record trace |
| `validate`, `estimate` or `run` with `--study SHA256` | The same for a study saved under `--root`, by a finished draft or Studio |
| `run FILE` | Terminal version 1 [run manifest](../contracts/manifest.schema.json) |
| `inspect ID` | Current version 1 [run manifest](../contracts/manifest.schema.json) |
| `list` | Array of run manifests, newest queued timestamp first and descending ID for ties |
| `events ID` | Array of objects with integer `step`, `total_steps`, and `elapsed_s` and optional string `warning`, in recorded order. `elapsed_s` measures model time |
| `compare LEFT_ID RIGHT_ID` | Run IDs and quality labels, integer `frame_count`, and array `variables`. Each variable has string `name` and `unit`, integer `sample_count`, and numeric `max_absolute_difference`, `mean_absolute_difference`, and `signed_bias`. Bias is the mean of right minus left. With fine zones, `note` says that the values are means over each study cell |
| `at ID EASTING NORTHING` or `at ID PROBE` | [Maxima, arrivals and durations](../contracts/hazard.md#read-at-a-place) in the study cell that holds the place |
| `export KIND ID OUTPUT_FILE` | Export metadata with file size, SHA-256, suggested filename, media type, state and quality |
| `export hazard ID OUTPUT_DIR` | [Hazard index](../contracts/hazard.md#raster-export) with run state, quality, covered time and the list of rasters |
| `export refined ID OUTPUT_FILE` | Run state, quality and number of fine cells written to the CSV table |
| `cancel ID` | Object with string `run_id` and boolean `cancel_requested` set to `true` |
| `--help` or `-h` | Empty |

The manifest's optional `exit_code` describes the worker. Use the shell exit
status to check the CLI command itself.

## Exit status

| Code | Meaning |
|---|---|
| `0` | Command succeeded, the run completed, or help was displayed |
| `1` | Operational error such as a file, storage or output failure, or the run failed |
| `2` | Invalid command arguments or run ID syntax |
| `3` | Study JSON or study values failed validation |
| `4` | No run with the specified ID exists in the root |
| `5` | Operation conflicts with the current run state or the runs are incompatible for comparison |
| `6` | The run was cancelled |
| `130` | The run was interrupted |

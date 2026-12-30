# HydroFlow command line

The CLI runs on Linux and uses a local directory for run records. D0 uses the
[synthetic dummy model](../architecture/dummy.md). Its outputs have no
hydraulic interpretation.

## Discover available models

`target/ci/hydroflow capabilities` prints the identifiers supported by this
engine build without creating a run. The response is

```json
{"capabilities":["dummy","swe-2d","bc-wall","wet-dry","manning","bc-discharge","bc-level","bc-supercritical-inflow","bc-outflow","bc-periodic"]}
```

`dummy` identifies the synthetic model. `swe-2d` identifies the depth-averaged
solver with moving shorelines and optional zonal friction. The `bc-` entries
describe wall, inflow, stage, free outflow and shifted periodic boundaries.
A validation case that requires an unavailable capability cannot pass.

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
extrapolation. A specified boundary outside its admitted flow regime
stops the calculation and leaves no published trace.

The trace has no header. Each record contains a little-endian `u64` step
index, a little-endian binary64 elapsed time in seconds, then the `h`, `qx`
and `qy` arrays as little-endian binary64 values. Each array has `nx * ny`
values, with x increasing first within each row and rows ordered south to
north. The file starts with the projected initial state at index and time zero and
continues with every accepted update, including the final one.

The command accepts regular JSON files up to 32 MiB, at most 240,000 cells
and at most 100,000 updates. It caps the trace at 1 GiB, including the
initial state. It publishes the trace after the solver reaches the requested
stop and completes the write.

## Run and compare the example

From the repository root, build the CLI and its runner from the same
checkout. Keep both executables in the same directory.

```sh
cargo build --frozen --profile ci -p hydroflow-cli -p hydroflow-app --bins
cli=target/ci/hydroflow
study=crates/hydroflow-model/examples/dummy.json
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
example runs gives three frames, 36 paired values for each variable and
zero differences. After publication, `$runs/$first/study.resolved.json` can
serve as the study file for a fresh run.

Use the same explicit `--root PATH` before each run-related command. The
application creates the root on first use. Choose a directory on a local
filesystem where only trusted users can write. `validate` reads a study from
the supplied file and requires no run root. Commands never prompt for input.

## Monitor or stop a foreground run

While `run` is active, use its ID from standard error in another terminal.
The bundled four-step case typically finishes before a manual stop.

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

## Standard output

Each result is a single UTF-8 JSON value followed by a newline. Diagnostics,
the early run ID, the model label and help text go to standard error. An
error before writing a result leaves standard output empty. A run that
publishes a failed, cancelled or interrupted manifest still prints it.

| Command | JSON result |
|---|---|
| `validate FILE` | Validated version 1 [study object](../contracts/study.schema.json) |
| `verify-2d STUDY_JSON OUTPUT_DIR [--threads COUNT]` | Object with integer `steps` and numeric `elapsed_s` for the final update, plus `boundary_balance` when boundaries are specified |
| `run FILE` | Terminal version 1 [run manifest](../contracts/manifest.schema.json) |
| `inspect ID` | Current version 1 [run manifest](../contracts/manifest.schema.json) |
| `list` | Array of run manifests, newest queued timestamp first and descending ID for ties |
| `events ID` | Array of objects with integer `step`, `total_steps`, and `elapsed_s` and optional string `warning`, in recorded order. `elapsed_s` measures model time |
| `compare LEFT_ID RIGHT_ID` | Object with string `left_run_id`, string `right_run_id`, integer `frame_count`, and array `variables`. Each variable has string `name` and `unit`, integer `sample_count`, and numeric `max_absolute_difference`, `mean_absolute_difference`, and `signed_bias`. Bias is the mean of right minus left |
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

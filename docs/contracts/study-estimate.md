# Estimating a run and duplicating a study

The estimate operation validates the input, fingerprints the resolved study, and describes a fresh run to completion. It creates no run. The duplicate operation returns an independent copy of the complete validated study with the supplied name. Its domain, geometry, conditions, provenance and output schedule survive the copy. The new name must differ after trimming surrounding whitespace. Renaming changes the resolved study digest. Edit the new document and validate it before launch.

## Reading the estimate

| JSON field | Meaning | Comparison after a run |
|---|---|---|
| `resolved_study_sha256` | Identity of the estimated configuration, including its name | Same digest in the manifest |
| `cells`, `requested_threads` | Rectangular grid size and requested worker count | Resolved study dimensions and manifest resource allocation |
| `frames`, `chunks` | Initial state plus all scheduled outputs, one chunk per field per frame | Completed Zarr group frame count and chunk inventory |
| `steps`, `reference_steps` | Low and high workload scenarios and central step count | `diagnostics.step_count` for hydraulics, final event step for the dummy |
| `runtime_s`, `runtime_limit_ms` | Wall-clock scenarios and optional configured integration deadline | Measure from CLI invocation to completed output. The deadline covers integration only |
| `peak_memory_bytes` | Scenarios for maximum resident bytes in the worker process | Measure the worker with GNU time on Linux. Convert KiB to bytes |
| `metadata_bytes`, `raw_field_bytes` | Exact complete Zarr metadata size and uncompressed binary64 payload | Sum metadata file lengths and decoded chunk lengths separately |
| `output_bytes` | Logical on-disk bytes for all complete field artefacts | `manifest.resources.field_bytes` |

For partial runs, compare progress through the last stored frame. Run records, study inputs, checkpoints, series, maxima, filesystem allocation and export copies consume additional disk space. The reported output size covers the same files as the manifest field byte count.

## Workload scenarios

A dummy step has a fixed duration. For hydraulics, the estimator examines the initial interior depths and discharges. In each direction it takes the largest absolute velocity plus gravity-wave speed. It zeroes velocity at and below the declared dry-depth cutoff. The reference number of steps per output interval is the ceiling of the interval times a rate, divided by CFL. The rate is the sum of the two maximum speeds divided by their respective cell widths. At first order it is at least twice the smaller speed divided by the smaller width. Each interval requires at least one step. The low and high scenarios use half and double the initial speeds. These factors illustrate sensitivity. They have no measured coverage probability.

The solver can change its step as water moves and as boundary data change. A dry interior can later receive water. Prescribed boundary traces and signal knot times are omitted from this proxy. Each count is clipped to the documented solver step budget. If the central scenario exceeds it, `reference_exceeds_step_budget` is true. The run can reach a deadline, encounter invalid boundary states or exhaust its step budget before completing. See the [hydraulic contract](hydraulic-study.md).

Zarr has one gzip stream per chunk. The low storage scenario allows 20 bytes per stream, representing framing with nearly zero payload. The high scenario counts all raw values plus an 18-byte gzip header/trailer and five bytes of deflate overhead per 16 KiB block. The encoder chooses its own blocks. Actual compression depends on the field. Both scenarios include the pretty-printed metadata from the archive writer's layout.

## Calibration and extrapolation

The [small-study samples](../../validation/reports/gates/d2/studies/estimate-reference.json) record three alternating CLI runs per shipped fixture, each in a fresh run root. Reproduce with a warm `ci` build of `hydroflow-cli` and `hydroflow-app`. Hard-link the CLI into a temporary directory, alongside a `hydroflow-runner` wrapper that executes GNU time with `-f %M -o <sample-file>` and the absolute path to the built runner, forwarding all arguments. Measure the blocking CLI invocation with a monotonic timer. Check the completed state, convert the worker RSS to bytes and retain the resolved study digest. The reference records identify the binaries, build, machine and workload. They are calibration data. A later comparison with an actual run supplies an independent observation.

The calculation uses the following scenarios. Rounded constants are stable for a given implementation. They describe the sampled Linux machine.

- Use the small examples' wall times rounded outward as base costs, 0.052 to 0.056 s for the dummy and 0.058 to 0.062 s for hydraulics. In the slow scenario charge the high base time once for each nine chunks, proportionally, with a minimum of one base time. This models sensitivity to per-file overhead.
- For dummy work, add cell updates divided by the [D1 synthetic reference throughput](../../validation/reports/measurements.jsonl), 1.600 to 1.779 million updates per second. These samples include archive publication for two frames. For the slow scenario add archive time again to illustrate output sensitivity.
- For hydraulic work, multiply cells by the low or high step estimate and divide by the [dense wet-grid D1 integration throughput](../../validation/reports/gates/d1/threads/scaling.json). At measured worker counts, use the extremes of the three samples. Between measured counts, take the faster sample at the next higher count and the slower one at the next lower count. Above 22 workers reuse the 22-worker measurements. Dry areas, repeated cells, boundaries, friction, compiler profile and diagnostics affect the actual rate.
- For [second order](../science/models/second-order.md), multiply integration time by 1.5 to 3. On a mostly dry valley of 99,360 cells it took 3 times the first-order time on four workers and less than the first-order time on one. With enrichment, the high scenario adds the pressure solve in every cell at 1.2 million cell steps per second for any worker count. Allow 400 more bytes per cell for second order and 400 for enrichment, counted from the buffers.
- For the [staggered scheme](../science/models/staggered.md), the rate is the largest sum in a cell of both speeds and `2 sqrt(2/3)` times the wave speed, or `2/sqrt(3)` times on a grid one cell wide, over the cell width. Level sides along such a grid count a second direction in the run, not in this estimate. Multiply integration time by 0.8 to 3. In a synthetic valley of 48,000 cells, a step took 0.84 times the first-order time on one worker and 2.8 times on six. Thin films at a shore can shorten the steps further. Allow 424 more bytes per cell, counted from the buffers.
- For [hazard maps](hazard.md), add 64 bytes per cell and 48 per threshold to the high memory scenario. This counts every cell as wet once, held in memory and in the write buffer.
- For the slow scenario on both models, scale the synthetic reference's 1.248 s archive cost in proportion to raw field bytes relative to two 256 by 256 frames of three binary64 components. The reference includes setup, callbacks and verification. It cannot isolate storage throughput.
- Use small-study peak RSS rounded outward as the fixed allowance. For the dummy add one binary64 buffer per cell in the low scenario, or the observed 108 bytes per cell from the synthetic reference in the high scenario.
- For hydraulics add four eight-byte input values per cell to the low memory scenario. For the high scenario allow 216 bytes per cell from the [D1 solver measurements](../../validation/reports/gates/d1/evidence/site.md), 80 bytes per cell for study inputs kept in storage and solver order, 24 for diagnostic maps and bed steps, three output frame buffers and 16 bytes per accepted step for time history. The sampled solver RSS includes some fixed costs. On 1.6 million cells with three workers the worker peaked at 568 MB with 2% of the cells wet and at 604 MB with all of them wet, against a high scenario of 629 MB. A resumed run needs more, 673 MB in the first case. Allocator behavior, JSON parsing, worker stacks and archive verification can change peak use. On a mostly dry grid integration can take less time than the low scenario, which counts every cell.

The [tests](../../crates/hydroflow-app/tests/estimate.rs) cover independent duplication, scalar and gridded field counts, output alignment, dry states, CFL sensitivity and the step budget.

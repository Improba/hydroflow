# Synthetic dummy model

Use the D0 dummy engine to exercise the execution chain with reproducible data.
All values, diagnostics and warnings are synthetic. Labels on user-facing
outputs should identify the synthetic dummy model. The numbers carry no
hydraulic meaning.

## Values and layout

Let `i` be the zero-based index of a horizontal grid cell in storage order,
`i = row × columns + column`. For a scalar, `i = 0`. Let `t` be the elapsed
time in seconds, and `z` the synthetic flat terrain elevation in metres.
The engine uses `Real` (`f64`) and computes each value as follows.

```text
offset = z / 4 + (field_offset + sampling_offset)
value = (offset + t) + i
```

| Field | Field offset |
|---|---:|
| `dummy_signal` | 0 |
| `dummy_east_component` | 10 |
| `dummy_north_component` | 20 |

| Sampling | Sampling offset |
|---|---:|
| Scalar | 0 |
| Surface | 1 |
| Depth average | 2 |
| Specified elevation `h`, in metres | `3 + h / 4` |

Scaling the elevations keeps the intermediate sums finite across the
study's finite elevation range. Small elevation or step changes can round
to the same value at extreme magnitudes. Within ordinary ranges a terrain
change of four metres shifts every output by one. The formula uses the
study grid shape and storage order. The boundary conditions, map geometry
and UTC start time are metadata for this model.

## Execution

The synchronous `run_dummy` function validates the study, allocates a flat
buffer for each requested field, then reuses those buffers for every step.
The event consumer receives borrowed field slices in study field order.
It can propagate a storage failure immediately. The engine emits a frame
at time zero, every configured interval, and at the final completed step.
Each completed step first emits progress and the minimum and maximum of each
synthetic field, then the artificial warning if configured for that step,
then the frame if due.

The cancellation predicate runs before each next step, including the first.
If a request arrives during a step, the engine delivers that step's events
before observing cancellation. Cancellation reports the last completed step
and keeps the normal frame schedule. The completed final step ends the run
once its events have been delivered successfully.

## Checks

`cargo test --frozen -p hydroflow-engine` checks byte-for-byte field replay,
the numerical effect of a different terrain elevation, synthetic diagnostics,
event order, buffer reuse and cancellation at step boundaries. It also checks
that invalid input and consumer failures stop execution. The dependency
graph is checked by `cargo run --frozen -p xtask -- policy`.

# Hydraulic verification study v1

The `verify-2d` command reads a UTF-8 JSON object conforming to the
[generated schema](hydraulic-study.schema.json). It supplies the complete
initial state for the single-threaded, first-order shallow-water solver with
frictionless flow and mirror walls on all four sides. See the
[2D model specification](../science/models/shallow-water-2d.md).

| Field | Meaning |
|---|---|
| `schema_version` | Integer `1`. |
| `nx`, `ny` | Positive cell counts in the x and y directions. |
| `dx`, `dy` | Positive cell widths in metres. The grid is uniform and rectangular. |
| `gravity` | Positive gravitational acceleration in metres per square second. |
| `cfl` | Courant number strictly between zero and one. |
| `dry_depth` | Positive dry-depth threshold in metres. |
| `bed` | Cell bed elevations in metres. |
| `h` | Initial cell depths in metres. Every depth must be nonnegative. |
| `qx`, `qy` | Initial x and y discharges per unit width in square metres per second. |
| `stop` | Exactly one of `{"steps": 200}` or `{"time": 0.6564282340950668}`. |

All fields are required. The reader rejects unknown or duplicate keys and
requires integer tokens in integer fields. Floating-point inputs must be finite
and use binary64 round-trip parsing. Each of `bed`, `h`, `qx` and `qy` has
exactly `nx * ny` entries. The first entry is the southwest cell. Index
`y * nx + x` advances east within each row, then north to the next row.

The input keeps the supplied discharges, even in a partially flooded cell.
Before recording the initial state, the solver sets both discharges to
positive zero wherever `h <= dry_depth`. It repeats that operation after
each accepted update. No projection removes water. The trace therefore
records the effective state. Retain the study to reconstruct the raw inputs.

`steps` counts accepted updates from 1 through 100,000. `time` gives a positive
elapsed time in seconds. A time-stopped run shortens its final update as needed
to reach the requested time and fails if it would need more than 100,000 updates.
The shared `MAX_STEPS` constant defines the cap for both modes.

The [Rust contract](../../crates/hydroflow-model/src/hydraulic.rs) defines
`HydraulicStudy::validate`, which checks the product of the dimensions, the
length of each array, finite physical fields and nonnegative initial depth. Regenerate the schema from the repository root.

```sh
cargo run --locked -p hydroflow-model --example schemas
```

# Hydraulic verification study v1

The `verify-2d` command reads a UTF-8 JSON object conforming to the
[generated schema](hydraulic-study.schema.json). It supplies the complete
initial state and boundary conditions for the
shallow-water solver with optional Manning bed friction. See the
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
| `manning` | Optional bed roughness by zone. Omit for frictionless flow. |
| `scheme` | Optional [scheme](../science/models/second-order.md). Omit for first order. |
| `boundaries` | Optional conditions on the four grid sides. Omit for four mirror walls. |
| `stop` | Exactly one of `{"steps": 200}` or `{"time": 0.6564282340950668}`. |

All fields except `manning`, `scheme` and `boundaries` are required. The reader rejects unknown or duplicate keys and
requires integer tokens in integer fields. Floating-point inputs must be finite
and use binary64 round-trip parsing. Each of `bed`, `h`, `qx` and `qy` has
exactly `nx * ny` entries. The first entry is the southwest cell. Index
`y * nx + x` advances east within each row, then north to the next row.

## Manning roughness

When present, `manning` is an object containing `default`, `zones` and
`zone_ids`. Explicit `null` is invalid. The `default` object and each entry in
`zones` specify a finite, nonnegative coefficient `n` in s/m^(1/3) and a
nonblank `source` citing the basis for the value or documenting an assumption.
A zero coefficient is valid and also requires a source. The user supplies the
default. The solver uses it in every cell whose zone ID is `0`.

Supply one integer ID per cell in `zone_ids`, in the same row-major order as
`bed`. IDs `1` through the length of `zones` select the corresponding overrides
in order. For uniform roughness, supply empty `zones` and `zone_ids` arrays.
For example, on a two-cell grid the southwest cell can use the default and
the second cell can use the first override.

```json
{
  "default": {"n": 0.03, "source": "Assumed bed roughness for this synthetic example"},
  "zones": [{"n": 0.05, "source": "Assumed higher roughness in the second cell"}],
  "zone_ids": [0, 1]
}
```

The study retains the supplied default, zones and sources for replay. The
solver resolves their coefficients to a cell array before stepping.

## Boundary conditions

When present, `boundaries` is an object containing `west`, `east`, `south` and
`north`. Each condition applies along the entire side. To use the four-wall
default, omit `boundaries`. Explicit `null` is invalid.

| Condition | JSON form and meaning |
|---|---|
| Mirror wall | `"wall"` reflects the normal discharge. |
| Free outflow | `"outflow"` copies the interior state. The summary flags backflow and approximate use under critical or subcritical conditions. |
| Prescribed level | `{"level":{"stage_m":{"constant":2.0}}}` specifies the surface elevation in metres with the same datum as `bed`. Requires active subcritical flow on both sides of the face. |
| Prescribed inflow discharge | `{"discharge":{"inflow_m2_s":{"constant":0.125}}}` specifies strictly positive inward discharge per unit width in m²/s. Requires active subcritical flow on both sides. |
| Supercritical inflow | `{"supercritical_inflow":{"depth_m":{"constant":0.2},"inflow_m2_s":{"constant":1.0}}}` specifies depth in metres and strictly positive inward discharge per unit width. The prescribed depth must exceed `dry_depth`. Requires active supercritical inflow on both sides. |
| Periodic | `{"periodic":{"bed_offset_m":0.0}}` couples the side to its opposite. Both opposite sides must be periodic with equal and opposite finite offsets. |

At a periodic side, the solver adds the offset to the opposite bed elevation
when viewing the neighboring state through the seam. For a bed that drops
eastward by `0.25` m over one domain length, supply `0.25` at the west side and
`-0.25` at the east side. Both offsets are required even on a flat bed.

Prescribed level and inflow conditions also accept `tangent_m_s` in m/s. A
positive value points north on the west and east sides and east on the south
and north sides. Imposed level uses the exterior tangential velocity during
inflow and the interior velocity during outflow. Omitted `tangent_m_s`
resolves to `{"constant":0.0}` and is present when the study is serialized.
Explicit `null` is invalid.

### Time series

`stage_m`, `inflow_m2_s`, `depth_m` and `tangent_m_s` accept signals.
A signal is either a `constant` number or a `series`, as in this stage signal.

```json
{
  "series": {
    "interpolation": "linear",
    "samples": [
      {"time_s": 0.0, "value": 2.0},
      {"time_s": 30.0, "value": 2.1}
    ]
  }
}
```

Every series has at least one sample and starts at time zero. Times must be
finite and strictly increasing. Values must be finite and satisfy the
constraints of their field. `linear` interpolates between samples. `hold`
uses the most recent sample, including at the exact sample time. Both modes
hold the last value after the final sample. The solver uses data at the start
of each step and shortens the step to reach the next sample time exactly.

The model checks the static input constraints. The solver checks the local
flow regime at every prescribed face before the first update and before each
subsequent update. If a prescribed trace or interior state lies outside the
required regime, the simulation stops with a diagnostic.

## Initial state and termination

The input keeps the supplied discharges, even in a partially flooded cell.
Before recording the initial state, the solver sets both discharges to
positive zero wherever `h <= dry_depth`. It repeats that operation after
each accepted update. No projection removes water. The trace therefore
records the effective state. Retain the study to reconstruct the raw inputs.

`steps` counts accepted updates from 1 through 1,000,000. `time` gives a positive
elapsed time in seconds. A time-stopped run shortens its final update as needed
to reach the requested time and fails if it would need more than 1,000,000 updates.
The shared `MAX_STEPS` constant defines the cap for both modes.

The [Rust contract](../../crates/hydroflow-model/src/hydraulic.rs) defines
`HydraulicStudy::validate`, which checks the product of the dimensions, the
length of each array, finite physical fields, nonnegative initial depth and
Manning and boundary configuration. Regenerate the schema from the repository root.

```sh
cargo run --locked -p hydroflow-model --example schemas
```

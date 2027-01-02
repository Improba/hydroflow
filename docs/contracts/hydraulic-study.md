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
| `scheme` | Optional, [second order](../science/models/second-order.md) or [staggered](../science/models/staggered.md). New studies use staggered. Without it first order runs, as in earlier studies. |
| `boundaries` | Optional conditions on the four grid sides. Omit for four mirror walls. |
| `structures` | Optional [steps, weirs, dykes, gates and bridges](#structures), for the staggered scheme only. |
| `stop` | Exactly one of `{"steps": 200}` or `{"time": 0.6564282340950668}`. |

All fields except `manning`, `scheme`, `boundaries` and `structures` are required. The reader rejects unknown or duplicate keys and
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

When a [Study](resume.md#organize-the-input) omits `manning`, `validate`, `estimate` and `run` say that it has no
friction, and the run keeps this in its warnings. The same holds for an omitted `scheme`.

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
| Free outflow | `"outflow"` copies the interior state. The summary flags backflow and approximate use under critical or subcritical conditions. The result may then depend on the initial water. With the [staggered scheme](../science/models/staggered.md#6-limits) water leaves at its own speed and none comes in. |
| Prescribed level | `{"level":{"stage_m":{"constant":2.0}}}` specifies the surface elevation at the side, in metres with the same datum as `bed`. Requires active subcritical flow on both sides of the face, except with the [staggered scheme](../science/models/staggered.md). There the water outside stands still: use `river_inflow` for a river that enters. |
| Prescribed inflow discharge | `{"discharge":{"inflow_m2_s":{"constant":0.125}}}` specifies strictly positive inward discharge per unit width in m²/s. Zero is refused, even for a while in a series: use `"wall"` where no water enters. Requires active subcritical flow on both sides, except with the [staggered scheme](../science/models/staggered.md). |
| Supercritical inflow | `{"supercritical_inflow":{"depth_m":{"constant":0.2},"inflow_m2_s":{"constant":1.0}}}` specifies depth in metres and strictly positive inward discharge per unit width. The prescribed depth must exceed `dry_depth`. Requires active supercritical inflow on both sides. The [staggered scheme](../science/models/staggered.md) refuses it. |
| River inflow | `{"river_inflow":{"discharge_m3_s":{"constant":30.0}}}` specifies a total discharge in m³/s, zero or more, shared among the faces of its segment. Accepts dry cells and every regime. With the [staggered scheme](../science/models/staggered.md), also accepts `slope`, strictly positive. |
| River level | `{"river_level":{"stage_m":{"constant":2.0}}}` specifies the surface elevation in metres. Accepts dry cells and supercritical outflow. The [staggered scheme](../science/models/staggered.md) refuses it: use `level` for a known downstream level, `river_inflow` for a known discharge, `normal_depth` for a river that leaves. |
| Normal depth | `{"normal_depth":{"slope":0.001}}` lets water leave as uniform flow on this strictly positive slope. Lets no water in. Requires positive Manning roughness in every cell beside it. |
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

### Rivers

A [Study](resume.md#organize-the-input) can place each condition on a segment of
an edge. A river that crosses an edge usually needs a segment as wide as its
valley, with walls on the rest.

- `river_inflow` shares the discharge by conveyance under one level across the
  segment. Its volume is the integral of the signal to rounding. The segment may
  start dry. Give each separate channel a segment and a discharge of its own.
  Without discharge it is a wall.
  With the staggered scheme, give `slope`, that of the river before the edge, if you know it:
  `{"river_inflow":{"discharge_m3_s":{"constant":30.0},"slope":0.001}}`. It sets the level that shares the discharge, and requires positive
  Manning roughness in every cell beside it. Without it the critical level is used and a warning says so. No slope is ever guessed.
- `river_level` acts as a wall where the level stays below the bed and no water stands inside.
  Where water stands above a level that lies below the bed, it falls freely. Where
  water leaves too fast to see the level, it leaves freely. The summary gives the
  first such time as `first_loose_level_s`. Water can enter when the level outside
  is higher.
- `normal_depth` fits a river that leaves on a steady slope, far from the area
  under study. A slope that is wrong by a factor of two still bends the water
  surface over the backwater length upstream. The slope goes on past the edge and
  gives energy to the water, even to a film.

With the first and second order schemes, use `level` and `discharge` when the
calculation must stop outside their regime. The staggered scheme does not stop
for the regime.
A stage-discharge curve is not available.
See the [equations](../science/models/shallow-water-2d.md#63-rivers) and their
[limits](../science/limits.md).

### Time series

`stage_m`, `discharge_m3_s`, `inflow_m2_s`, `depth_m` and `tangent_m_s` accept signals.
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
hold the last value after the final sample. The solver shortens each step to
reach the next sample time exactly. The first-order and staggered schemes use data at the start
of the step, except for `river_inflow`, which uses the mean over the step.

The model checks the static input constraints. For `level`, `discharge` and
`supercritical_inflow`, the first-order and second-order schemes check the local flow regime at every face before the first update and before each
subsequent update. If a prescribed trace or interior state lies outside the
required regime, the simulation stops with a diagnostic. The [staggered scheme](../science/models/staggered.md#6-limits) makes no such
check: `level` and `discharge` accept dry cells and every regime there, and it warns of some uses.

## Structures

Each entry of `structures` is a line of cell sides where water passes only through the given openings.
Only the [staggered scheme](../science/models/staggered.md#7-structures) supports them. Every other scheme refuses the study.

```json
{
  "id": "sluice",
  "line": [[30.0, 10.0], [30.0, 14.0]],
  "openings": [
    {"top_m": 0.5, "contraction": 0.61, "coefficient": 0.95},
    {"bottom_m": [2.2, 2.3], "coefficient": 0.95}
  ],
  "source": "Survey of 2024"
}
```

| Field | Meaning |
|---|---|
| `id` | Nonblank name, unique among structures |
| `line` | At least two points `[x, y]` in metres from the southwest corner of the grid. In a [Study](resume.md#organize-the-input), projected easting and northing |
| `direction` | Optional `[x, y]` along the jet, of any length, for instance along bridge piers. Omit for the perpendicular to each segment |
| `openings` | One above the other, along the whole line. An empty list makes a wall. For a gate in a dyke, use a separate structure on its part of the line |
| `bottom_m` | Crest or sill elevation, one number or one per point of the line, linear in between. Omit for the ground. Higher ground takes its place |
| `top_m` | Optional edge of a gate or deck, in the same two forms, above `bottom_m` |
| `contraction` | Required with `top_m` and refused without it, above 0 and at most 1. Share of the height between bottom and top that the jet fills. Higher ground hides the lower part of that height without raising its ceiling |
| `coefficient` | Required, above 0 and at most 1.5. Share of free width times discharge coefficient |
| `source` | Nonblank citation or documented assumption |

The structure takes the sides between two cells whose centres the line separates, by the [rule of the sheet](../science/models/staggered.md#7-structures).
The reader refuses, and names the structure and the segments, point or opening:

- a point more than 1e-6 m outside the grid. Within that distance of a side, inside or outside, it lies on the side: this only allows for the
  rounding of projected coordinates;
- a line that separates no two neighbouring centres, for instance one that is too short or follows a side of the domain;
- a line that passes twice between the same two centres, if it turns by more than a right angle in between, or if a side of the domain, another
  part of the line or another structure comes within 1 mm of it there. This covers a line that comes back over itself and two parts less than a cell apart;
- a line that passes three times or more between the same two centres. Simplify such a survey to the scale of the grid;
- two structures on the same cell side, or two coefficients above 1 on successive cell sides;
- two openings that overlap in height anywhere along the line, its ends included, even below the ground;
- an opening whose useful height lies below the ground along the whole line, or whose jet runs along every open cell side. On a cell side,
  an opening less than 1e-4 m high counts as closed, for its width and its discharge alike;
- a `direction` parallel to a segment that carries a cell side.

Keep the structure out of `bed`, or the ground will stand in its openings.

The summary lists `structures` like the run [diagnostics](diagnostics.md#water-through-structures).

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

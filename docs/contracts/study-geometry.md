# Study domain, probes and sections

The regular grid in `domain.grid` defines the full computational rectangle.
Its shape follows `columns`, `rows`, `cell_width_m` and `cell_height_m`.
The origin and pixel registration locate the rectangle in `domain.projected_crs`.
Terrain and any initial-state arrays cover every cell in grid storage order.
Boundary conditions use the existing indexed segments on the four outer edges.
To change the computational footprint, prepare the replacement grid, its terrain,
its initial state and its edge segments together. This contract accepts a single
axis-aligned rectangle on a regular grid with complete terrain coverage.

## Registration

All points use `easting_m` and `northing_m` in the same metric projected
CRS as the grid. Check the CRS and axis units against the source before
assigning an EPSG code. Transform external coordinates before inserting them
in the study. HydroFlow validates the declared grid registration and bounds.
An EPSG number alone cannot confirm the source projection or units.

Columns increase eastward. The first row starts in the north for
`north_to_south` and the south for `south_to_north`. Set `origin_corner`
to match that choice. With `cell_corner` registration, the origin is the first
cell's outer west corner. With `cell_centre` registration, recover that
corner by shifting the origin half a cell west and half a cell opposite the
row direction. The opposite outer edge is one full grid width or height
farther along the corresponding storage axis.

## Optional geometry

Add `probes` and `sections` inside `domain`. Each `id` is a nonblank label
of at most 160 characters without ASCII control codes. IDs are case-sensitive,
and each ID must be unique across both lists. A probe has one horizontal point.
A section has a `start` and an `end`, in that order. The segment between them
must be straight and have a finite positive length. The grid rectangle is
convex, so checking both endpoints also bounds the segment. Sections along
grid edges are supported.

The following fields can be added to the `domain` of the
[dummy study](../../crates/hydroflow-model/examples/dummy.json).

```json
{
  "probes": [
    {"id": "bridge", "point": {"easting_m": 700002.75, "northing_m": 6599998.25}}
  ],
  "sections": [
    {
      "id": "reach",
      "start": {"easting_m": 700000.25, "northing_m": 6600000.75},
      "end": {"easting_m": 700010.25, "northing_m": 6599993.25}
    }
  ]
}
```

Points on the rectangle's edges and corners are within bounds. A point on
an exterior edge belongs to the adjacent cell. For an interior edge, the
higher storage index wins along that axis. Where two interior edges meet,
both axes use this rule. The grid uses its registered cell edges directly,
with no tolerance for points outside the rectangle.

The solver uses the same inputs whether geometry is present or absent.
Probes and sections describe locations for examining results after execution.
The `verify-2d` command uses its own [verification contract](hydraulic-study.md).

## Resolution and replay

Omitted lists resolve to empty lists. Explicit `null` is invalid. The resolved
study omits empty lists, preserving the bytes and digest for previously
resolved studies. Populated lists keep their order and are part of the study
digest. The archive retains them in `study.resolved.json` for replay.

# Study exclusion mask and probe applicability

`domain.exclusion_mask` records areas where the study's point readings are
excluded. It is optional. Its flags describe result applicability. The solver
still evaluates the full computational rectangle and uses the same model
parameters. The model sheet describes the physical assumptions behind a review
of applicability. [2D model applicability](../science/models/shallow-water-2d.md#4-applicability)

## Input and registration

Store one Boolean in `excluded` for every cell. Write successive rows in the
study grid's storage order and successive columns west to east. `true` marks
an excluded cell and `false` marks a clear cell. Supply a complete raster,
including when every flag is `false`. [Study geometry](study-geometry.md)

Set `registration.kind` to `registered` after checking the mask's horizontal
CRS, pixel registration and cell alignment and placing its flags on the study
grid. Copy the checked `projected_crs` and `grid` into `registration`. The
study validator requires both copies to match the domain declarations exactly
and each registered grid edge to have a distinct coordinate on its axis. It
rejects an incorrectly sized raster with either registration kind. Transformations
and source checks happen during mask preparation. Matching declarations alone
cannot verify the source coordinates.

Use `registration.kind` of `unverified` with a `reason` if the CRS or spatial
registration remains uncertain. Use `provenance.source` to identify the evidence
or authoring record and `provenance.description` to describe the exclusions and
how the flags were prepared. Supply `provenance.source_sha256` when a source
digest is available. The optional digest identifies source bytes.

Add the following to the domain of the
[dummy study](../../crates/hydroflow-model/examples/dummy.json) to exercise a
synthetic mask.

```json
{
  "exclusion_mask": {
    "registration": {
      "kind": "registered",
      "projected_crs": {"epsg": 2154},
      "grid": {
        "columns": 4,
        "rows": 3,
        "origin_easting_m": 700000.25,
        "origin_northing_m": 6600000.75,
        "origin_corner": "north_west",
        "pixel_registration": "cell_corner",
        "axis_order": "easting_northing",
        "row_order": "north_to_south",
        "cell_width_m": 2.5,
        "cell_height_m": 2.5,
        "missing_data": "reject"
      }
    },
    "provenance": {
      "source": "Synthetic mask fixture",
      "description": "Selected cells in the northwest corner for the applicability test"
    },
    "excluded": [true, true, false, false, true, true, false, false, false, false, false, false]
  }
}
```

## Reading the result

The probe uses the study's metric projected coordinates. Classification uses
the union of closed excluded cell rectangles and the exact registered grid edges
with zero coordinate tolerance. An edge or corner shared only by excluded cells
in the surrounding directions is inside the union. An edge or corner adjacent
to both excluded and clear space is on the union boundary. On the outer grid
edge, the region beyond the grid also contributes to the union boundary.

| Status | Detail | Meaning |
|---|---|---|
| `excluded` | `position: inside` | The point lies in the interior of the excluded area. |
| `excluded` | `position: edge` | The point lies on the excluded boundary, which also excludes the point. |
| `outside_mask` | | The point lies within the grid and outside the excluded area. |
| `unverified` | `reason: missing_mask` | The study omits the mask. |
| `unverified` | `reason: registration` | The supplied mask has uncertain or unusable registration. |
| `unverified` | `reason: outside_domain` | The point lies beyond the coverage of the registered grid. |

Display the status beside the recorded peak. A pair of `outside_mask` statuses
passes this spatial check for a difference. All other pairs require withholding
the difference. Check run completeness and the scientific evidence separately.
[Probe applicability correction](../../validation/reports/gates/r0/probe-review/README.md)

The resolved study omits an absent mask and rejects explicit `null`. A populated
mask is part of `study.resolved.json` and the study fingerprint so classification
uses the run's retained input during replay.

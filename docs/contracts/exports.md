# Verified run exports

Create an export from a published [run directory](run-directory.md) by
supplying its `run_id` and a `kind` of `series`, `fields` or `study`.
Export verifies the run inventory, scheduled frame coverage and Zarr metadata
before reading results. It checks the digest and size of each copied
artefact again as it writes the export. An integrity error aborts
publication.

The response identifies the immutable bytes with `run_id`, `kind`,
`sha256`, `size_bytes`, `filename` and `media_type`, and includes the
run `state` and result `quality`. HTTP downloads use the run ID and
digest. MCP returns the same reference for retrieval. The CLI can save
the verified bytes to a local destination that does not already exist.
The server selects the storage location. Every retrieval verifies the
digest before returning payload bytes. An export is a snapshot of the
verified run, so a change to the original archive does not rewrite it.

## Result quality

| Quality | Interpretation |
|---|---|
| `complete` | Execution completed and every scheduled field frame is present. Use the run's warnings and diagnostics to assess hydraulic applicability. |
| `partial` | Execution was interrupted or cancelled. Export includes the available result prefix. |
| `failed` | Execution failed. Available results remain labelled as failed. |
| `unconverged` | Hydraulic execution failed at the global accepted step limit before reaching the target. |
| `pending` | The run is queued or running. Export requires a published terminal archive. |

The filename includes the quality. The payload also carries quality, model
and state so the labelling survives download. Incomplete runs may have no
field frames. In that case the fields export is unavailable, the series
export still includes a metadata row and the study export retains the archive.

The CLI also writes [hazard maps](hazard.md#raster-export) as GeoTIFF rasters.

## Series CSV

The UTF-8 table uses comma delimiters, a header, CRLF line endings and
double quotation marks around labels. If a probe or section identifier
begins with an apostrophe or a spreadsheet formula marker after optional
whitespace, another apostrophe precedes it in the export. This keeps the
identifier as text when viewed in a spreadsheet. The study keeps the
original identifier.

The first row has `source=run` and records publication state, result
quality, numerical model, the study's UTC start time, horizontal CRS,
vertical datum, pixel registration, row order and frame coverage. Each
sample row repeats that context. Add `elapsed_s` whole seconds to
`start_time_utc` to locate the sample. Coordinates are metres in the
study CRS in easting, northing order. The value's unit appears in
`unit`. An unregistered diagnostic unit is empty.

- `source=diagnostic` contains the verified stored samples in emission order.
- `source=probe` contains the requested registered probe's samples for
  each stored horizontal field. The containing cell follows
  [study geometry](study-geometry.md). Hydraulic speed is the Euclidean
  norm of the saved east and north velocities when both are available.
- `source=section` contains discharge in `m3/s` at each stored frame.
  The directed segment is split at cell edges. Each span uses its
  containing cell, with the same edge convention as probes. Add the
  span lengths multiplied by the cell's depth and depth-averaged
  velocity along the left normal to the section. Reversing the section
  reverses the sign. This is a calculation from saved cell-centred
  fields. Where the segment cuts only part of a cell divided by
  [fine zones](fine-zones.md), the discharge can be wrong. The run's warnings
  say when a section meets such a cell. Use the run diagnostics for finite-volume boundary balances.

The `applicability` column describes the sampled or derived value. A
probe requires at least one saved horizontal field. Section discharge
requires the hydraulic model and saved depth and both velocity components.
An unavailable or unrepresentable sample has a blank value and an
applicability label. Synthetic model samples are labelled `dummy`.

## Fields package

Unpack the ZIP and open `fields/` as a Zarr v3 group. It has the same
axes, registration, precision, units, gzip chunks and time metadata as
the [run directory](run-directory.md) and uses no sharding. Each ZIP
entry uses the stored method to preserve the original bytes. The leading
`export.json` records state, quality, model, verified stored and
scheduled frame counts, study digest and the field inventory with SHA-256
and lengths relative to the package root.

## Portable study package

Unpack the ZIP to obtain `run/`, a complete verified archive with
`study.resolved.json`, `manifest.json`, referenced `inputs/` entries and
all other listed run artefacts. Version 1 studies embed the terrain and
forcing needed by the solver. The package keeps archived input copies
and their references even when replay uses the inline values. The
manifest retains provenance, warnings, diagnostics and the archived
terminal state. The leading `export.json` records the same coverage and
quality metadata as the fields package. The run inventory is in
`run/manifest.json`.

Verify the extracted archive with the run directory reader. Start a
fresh run from `run/study.resolved.json` using the recorded engine,
precision and thread configuration when checking replay hashes. For a
compatible interrupted hydraulic run the bundle also preserves any
inventoried restart checkpoint.

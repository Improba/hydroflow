# Local Studio service

The Studio uses the same loopback HTTP service, study contract and worker
as the [local API](http.md). Build the frontend and start the service from
the repository root.

```sh
npm --prefix front ci --ignore-scripts --no-audit --no-fund
npm --prefix front run build
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-server --bins
target/ci/hydroflow-server --root .work/runs --port 0 --studio-dir front/dist
```

Open the URL printed by the server. The first command prepares the
frontend dependencies. With the binaries and build directory available,
the Studio, examples, saved studies and results can be opened offline.
Without `--studio-dir`, the server starts with the existing HTTP and MCP
interfaces. The build directory must be separate from the run root.

The listener binds to `127.0.0.1` and uses the existing loopback Host and
same-origin checks. It serves the frontend index, `/THIRD-PARTY-NOTICES.md`
as plain text and recognised files in `assets/` from the built directory.
Static reads reject symbolic links and
hard links under that directory. The Studio can contact the same origin
and optionally request imagery from the
[IGN WMS endpoint](https://data.geopf.fr/wms-r). The optional basemap stays
off until the engineer opts in from the georeferenced Plan view. A request
can disclose the viewed extent to the imagery service. The server makes
no network requests to obtain imagery.

## Languages

Studio is in English and French. It starts in the language of the browser,
or in English when the browser asks for another one. The `FR | EN` choice
in the header applies at once and keeps the entries in progress. The
browser remembers it. Numbers and dates follow the language. Units,
identifiers and the names that a person gave stay the same.

Every displayed number can be copied and typed again. Spaces can group
thousands. French takes a decimal comma or point. English takes a point and
refuses every comma, as `1,234` could mean two values. A text keeps
the reading of the language where it was typed: a change of language never
makes it valid, invalid or different.

The texts are in `front/src/lang/en` and `front/src/lang/fr`. The English
list sets the keys, so a text missing in French stops the compilation.

The server sends its sentences in English, with a [code](http.md) beside
the ones it knows. Studio translates from the code. It shows a sentence
without a code in English. The same template writes a sentence and
recognises it, and no sentence fits two codes. Archives store only the
sentences, so this translates earlier runs without changing any archive.

## Studio routes

These routes support the built frontend. Paths are relative to
`/api/v1/studio`.

| Method | Path | Purpose |
|---|---|---|
| GET | `/examples` | Read `{examples: [{id, name, model, description}]}` |
| GET | `/examples/{id}` | Open the example as a [study](README.md) |
| GET | `/studies` | Read `{studies: [{id, name, model}]}` ordered by name and ID |
| POST | `/studies` | Save a study supplied as a JSON object |
| POST | `/studies/variant` | Duplicate and save a study under a distinct name |
| GET | `/studies/{id}` | Reopen a saved study and verify its resolved digest |
| POST | `/validate` | Validate a full study and return its resolved digest |
| POST | `/estimate` | Estimate the resources and duration of a full study |
| POST | `/launch` | Launch a full study using its validated digest |
| POST | `/terrain/map` | The same request, for a drawing: missing heights are `null` |
| POST | `/terrain/domain` | Prepare a study domain from a verified imported artefact |
| POST | `/terrain/ign` | Prepare a study domain using the pinned IGN catalogue |
| GET | `/runs/{run_id}` | Read the published archive metadata described below |
| GET | `/runs/{run_id}/frames/{index}/{field}` | Read one decoded binary field slice at a stored output time |
| POST | `/runs/{run_id}/series` | Read one sampled point or section from a verified archive |
| POST | `/runs/{run_id}/profile` | Read the cell spans along a directed segment at one saved frame |
| GET | `/runs/{run_id}/peaks/{field}` | Read the per-cell maximum of saved depth or speed |

`fictional-wave` is a synthetic water release on a fictional valley.
`lake-at-rest` is a synthetic stationary hydraulic example. Both have a
projected grid for testing the georeferenced Plan view. Their bed
elevations and depths are synthetic. `dummy-signal` is a software diagnostic.
Each example opens without running the solver.

Save and reopen return HTTP 200 with `{id, study, resolved_study_sha256}`.
The ID equals the resolved study digest used by the local API and run
archives. The server validates the submitted study and publishes a local
file under `.studio-studies/` in the run root. Saving the same resolved
study reuses its ID. Saving changed inputs creates a new entry. Changes
to saved study files can cause verification to fail.

The variant route accepts `{study, name}` and returns the same saved study
response. It applies the [variant operation](study-estimate.md) used by
the CLI, HTTP and MCP, then publishes the copy using the saved study rules.
The request limit includes 2 KiB for the name and JSON wrapper on top of
the saved study limit.

Save, validation, estimate, and launch take the full version 1 study as
`application/json`, up to 544 MB (four million cells in full precision)
for these Studio routes and the corresponding saved file. Validation, estimate and launch return
the same response objects as the [local API](http.md). For launch, send
the digest from validation in the `X-HydroFlow-Study-SHA256` header. The
server verifies it before allocating a run and returns HTTP 409 if the
study changed. Use the run ID with the standard monitor, events and
cancellation routes. Other request bodies retain the 2 MiB local API limit.

Studio, the drafts and MCP take every grid that the engine takes: the
[application limits](resume.md#size-limits) are the only ones. The browser holds
the exact values of the run on screen, about 0.8 GB for four million cells.

The map cuts the grid in blocks of n by n cells, so that none is thinner than a
pixel, and says so when n is not 1. Each cell is in one block. The cells left at
the east and south join the last one. A block is wet if one of its cells is, and
shows the water value furthest from zero. Without water, an unknown cell comes
first, then a missing one. It is hatched if one of its cells is excluded. The
ground is the mean of the known heights. Zooming in lowers n, to 1 unless a side
of the grid exceeds 8,192 cells or the graphics card allows less. Values read at a place always come from the exact cell.

## Terrain domains

The browser sends a GeoTIFF or ZIP through the
[existing terrain upload API](terrain.md#http-and-mcp). Use the resulting
`artefact_sha256` in a request to `/terrain/domain`. The server opens
the locally stored import by digest and verifies its bytes. The body
requires `artefact_sha256` and `bed`, and accepts optional
`requested_extent` and `block_size`. The extent uses Lambert-93 metre
coordinates `min_easting_m`, `min_northing_m`, `max_easting_m` and
`max_northing_m`. An omitted extent selects the whole raster. A supplied
extent that passes an edge of the raster by less than one source cell
comes back to that edge, because tiles seldom start on a round number.
Further out it is refused. It then snaps inward to source cell
edges. The positive integer block size defaults to one. The service
takes the arithmetic mean within each whole block and discards partial
blocks at the ends of the storage axes. Cell order and registration
follow the source grid. The response is `{domain, report}`. The report
describes the selected grid and its quality. The domain retains the
source provenance, transformations, and import digest.

Send `requested_extent`, `cell_size_m`, and `bed` to `/terrain/ign`.
The request uses the same extent fields and output size rules as the
[registered IGN command](terrain.md#registered-ign-terrain-by-area).
The response includes the requested and actual grid extents, pinned
source provenance, transformations, quality, and complete `domain`.
The service reads the registered terrain cache under
`<run-root>/terrain-cache` by default. An operator can supply
`--terrain-cache PATH` at startup to share a cache with the CLI.
Set `allow_network` to `true` for the individual request to download
missing tiles. This requires `curl` and sends only the pinned WMS tile
requests to `https://data.geopf.fr`. An omitted or false value uses
the cache offline. The server verifies tile size and SHA-256 before
use, refuses redirects, and fails if a cached tile has changed.
Client request bodies accept coordinates and digests for these routes.

An imported raster requires either a bed assumption
`{"kind":"assumption","description":"…"}` or supplied bathymetry
`{"kind":"bathymetry","source":"…"}`. Choose bathymetry when the imported
raster already incorporates the cited riverbed data. IGN uses the pinned
heights with an assumption. Both routes require complete selected
elevations and limit the output to four million cells. A selected block is
missing if any source cell in the block is missing. Invalid requests
and missing output cells return HTTP 400. A missing imported digest
returns HTTP 404. Verification failures and unavailable cache tiles
return HTTP 409.

## Field slices

Published archive metadata is `{study, manifest, quality, frame_count, period_s}`,
with `codes` when the manifest has [known warnings](#languages).
The server assigns the same result quality as the [export contract](exports.md).
The resolved study contains the native grid registration, projected CRS,
vertical datum and field names, units and sampling. The manifest contains
the run state, provenance and diagnostics. Frame index zero starts at the
study's start time. Each subsequent index advances by `period_s` seconds.
The frame count is the actual number available and can be zero or a
partial prefix for an unsuccessful terminal run.

A successful slice has media type `application/octet-stream` and one
little-endian IEEE 754 binary64 value per sample. For a grid, columns
advance east and rows follow the study's `row_order`. The client uses
the study's `origin_corner` and `pixel_registration` to locate the
first cell and its edges. A scalar field has one sample. The ETag is
the quoted SHA-256 digest of the response bytes. No HTTP content
encoding is applied.

The reader verifies the [run directory](run-directory.md) and checks the
requested stored chunk against the inventory when decoding. The
[digest-based API](http.md#events-and-binary-results) also provides the
original gzip chunk for interchange. Opening a run verifies its whole archive.
A kept value only serves to show a list or to read on in one of the last two
opened archives, whose chunks are still checked. Every opening and every launch
verifies again, and a failure forgets the value before the answer.

An invalid study or malformed digest returns HTTP 400. A missing example,
study, run or frame returns HTTP 404. An active run without a published
archive or a failed verification returns HTTP 409. Use the existing
[run monitor and events](http.md#events-and-binary-results) for active runs.

## Saved observations

The three sampling routes above use the local Studio service only.
At most two archive sampling operations run concurrently. Each POST accepts
a JSON object up to 16 KiB. Identifiers are JSON strings. A point or
endpoint is a projected `{easting_m, northing_m}` object in metres.

- Request a series with `{"target":"probe","id":"Bridge"}` or
  `{"target":"section","id":"Outlet"}`. For an unsaved location, send
  `target` set to `point` and a `point`, or `segment` with `start` and `end`.
  The response contains `source` and `data`. The source identifies the run,
  state, quality, model, start time, stored and scheduled frame counts, sampling
  period and actual interval. The interval is null without saved frames.
- Each point sample provides the frame index, elapsed seconds, depth in metres,
  east and north velocities and speed in m/s, and wetness. Unavailable numbers
  are null. A section that meets a cell divided by [fine zones](fine-zones.md)
  carries a `note`: its discharge and peak use the mean of each study cell, so they can be
  wrong where the section cuts only part of a divided cell. Without such a cell there is no `note`.
  A section uses the same directed walk and signed discharge in m³/s
  as the [CSV export](exports.md). The first saved occurrence wins peak ties.
  Point peaks are calculated from the sampled series, with the same cadence
  as the saved fields. No separate higher-frequency probe record is implied.
  The CSV method identifies how values were sampled. The separate
  [mask decision](exclusion-mask.md) concerns where they can be used.
- A profile accepts a section or directed segment with a zero-based
  `frame_index`. Distances are measured from the first endpoint in metres.
  Ordered spans report the native row and column, bed, depth, water surface,
  velocity components, speed and wetness. A section crosses the flow. A
  longitudinal profile follows it. Neither operation interpolates between
  cells. With [fine zones](fine-zones.md), the surface of a divided cell comes from its
  wet fine cells, and is null in a run that did not store it. A missing field stays unavailable. With zero frames only the bed
  is available and the elapsed time is null.
- Field `depth` reduces the saved depths. Field `speed` reduces the length
  of each simultaneous pair of velocity components. Extrema between saved
  frames are unknown. Above the study dry threshold a cell is wet. Smaller
  positive depths are retained numerically, including for all-dry cells.

Peak maps use `application/octet-stream`. A four-byte unsigned little-endian
length precedes that many bytes of UTF-8 JSON. The metadata identifies the run,
grid, quantity, unit, start time, quality, state, dry threshold, frame counts
(expected, available and sampled), period and first and last sample times.
Then follow one little-endian binary64 value per cell and a separate byte per
cell, both in native grid order. The bytes encode missing (0), always dry (1),
wet at least once (2), and unknown wetness (3). Missing values have a zero
placeholder. A missing component prevents a speed estimate. Without depth,
speed can be read but wetness cannot be inferred. A corrupted archive fails
verification instead of turning into gaps.

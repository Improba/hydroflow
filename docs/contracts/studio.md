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

## Studio routes

These routes support the built frontend. Paths are relative to
`/api/v1/studio`.

| Method | Path | Purpose |
|---|---|---|
| GET | `/examples` | Read `{examples: [{id, name, model, description}]}` |
| GET | `/examples/{id}` | Open the example as a [study](README.md) |
| GET | `/studies` | Read `{studies: [{id, name, model}]}` ordered by name and ID |
| POST | `/studies` | Save a study supplied as a JSON object |
| GET | `/studies/{id}` | Reopen a saved study and verify its resolved digest |
| GET | `/runs/{run_id}` | Read the published archive metadata described below |
| GET | `/runs/{run_id}/frames/{index}/{field}` | Read one decoded binary field slice at a stored output time |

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
to saved study files can cause verification to fail. Write requests use
`application/json` and the local API's 2 MiB limit.

## Field slices

Published archive metadata is `{study, manifest, frame_count, period_s}`.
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
original gzip chunk for interchange. Verification currently reopens the
archive on each request, so reading cost grows with archive size.

An invalid study or malformed digest returns HTTP 400. A missing example,
study, run or frame returns HTTP 404. An active run without a published
archive or a failed verification returns HTTP 409. Use the existing
[run monitor and events](http.md#events-and-binary-results) for active runs.

# Local HTTP API v1

The service runs [hydraulic studies](resume.md) for research and
[synthetic tests](../architecture/dummy.md). Use a trusted local Linux
directory. Start the server and its worker from the same build.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-server --bins
target/ci/hydroflow-server --root .work/runs --port 0
```

Read the URL from the first line of stdout. Port zero selects an available
port. The server binds to `127.0.0.1`. Requests use a loopback host and,
when present, a matching browser origin. There are no accounts or remote
access controls. Keep the listener private and use one server per root.
Use `--studio-dir` to add the [local Studio service](studio.md). The `/mcp`
route also serves [study activity](study-activity.md) for calls from either MCP transport.

## Example

In another terminal set `base` to the printed address, including the port.
The launch request returns HTTP 202 and the ID immediately. Set `id` to
that ID for the subsequent calls.

```sh
study=crates/hydroflow-model/examples/channel.json
curl --json '{}' "$base/api/v1/models"
curl --json '{"document":"limits"}' "$base/api/v1/document"
curl --json "@$study" "$base/api/v1/studies/validate"
curl --json "@$study" "$base/api/v1/studies/estimate"
curl --json "@$study" "$base/api/v1/runs"
curl -N "$base/api/v1/runs/$id/events"
curl "$base/api/v1/runs/$id"
curl --json '{}' "$base/api/v1/runs/list"
```

Call `studies/estimate` and read its `assumptions` before you launch. They carry the warnings
about the study, such as the limits of its scheme. `studies/validate` does not give them.

See the [generated OpenAPI document](openapi.json), also available at
`GET /api/v1/openapi.json`. All paths below start with `/api/v1`.

| Method | Path | Request and result |
|---|---|---|
| POST | `/models` | Send `{}` to discover model identifiers, labels and documents |
| POST | `/document` | Send `{"document":"sheet","scheme":"staggered"}` or request `limits`, `matrix` or `report` without `scheme`. An omitted `scheme` gives the first-order sheet. Returns source, media type and embedded content |
| POST | `/terrain/upload-chunk` | Upload a chunk of [terrain bytes](terrain.md) by expected SHA-256, total size and offset. Returns the next offset |
| POST | `/terrain/import` | Verify a complete upload and return its terrain report and artefact reference |
| POST | `/runs/{run_id}/resume` | Empty body. Continue a verified interrupted hydraulic run. HTTP 202 returns the new ID and study hash |
| POST | `/studies/validate` | A [study](README.md), or `{"study_sha256":"DIGEST"}` alone for a saved one, returns its resolved hash. `/studies/estimate` and `/runs` accept the same |
| POST | `/studies/estimate` | A study returns the grid cell and frame counts, estimated step, runtime, memory and output ranges, and assumptions |
| POST | `/drafts` | Start a [study draft](mcp.md#from-terrain-to-a-study) from optional `answers`. Returns everything missing |
| POST | `/drafts/answer` | Send `draft_id`, `version` and `answers`. An older `version` returns 409 |
| POST | `/drafts/read` | Send `draft_id` to read the draft |
| POST | `/drafts/finish` | Send `draft_id` and `version`. Saves the study and returns its digest, or 400 with everything missing |
| POST | `/studies/variant` | Send a `study` object and a distinct `name`. Returns the full study with the new name for editing |
| POST | `/runs` | Send a study. The optional [target](../guides/cuda.md) query parameter accepts `cpu` (default) or `cuda`. Invalid or repeated targets and failed device probes return 400 before queuing. Success returns the ID and resolved hash |
| POST | `/runs/list` | `{}` returns run summaries with `model` and `quality` per row. An optional `state` string filters them. `damaged_run_ids`, when present, names the runs whose files cannot be read, whatever the filter. Opening one returns 409 |
| POST | `/runs/place` | Send `run_id` and a `place`, as for the [MCP tool](mcp.md#workflow) `read_place`. Returns the [maxima, arrivals and durations](hazard.md#read-at-a-place) there |
| GET | `/runs/{run_id}` | Inspect result quality and the live or terminal manifest with file references |
| GET | `/runs/{run_id}/monitor` | Read state, quality, latest progress and the last warning when available |
| GET | `/runs/{run_id}/events` | Follow progress as server-sent events until a terminal state |
| POST | `/runs/{run_id}/cancel` | Empty body. HTTP 202 acknowledges the request. Inspect the final state |
| POST | `/compare` | Send `left_run_id` and `right_run_id` to quantify differences. The comparison carries both quality labels |
| GET | `/runs/{run_id}/fields/{sha256}` | Retrieve one verified binary chunk by its manifest digest |
| POST | `/campaigns` | Send an [inline campaign bundle](campaign.md#inline-bundle). HTTP 202 returns `campaign_id` |
| GET | `/campaigns/{campaign_id}` | Read the [campaign report](campaign.md#report) using the ID in the path. Send an empty body |
| POST | `/exports` | Send `run_id` and a `kind` of `series`, `fields` or `study` to prepare a download |
| POST | `/exports/series` | Send `run_id` to prepare a CSV download. Shares the MCP `export_series` contract |
| GET | `/runs/{run_id}/exports/{sha256}` | Download the verified file referenced by its run and content digest |

A hydraulic study configures worker count and wall-clock allowance in
`numerics`. Read [diagnostics](diagnostics.md) from the inspection
manifest and check [evidence scope](../guides/cli.md#discover-available-models)
before interpreting a result. Comparisons require matching models.

For JSON requests use `Content-Type: application/json`. Request bodies
are limited to 2 MiB. Duplicate keys, positional arguments and fractional
tokens for integer fields (including `42.0`) are invalid. Omitting `state`
is distinct from `null`, which is invalid, and from a known value such as
`"completed"`. Input errors return HTTP 400. A missing run, chunk or
export returns 404. Conflicting state and failed archive verification
return 409. Correct the request before retrying.

Error bodies and the responses that carry warnings, notes or missing
answers can also have a `codes` object. Each key is a sentence of the
response, unchanged. Its value is `{code, values}`, where `code` is stable
and `values` lists the texts and numbers in the sentence. A value can be
another `{code, values}`. A sentence without a code is absent from
`codes`. Commands, MCP tools and saved files carry only the sentences.

A response can gain fields. A client must ignore those it does not know.

For campaigns, an unknown ID returns 404. An active campaign coordinator in
the same root, or a coordinator that stopped before saving a terminal
report, returns 409 on the corresponding launch or result operation.

## Events and binary results

An SSE subscription starts at the beginning of the log. Each `progress`
or `warning` event carries a JSON object with `step`, `total_steps` and
`elapsed_s`. A warning also has `warning` text. A `state` event carries
the terminal `state` and `quality`. A read failure after headers produces an `error`
event with a `message`. Close a browser EventSource on termination to
prevent automatic replay.

Use the `sha256` of a field **chunk** from the manifest. The body is the
stored gzip member with media type `application/octet-stream`. Its ETag
is the quoted digest of those exact bytes. Metadata and arbitrary paths
are outside this route. The [archive contract](run-directory.md) defines
the sample layout. JSON results contain references and summaries only.

An export response returns `artifact` metadata and a relative
`download_path`. Download from that path on the same local server.
The response carries `Content-Disposition` with the suggested filename
and an `ETag` with the quoted SHA-256. CSV uses `text/csv; charset=utf-8`.
Field and study archives use `application/zip`.

The `HydroFlow-Result-Quality` header labels field and export downloads.
`pending` denotes a queued or running calculation. A `complete` result
reached the requested stop. `partial` denotes an interrupted or cancelled
calculation. A run that exhausts the hydraulic step budget is
`unconverged`. Other failed runs have quality `failed`. For the bounds on
physical interpretation, check the model documentation and the run diagnostics.

## Index and verification

The server reconciles a local redb index (`.index.redb`) with run directories
on startup and before listing. This includes runs started from the CLI.
Only run directories are authoritative. With the server stopped, moving
the index aside and restarting rebuilds the list. The first
listing verifies every finished run. Later ones verify a run again only when its
manifest has changed, and opening a run always verifies it.

The [operation registry](../../crates/hydroflow-app/src/operations.rs)
describes the paths, methods, typed arguments and responses. The generator
keeps input and output definitions separate. After changing a contract run
`cargo run --frozen --profile ci -p hydroflow-server --example openapi`.
The [HTTP tests](../../crates/hydroflow-server/tests/http.rs) require loopback
and the sibling worker. They cover index reconstruction, invalid requests,
stream closure, cancellation and binary integrity.

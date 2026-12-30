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
Use `--studio-dir` to add the [local Studio service](studio.md).

## Example

In another terminal set `base` to the printed address, including the port.
The launch request returns HTTP 202 and the ID immediately. Set `id` to
that ID for the subsequent calls.

```sh
study=crates/hydroflow-model/examples/hydraulic.json
curl --json '{}' "$base/api/v1/models"
curl --json '{"document":"limits"}' "$base/api/v1/document"
curl --json "@$study" "$base/api/v1/studies/validate"
curl --json "@$study" "$base/api/v1/runs"
curl -N "$base/api/v1/runs/$id/events"
curl "$base/api/v1/runs/$id"
curl --json '{}' "$base/api/v1/runs/list"
```

See the [generated OpenAPI document](openapi.json), also available at
`GET /api/v1/openapi.json`. All paths below start with `/api/v1`.

| Method | Path | Request and result |
|---|---|---|
| POST | `/models` | Send `{}` to discover model identifiers, labels and documents |
| POST | `/document` | Send `{"document":"sheet"}` or request `limits`, `matrix` or `report`. Returns source, media type and embedded content |
| POST | `/terrain/upload-chunk` | Upload a chunk of [terrain bytes](terrain.md) by expected SHA-256, total size and offset. Returns the next offset |
| POST | `/terrain/import` | Verify a complete upload and return its terrain report and artefact reference |
| POST | `/runs/{run_id}/resume` | Empty body. Continue a verified interrupted hydraulic run. HTTP 202 returns the new ID and study hash |
| POST | `/studies/validate` | A [study](README.md) returns its resolved hash |
| POST | `/runs` | A study starts a fresh local worker and returns its ID and resolved hash |
| POST | `/runs/list` | `{}` returns run summaries with a `model` identifier per row. An optional `state` string filters them |
| GET | `/runs/{run_id}` | Inspect the live or terminal manifest and stored file references |
| GET | `/runs/{run_id}/monitor` | Read state, latest progress and the last warning when available |
| GET | `/runs/{run_id}/events` | Follow progress as server-sent events until a terminal state |
| POST | `/runs/{run_id}/cancel` | Empty body. HTTP 202 acknowledges the request. Inspect the final state |
| POST | `/compare` | Send `left_run_id` and `right_run_id` to quantify differences |
| GET | `/runs/{run_id}/fields/{sha256}` | Retrieve one verified binary chunk by its manifest digest |
| POST | `/campaigns` | Send an [inline campaign bundle](campaign.md#inline-bundle). HTTP 202 returns `campaign_id` |
| GET | `/campaigns/{campaign_id}` | Read the [campaign report](campaign.md#report) using the ID in the path. Send an empty body |

A hydraulic study configures worker count and wall-clock allowance in
`numerics`. Read [diagnostics](diagnostics.md) from the inspection
manifest and check [evidence scope](../guides/cli.md#discover-available-models)
before interpreting a result. Comparisons require matching models.

For JSON requests use `Content-Type: application/json`. Request bodies
are limited to 2 MiB. Duplicate keys, positional arguments and fractional
tokens for integer fields (including `42.0`) are invalid. Omitting `state`
is distinct from `null`, which is invalid, and from a known value such as
`"completed"`. Input errors return HTTP 400. A missing run or unknown
chunk returns 404. Conflicting state and failed archive verification
return 409. Correct the request before retrying.

For campaigns, an unknown ID returns 404. An active campaign coordinator in
the same root, or a coordinator that stopped before saving a terminal
report, returns 409 on the corresponding launch or result operation.

## Events and binary results

An SSE subscription starts at the beginning of the log. Each `progress`
or `warning` event carries a JSON object with `step`, `total_steps` and
`elapsed_s`. A warning also has `warning` text. A `state` event carries
the terminal `state`. A read failure after headers produces an `error`
event with a `message`. Close a browser EventSource on termination to
prevent automatic replay.

Use the `sha256` of a field **chunk** from the manifest. The body is the
stored gzip member with media type `application/octet-stream`. Its ETag
is the quoted digest of those exact bytes. Metadata and arbitrary paths
are outside this route. The [archive contract](run-directory.md) defines
the sample layout. JSON results contain references and summaries only.

## Index and verification

The server reconciles a local redb index (`.index.redb`) with run directories
on startup and before listing. This includes runs started from the CLI.
Only run directories are authoritative. With the server stopped, moving
the index aside and restarting rebuilds the list. The D0 implementation
verifies the inventory during reconciliation, so listing cost grows with
archive size. Revisit this before large production runs.

The [operation registry](../../crates/hydroflow-app/src/operations.rs)
describes the paths, methods, typed arguments and responses. The generator
keeps input and output definitions separate. After changing a contract run
`cargo run --frozen --profile ci -p hydroflow-server --example openapi`.
The [HTTP tests](../../crates/hydroflow-server/tests/http.rs) require loopback
and the sibling worker. They cover index reconstruction, invalid requests,
stream closure, cancellation and binary integrity.

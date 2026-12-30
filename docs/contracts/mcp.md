# Local MCP tools

Use the [hydraulic example](../../crates/hydroflow-model/examples/hydraulic.json)
for research through a Model Context Protocol (MCP) client. The
[dummy study](../../crates/hydroflow-model/examples/dummy.json) only
tests the software. Check the `model` on each list entry before interpreting it.

Build from the checkout with `cargo build --locked --profile ci --workspace --bins`.
Run the host and its companion `hydroflow-runner` from the same directory.
Use one of these transports.

| Transport | Configuration |
|---|---|
| Standard input and output | Configure the client to launch `target/ci/hydroflow-mcp` with arguments `--root` and an absolute path to the local run directory |
| Streamable HTTP | Start the [HTTP server](http.md) and append `/mcp` to its printed loopback address |

Use a trusted root that the local operator selects. Both transports use
rmcp 3.17.1 and support negotiation of 2026-07-28 and earlier revisions
supported by that SDK. The HTTP transport is stateless. Keep each client
connected while following a run. Reconnect with the same root to inspect
the records. Standard input accepts newline-delimited JSON-RPC messages.
Standard output carries protocol messages only.

## Workflow

Use `tools/list` to discover the current input and output schemas. Each
name comes from the same [registry](../../crates/hydroflow-app/src/operations.rs)
as the [HTTP API](http.md). Arguments are JSON objects. Pass the fields of
a study directly, with no path or wrapper. Duplicate keys, floating-point
tokens for integer fields and a null `state` are invalid.

| Tool | Arguments | Result |
|---|---|---|
| `models` | `{}` | Available model identifiers, labels and document names |
| `document` | `{"document":"sheet"}` or use `limits`, `matrix` or `report` | Exact [embedded document](../guides/cli.md#discover-available-models), source and media type |
| `upload_terrain_chunk` | `input_sha256`, `size_bytes`, `offset_bytes`, `data_base64` | Cumulative bytes received for this [terrain upload](terrain.md) |
| `import_terrain` | `input_sha256`, `options` | Terrain quality report and local artefact reference |
| `resume` | `run_id` | New run ID and resolved hash for an interrupted hydraulic study with a valid checkpoint |
| `validate` | The study | Resolved study SHA-256 |
| `launch` | The study | Run ID and study hash without waiting for completion |
| `monitor` | `run_id` | State, most recent step and warning when available |
| `inspect` | `run_id` | Manifest with relative artefact references and hashes |
| `compare` | `left_run_id` and `right_run_id` | Aggregated differences on matching quantities |
| `list` | `{}` or one `state` | Run summaries, optionally filtered |
| `cancel` | `run_id` | Acknowledgement of a stop request. Check the final state with `monitor` |
| `campaign_launch` | `campaign` and `studies` in an [inline bundle](campaign.md#inline-bundle) | `campaign_id` after validation and snapshot publication |
| `campaign_result` | `campaign_id` | [Campaign report](campaign.md#report) with ordered run summaries and archive references |

For `swe_2d` choose `numerics.threads` and an optional
`numerics.max_runtime_ms`. Read the [diagnostics](diagnostics.md) in
the terminal manifest. A [continuation](resume.md) keeps these settings.

For the same resolved study and build revision, `launch` reuses a queued,
running or completed record within this root. Failed or stopped attempts
can be retried. Changing a parameter creates a different study hash.
The CLI and HTTP run endpoint support independent fresh executions.
Each entry in `campaign_launch` also receives a fresh run ID. Poll
`campaign_result` while a row is queued or running. A new launch returns
a tool error while another hosted campaign holds the slot in this root.

Tools return structured JSON and a text representation. A tool error
sets `isError`. Clients receive no field arrays. Use the separate
[HTTP field route](http.md#events-and-binary-results) for binary chunks.
No MCP tool takes an executable or arbitrary filesystem path.

See the [official client replay](../../validation/reports/gates/d0/mcp/README.md)
and [recorded sessions](../../validation/reports/gates/d0/mcp/trace.json).

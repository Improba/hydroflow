# Campaign v1

A campaign runs independent [studies](README.md) using the local
`hydroflow-runner`. For the CLI, put the campaign JSON and its study files in one
directory tree. The API and MCP accept an inline bundle with the same documents.
Each variant is a complete study.

```json
{
  "schema_version": 1,
  "max_parallel": 1,
  "runs": [
    {"id": "base", "study": "studies/base.json"},
    {"id": "rougher", "study": "studies/rougher.json"}
  ]
}
```

Run it with `hydroflow --root PATH campaign run FILE`. Follow the
[campaign schema](campaign.schema.json) and these checks.

- The campaign and studies are UTF-8 JSON. Unknown fields, duplicate object
  keys, unsupported versions and noninteger number tokens in integer fields
  fail validation. `max_parallel` is a positive integer up to 4,294,967,295.
  It caps simulations in flight for this campaign. Each study sets its own
  threads and runtime limit.
- `runs` must contain at least one entry. Entry IDs are unique, 1 to 64
  characters, and use lowercase ASCII letters and digits, with single
  hyphens between groups. Reserved device names are invalid.
- Study paths are relative to the campaign file's directory. Use portable
  forward-slash-separated paths like `studies/base.json`. Absolute paths,
  dot segments, symbolic links within the bundle and nonregular inputs are
  rejected. Two entries may reference one study file and receive independent
  run IDs.
- The whole bundle is validated before dispatch. Each study is decoded from
  its original bytes using the regular study validator. Version 1 study data
  is embedded in the study.

## Inline bundle

Send a JSON object with two properties to the
[HTTP launch route](http.md) or the [MCP launch tool](mcp.md).
`campaign` is a string containing the campaign JSON text.
`studies` is an object containing exactly one property for each distinct
study path referenced by the campaign. Its keys are the relative paths and
its values are strings containing the corresponding study JSON text. The
launcher preserves the UTF-8 bytes of each decoded string, including
whitespace. It validates every document before publishing the snapshot.
Study paths identify entries of the submitted bundle.

The API and MCP accept up to 2 MiB of JSON launch arguments, 32 entries
per campaign and `max_parallel` up to 4. HTTP also limits the whole request
body to 2 MiB, including the protocol envelope for MCP over HTTP.
At most one API or MCP campaign coordinator can hold the launch slot for
a given run root. A second hosted launch receives a conflict while the
slot is held. CLI campaigns and individual runs have their own launch
rules. Each study keeps its validated thread count and optional runtime
limit.

Launch returns `campaign_id` after the snapshot is published. Poll the
result with that ID while any row is `queued` or `running`. A terminal
report remains available after restart. SIGINT or SIGTERM on the host,
or closing the input of the stdio host, requests campaign interruption
and lets worker supervision finish before the host exits. If the
coordinator disappears before saving a terminal report, polling returns
a conflict and the published run archives remain available for inspection.

## Snapshot and execution

Before starting workers, the launcher publishes
`PATH/.campaigns/<campaign_id>/` with these files.

| File | Contents |
|---|---|
| `campaign.json` | Exact campaign file bytes |
| `studies/<id>/source.json` | Exact source study bytes |
| `studies/<id>/study.resolved.json` | Resolved study bytes in the [run directory format](run-directory.md) |
| `inputs.json` | Version 1 input inventory with the campaign SHA-256 and ordered entries listing the ID, original study path, source SHA-256 and resolved study SHA-256 |
| `result.json` | Version 1 campaign report, atomically updated during execution |

The coordinator holds a local lease while updating the report.

The launcher dispatches entries in list order up to the cap and releases
a slot after the worker has been reaped. Each dispatch uses a fresh run ID.
A worker failure is recorded for its entry and the campaign continues.
SIGINT or SIGTERM requests interruption of dispatched runs and marks
undispatched entries interrupted. A successful worker publishes a
[run archive](run-directory.md) in the root. The same run lifecycle can
publish terminal archives for failed, cancelled or interrupted workers.

## Report

The completed CLI command writes the same report as the HTTP and MCP result
operations, as a single JSON object with
`schema_version`, `campaign_id`, `max_parallel` and an ordered `runs` array.
The report has one row per entry. A row contains the following fields.

| Field | Meaning |
|---|---|
| `id`, `study` | Campaign entry ID and original relative study path |
| `state` | `completed`, `failed`, `cancelled` or `interrupted`. During execution the on-disk report can also show `queued` or `running`. |
| `run_id` | Assigned run ID, or `null` if unavailable |
| `archive` | Verified archive directory relative to the root, or `null` if unavailable |
| `wall_time_s` | Manifest finish time minus start time in seconds, or `null` if unavailable. The manifest has millisecond resolution. |
| `compute_cost_thread_s` | Wall time multiplied by the manifest's allocated CPU threads, or `null` if unavailable |
| `error` | Failure or interruption diagnostic when available, otherwise `null` |

Wall time excludes the queue, and thread-seconds measure logical allocation.
Both measurements can be zero when the timestamps coincide. The CLI
returns 0 if all entries complete, 1 for an unsuccessful campaign, 3 for
invalid inputs and 130 if SIGINT or SIGTERM interrupts the campaign.
Invalid inputs produce a diagnostic before any dispatch. A campaign that
reaches a terminal report returns it even when an entry fails.

## Verify, compare and replay

Use `hydroflow --root PATH inspect ID` to verify and inspect an archive
by run ID. Use `hydroflow --root PATH compare LEFT_ID RIGHT_ID` for two
completed archives with compatible coordinates, output times and variables.
The existing comparison checks use each archive's verified field inventory.

To replay, copy a run directory and verify it with `RunArchive::open`, or
keep its run ID as the directory name and use `inspect` with the copy's
parent directory as the root. Then run
`hydroflow --root NEW_ROOT run COPY/study.resolved.json` with the same build.
Compare the resolved study digest and the field inventory paths, sizes
and SHA-256 values in both manifests. The copied archive supplies the
study independently of the campaign bundle.

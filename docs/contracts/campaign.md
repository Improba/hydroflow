# Campaign v1

A campaign runs independent [studies](README.md) using the local
`hydroflow-runner`. Put the campaign JSON and its study files in one directory
tree. Each variant is a complete study.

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

The launcher dispatches entries in list order up to the cap and releases
a slot after the worker has been reaped. Each dispatch uses a fresh run ID.
A worker failure is recorded for its entry and the campaign continues.
SIGINT or SIGTERM requests interruption of dispatched runs and marks
undispatched entries interrupted. A successful worker publishes a
[run archive](run-directory.md) in the root. The same run lifecycle can
publish terminal archives for failed, cancelled or interrupted workers.

## Report

The completed command writes the report as a single JSON object with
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

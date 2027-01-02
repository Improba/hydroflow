# Study activity v1

Use `study_activity` to review local MCP actions on a resolved study. The
same tool runs over [stdio and loopback HTTP](mcp.md). It requires a trusted
local run root and uses the same access boundary as the other tools. A client
that can call the local host may read the activity for a digest in that root.
The digest identifies a study and grants no additional permissions.

## Study identity and scope

A successful summary reuses the verified resolved study digests.
An invalid selection has no study attribution. If verification fails
after selection, divide the 16 MiB manifest and study file limits equally
among the selected runs for fallback identification. Oversized records
can remain unattributed in this case.


The key is `study_sha256`, the lowercase 64-digit SHA-256 of the resolved
study bytes from the [run directory contract](run-directory.md#verification).
Get it from `validate`, `estimate`, `launch`, `resume`, `inspect`, `list`, or
the `variant` receipt. Two documents that resolve to identical bytes share a
log within a root. An edit that changes the resolved bytes has its own log.
Each root holds its own activity, even for an identical study.

The MCP host records a call once for each distinct study it can identify:

| Call | Study attribution |
|---|---|
| `validate`, `estimate`, `launch` | The resolved submitted study if valid |
| `variant` | The valid source study and, on success, the named copy |
| `monitor`, `inspect`, `read_place`, `resume`, `export_series`, `cancel` | The local run's study |
| `study_summary` | One entry per distinct study from verified sources. Reject invalid selections before attribution |
| `compare` | Each identifiable local run's study |
| `campaign_launch` | Distinct studies in the validated inline bundle |
| `campaign_result` | Distinct studies in the saved campaign input inventory |
| `plan` | The planned operation's associated studies, using only the submitted target for `launch` |

Failed calls are recorded when the same rules establish a study. Examples
include an expired approval for a valid study and a rejected cancellation for
an existing run. An invalid study, an unknown run or campaign, or a call
rejected before dispatch may offer no usable identity. Attribution reads only
local regular records. Run attribution checks the manifest and the resolved
study digest. Campaign attribution checks the saved input inventory against
its campaign document and uses the digests established during preparation.
The host skips missing, malformed, or oversized records. The limits are
16 MiB per run manifest or study file, 2 MiB per campaign document, and
32 KiB per campaign inventory. Global listing, discovery, terrain transfer
and import, and activity readback have no study attribution. Actions outside
MCP, including native HTTP API requests, do not enter this log.

## Read a page

Send `{"study_sha256":"DIGEST"}` to the `study_activity` tool. Replace
`DIGEST` with the resolved study digest. A successful response contains
`study_sha256`, `entries`, and, when more records are present, `next_cursor`.
Pass that cursor as `cursor` with the same digest for the next page. A cursor
is an integer byte offset at a record boundary, at most 2^53 - 1. Omission
starts at the beginning. Explicit `null` and invalid offsets are rejected.
Every page contains at most 64 entries. An unknown valid digest yields an
empty first page. Continue from the beginning to include records that arrive
after the final page or to restart after a cursor error.

```json
{
  "schema_version": 1,
  "study_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "recorded_at": "2026-01-01T00:00:00.000Z",
  "tool": "plan",
  "planned_tool": "launch",
  "outcome": "ok"
}
```

Each entry contains the version, study digest, UTC recording time, registered
MCP tool and an `ok` or `error` outcome. Only a `plan` entry includes
`planned_tool`. The outcome describes the tool call. Use the run or campaign
record to establish the eventual execution result. The host writes only
these fields. Arguments, responses, approvals, credentials, request IDs,
paths, labels, diagnostics and conversation content are excluded.

## Local storage and checks

The root stores one UTF-8 JSON Lines file per digest at
`.study-activity/<study_sha256>.jsonl`, beside the immutable run inventories.
Copy the activity directory separately when moving a root. The host opens
storage relative to its selected root without following links and uses a file
lock to serialize concurrent appends and reads. File order is recording order
for that study. Use the same root after restart. Each page is read under a
shared lock, and successive pages can include concurrent appends.

A malformed record, cross-study record, or incomplete final line produces a
read error. An incomplete final line also blocks appends until the local
operator inspects and repairs or restores the file. If an unexpected storage error prevents attribution or an append after
a tool call, the MCP error asks the caller to check the operation state before
retrying because the operation may have taken effect. A multi-study call
writes each study log independently. This local file is mutable. To verify
completeness, compare with a separately retained call sequence, as in the
[restart and deletion replay](../../validation/reports/gates/d6/activity.md).

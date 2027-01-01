# Study summary, version 1

Generate a reproducible summary for a selection of published [run archives](run-directory.md).
The request is an object with `run_ids`, containing 1 to 100 distinct run IDs.
Choose IDs from the local run list or a [campaign report](campaign.md#report).
The application verifies the complete inventory of every selected run before returning
the summary. A missing, active or invalid archive fails the request. Terminal failed,
interrupted and cancelled runs can contribute whatever verified observations they contain.

## Representation

The JSON has `schema_version` set to `1` and a `runs` array in ascending lexical order
of run ID. The canonical bytes are pretty UTF-8 JSON with a final line feed. Reordering
the selection or copying the complete archives to another root preserves those bytes.
A new execution has its own manifest and run ID. The output contains no paths to the
local run root or generation timestamp.

| Member of a run entry | Meaning |
|---|---|
| `run_id`, `study_name`, `model`, `model_label` | Run identity, study name and model interpretation |
| `state`, `quality` | Manifest state and the [shared result quality](http.md#events-and-binary-results) |
| `warnings`, `omitted_warning_count` | Last 16 warnings in order and the number of earlier warnings |
| `provenance` | Archive references and digests, recorded engine, optional parent run and input counts |
| `assumptions` | Recorded domain, conditions, numerics and output selection |
| `fields` | Saved frame count, last saved time and its field ranges, and unrequested quantities |
| `diagnostics` | Sourced [hydraulic diagnostics](diagnostics.md) at the last observation, or `null` |
| `unknowns`, `limitations` | Run-specific missing or undefined information and interpretation limits |

## Checking figures

A source contains `run_id`, an archive-relative `path`, and the SHA-256 of the file's
exact bytes. A `json_pointer` selects an object within a JSON source. A `null` pointer
selects the whole file. Locate the file under the corresponding run directory and verify
the SHA-256 before using it. Each diagnostic value uses the same member name under its
source pointer `/diagnostics` in `manifest.json`.

`fields.source` selects `/attributes/time` in `fields/zarr.json`. `frame_count` is the
observed count. For a count greater than zero, multiply `frame_count - 1` by the recorded
`period_s` to verify `last_elapsed_s`. Each item of `last_frame_ranges` refers to its exact
compressed chunk. Verify it and decode it following the [run directory contract](run-directory.md).
Take the minimum and maximum across its samples. A scalar has one sample, so its two
extrema coincide. Ranges refer to a single saved instant. Transient peaks between outputs
and solver diagnostics at later instants can differ. If the run contains no field group,
the manifest inventory is the source of the zero count. Without saved frames,
`last_elapsed_s` is `null` and the range list is empty.

In `provenance`, the manifest is the source of `engine`, `resumed_from` and the archived
input count, which is the length of `/inputs`. For terrain, compare the input digests at
`/domain/terrain_metadata/provenance` in the resolved study to the archive's input inventory.
The listed count is the number of provenance entries. The unarchived count is the number
of entries whose `input_sha256` has no matching archived copy. Both terrain counts are `null`
when the resolved study specifies no original terrain input digests. The inline resolved
elevations remain available independently of those copies.

All assumption values and the study name come from `provenance.resolved_study`.
The full grid, time window, initial arrays, boundary conditions and output definitions are
under `/domain`, `/conditions` and `/outputs`. The boundary count and distinct kinds describe
`/conditions/boundaries`. Inspect that array for edges, segments and forcing values. `structure_count`
counts the entries of `/domain/structures` and is omitted without any. The
summary reports the default Manning coefficient and the count of zone overrides when used.
See `/numerics/manning` for zone assignments and the original source declarations.
The complete study retains arrays and other detailed inputs for replay.

## Limits

Verification uses a trusted local root and the archive's unsigned manifest. An expected
summary digest pins the summary bytes, including the referenced manifest digests. Preserve
those expected digests independently when accepting an archive from another operator.
The summary reads every selected archive inventory and rechecks the field chunks it uses.
Read time depends on the total archived bytes even though only the last saved frame is
decoded. The manifest is limited to 128 MiB, the resolved study to 774 MB, the event and
series files to 256 MiB each, Zarr metadata files to 64 KiB each, and encoded field chunks to
36 MB each. The study and chunk limits hold the [largest grid](resume.md#size-limits). These allocation limits apply to the inventory read from the exact manifest bytes
identified in the summary. Encoded summaries are limited to 8 MiB. Select smaller groups
of runs to reduce response size and read time.

Synthetic runs have no hydraulic interpretation. Hydraulic model assumptions, validation
scope and open questions are in the [known limitations](../science/limits.md). For each
run, use the quality label and warnings together with the recorded values. Assess grid,
reference systems, units and times before comparing ranges from different runs.

## Local retrieval

Use `hydroflow --root PATH study-summary RUN_ID [RUN_ID ...]` to read the canonical bytes.
The local MCP tool `study_summary` accepts the same run IDs and returns their ordered list,
the media type, the byte count and the SHA-256 of those bytes. It returns exact UTF-8
`content` for small responses or a `retrieve` instruction for regenerating the bytes with
the CLI against the same archive selection. Compare the regenerated SHA-256 with the
reference to confirm that it describes the same inputs and output format.

## Verification

The [release-profile replay](../../validation/reports/gates/d6/summary.md)
at `6de12a1` compares the fictional valley fields with independent gzip
decoding, then checks byte identity, two alterations and restoration.
The digest applies to this run. Re-executing the study creates a new run
ID and may also change the engine revision recorded in the summary.

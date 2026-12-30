# Study and run contracts

A study describes what to run. A manifest records what happened. Both files
are UTF-8 JSON. D0 uses a deterministic dummy model throughout. Its numbers
have no hydraulic interpretation. D1 adds [hydraulic execution and restart](resume.md),
[diagnostics](diagnostics.md) and a separate [hydraulic verification input](hydraulic-study.md).

| Contract | Example | Generated schema |
|---|---|---|
| Study v1 | [Lake at rest](../../crates/hydroflow-model/examples/hydraulic.json) | [Study](study.schema.json) |
| Study v1 | [Small synthetic grid](../../crates/hydroflow-model/examples/dummy.json) | [Study](study.schema.json) |
| Run v1 | [Format fixture with illustrative digests](../../crates/hydroflow-model/examples/manifest.json) | [Manifest](manifest.schema.json) |
| [Campaign v1](campaign.md) | [Two-study campaign](campaign.md) | [Campaign](campaign.schema.json) |
| [Slurm batch v1](slurm-batch.md) | [Batch preparation](slurm-batch.md) | |

## Synthetic study

The example has four columns and three rows. Four one-second updates
produce output at 0, 2 and 4 seconds. The artificial warning at step two
exercises reporting. The study has no display mode. Choosing a map view
cannot change the study hash.

- `domain` gives a projected reference system, vertical datum, grid and
  flat synthetic terrain. In the example the horizontal CRS is Lambert-93
  and the elevation reference is [NGF-IGN69](https://epsg.io/5720).
  Verify CRS metadata before assigning EPSG codes. A positive code by
  itself cannot establish that the source uses metric projected coordinates.
- Column indices increase eastward. The first row starts in the north or
  south according to `row_order`. The origin refers to the first cell's
  outer corner or centre according to `pixel_registration`. Missing data
  must be rejected.
- `conditions` gives the start time, duration and a complete partition of
  each edge. Segments use zero-based, end-exclusive indices in storage
  order. North and south use columns. East and west use rows.
- `numerics` sets the dummy time step in whole seconds and a warning policy.
  The step must divide the duration. A selected warning step is one-based.
- `outputs` sets the interval in steps and the quantities to save, each with
  a distinct name, unit and dimensions. Each interval must divide the step
  count. A scalar has one value per output time. A grid uses time, row,
  column and distinguishes surface, depth average and specified elevation.
  Sampling at an elevation requires a known vertical datum.

The dummy limits of 240,000 cells, 100,000 steps and 24 million cell updates
bound work during D0. They are implementation limits for a test workload.
Field values belong in the binary archive.

## Run

Each manifest identifies the run, resolved study and inputs, engine build,
machine, toolchain, numerical precision, thread count, resources, warnings
and artefacts. Paths are relative to the run directory. Each inventory
rejects ambiguous names. A SHA-256 digest describes exact file bytes.
D0-4 defines the directory and verifies those bytes.

A queued run can start, fail to launch or be cancelled. A running process
can complete, fail, be cancelled or be interrupted. Terminal states have
a finish time and cannot transition again. A successful process has exit
code zero. Omit timestamps and exit codes that do not yet apply. Explicit
`null` is rejected. Times use UTC with `Z`. Whole seconds normalize to three
fractional digits, which also makes lexical ordering chronological.

The logical resource record counts allocated CPU threads and bytes of field
artefacts. Elapsed time follows from timestamps. When checking identical
executions on the same system, `matches_replay` permits differences only in
run ID and timestamps. Validate both records before comparison.

## Reading, changing and checking contracts

Deserialize directly from JSON bytes with the Rust type and call its
`validate` method before execution. Reject duplicate keys before conversion
to untyped objects. In addition to structural schema checks, the reader
requires integer **tokens** in integer fields. For example, `42.0` fails
even though a JSON Schema validator may consider it integral. All integer
bounds fit within the exact range of a JavaScript number. Floating-point
values must be finite and use round-trip parsing. Validation also checks
calendar dates, boundary coverage, schedule consistency and run states.

Version 1 is the only supported `schema_version`. Unknown fields or versions
fail. Compatible additions must preserve the interpretation of existing
documents and supply explicit defaults on resolution. For breaking changes,
increment the version, keep the previous study decoder and add a tested
migration function for that version. Preserve the original study. Never
migrate or rewrite an existing run. Future readers must dispatch on version
before applying the corresponding schema and cross-field checks.

Both schemas derive from [the Rust model](../../crates/hydroflow-model/src/lib.rs).
Run these from the repository root after changing types.

```sh
cargo run --frozen -p hydroflow-model --example schemas
cargo test --frozen -p hydroflow-model
```

The tests compare generated bytes to both tracked schemas. A stale file
fails even when the example can still be decoded. Keep the tests for
rejected values alongside valid examples whenever a constraint changes.

See the [run directory layout](run-directory.md) for storage, checks and replay.

The [local API](http.md) exposes the shared operations over HTTP.

The [MCP tools](mcp.md) reuse these operations through two local transports.

Both interfaces launch campaigns from the same
[inline bundle](campaign.md#inline-bundle) and return the shared campaign report.

See [terrain import](terrain.md) to decode a local elevation file and inspect
its provenance, coordinate system and missing cells through any of the three surfaces.

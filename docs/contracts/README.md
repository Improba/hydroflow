# Study and run contracts

A study describes what to run. A manifest records what happened. Both files
are UTF-8 JSON. D0 uses a deterministic dummy model throughout. Its numbers
have no hydraulic interpretation. D1 adds [hydraulic execution and restart](resume.md),
[diagnostics](diagnostics.md), optional [hazard maps](hazard.md), optional [fine zones](fine-zones.md) and a separate [hydraulic verification input](hydraulic-study.md).

| Contract | Example | Generated schema |
|---|---|---|
| Study v1, to start a new study | [Fictional channel](../../crates/hydroflow-model/examples/channel.json) | [Study](study.schema.json) |
| Study v1, first-order scheme | [Lake at rest](../../crates/hydroflow-model/examples/hydraulic.json) | [Study](study.schema.json) |
| Study v1 | [Small synthetic grid](../../crates/hydroflow-model/examples/dummy.json) | [Study](study.schema.json) |
| Run v1 | [Format fixture with illustrative digests](../../crates/hydroflow-model/examples/manifest.json) | [Manifest](manifest.schema.json) |
| [Campaign v1](campaign.md) | [Two-study campaign](campaign.md) | [Campaign](campaign.schema.json) |
| [Slurm batch v1](slurm-batch.md) | [Batch preparation](slurm-batch.md) | |
| [Study activity v1](study-activity.md) | [MCP activity page](study-activity.md#read-a-page) | |

## Synthetic study

See [study geometry](study-geometry.md) for grid registration and optional named
probes and sections. A [registered exclusion mask](exclusion-mask.md) records where
point readings must be excluded from a comparison. See [estimating and duplicating a study](study-estimate.md)
for workload scenarios and how to compare them with measurements.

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

### Bed declaration and terrain provenance

Set `domain.terrain_metadata.bed` to describe the elevations supplied in
the study. These are the two supported declarations.

```json
{"kind": "bathymetry", "source": "Riverbed survey included in the elevation grid"}
```

```json
{"kind": "assumption", "description": "Use the supplied terrain as the bed without a riverbed survey"}
```

`bathymetry` requires `domain.terrain.kind` to be `grid`. Put the surveyed
riverbed elevations directly in `domain.terrain.elevation_m` in the study's
grid and vertical datum. With `assumption`, describe how the supplied
elevations represent the bed, including any manual corrections. The
declaration records the user's choice. The solver uses the study's specified
elevations for either declaration. Both text fields require a nonblank label
of at most 160 characters.

When using imported raster terrain, include each source's
[`provenance` record](terrain.md#output-and-storage) in the optional
`domain.terrain_metadata.provenance` array. The study retains the supplied
order. Each record includes source, edition date, licence, exact source and
raster SHA-256 digests, the reference evidence and transformations. Source
URL, licence URL and attribution can be carried when present. The optional
`artefact_sha256` records the digest of the import artefact and requires at
least one raster provenance record. These digests document the source bytes.
The [resolved study digest](run-directory.md#verification) covers the actual
elevations used for the run, including any manual edits. The study and replay
use their inline elevations and require no access to the original files or URLs.

Omit `terrain_metadata` when no bed declaration is available, as in older
v1 studies. The resolved study and manifest omit it in that case, preserving
the original serialized study digest. Explicit `null` is invalid.

## Run

Each manifest identifies the run, resolved study and inputs, engine build,
machine, toolchain, numerical precision, thread count, resources, warnings
and artefacts. Paths are relative to the run directory. Each inventory
rejects ambiguous names. A SHA-256 digest describes exact file bytes.
D0-4 defines the directory and verifies those bytes.

An omitted `engine.execution` denotes CPU execution. The reader also accepts
`{"target":"cpu"}` and the writer omits this value to preserve the original
CPU manifest encoding. A CUDA run records the selected device name, for
example `"execution":{"target":"cuda","device":"NVIDIA GeForce RTX 4070 Laptop GPU"}`.
The device name must be a nonblank label of at most 160 characters without
control codes. Only `swe_2d` runs with `engine.precision` set to `"f64"` can
record CUDA execution. Explicit `null` is invalid. The target and device
are part of replay and checkpoint identity.

When a study has `domain.terrain_metadata`, the run manifest repeats it as
top-level `terrain_metadata`. Inspect the manifest to see the bed declaration
and provenance after execution. Opening an archive checks these fields agree
with its resolved study.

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
Use [verified exports](exports.md) to carry these results to other tools or machines.

The [local API](http.md) exposes the shared operations over HTTP.

The [MCP tools](mcp.md) reuse these operations through two local transports.

Both interfaces launch campaigns from the same
[inline bundle](campaign.md#inline-bundle) and return the shared campaign report.

See [terrain import](terrain.md) to decode a local elevation file and inspect
its provenance, coordinate system and missing cells through any of the three surfaces.

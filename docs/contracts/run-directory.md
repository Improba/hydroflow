# Run directory, version 1

A published run is a directory that can be copied to another location.
Use `RunArchive::open` on the copy to verify it. Use the
[resolved study](README.md) to start a new run. All D0 fields and samples
are synthetic and have no hydraulic interpretation.

| Path | Meaning |
|---|---|
| `manifest.json` | Terminal run, provenance and ordered file inventory |
| `study.resolved.json` | Validated study with explicit settings, pretty UTF-8 JSON with a final LF |
| `inputs/` | Optional input copies, identified by relative paths in both inventories |
| `events.jsonl` | One JSON object per line, in emission order |
| `series.csv` | Header `elapsed_s,name,value` followed by finite samples with lowercase ASCII identifiers |
| `fields/zarr.json` | Group attributes for the projected CRS, vertical datum, grid, UTC start, period in seconds and stored frame count |
| `fields/<variable>/zarr.json` | Array dimensions, units, sampling, shape and codecs |
| `fields/<variable>/c/<time>/0/0` | One compressed horizontal frame for this variable at a zero-based output index |
| `fields/<variable>/c/<time>` | One compressed scalar for a time-only array |

The name `checkpoints/` is reserved. The D0 writer creates no checkpoints
and the reader rejects unexpected top-level entries.

## Verification

The manifest records the byte count and SHA-256 of every file except
itself, ordered by relative path. The resolved study hash covers exactly
the bytes on disk. `resources.field_bytes` includes compressed chunks and
field metadata. The archive checks file types, file presence and the
inventory before exposing results. It rejects symbolic links within the
run. Read operations check the bytes they consume against the verified
inventory. The manifest has no signature. Protect the entire directory
against replacement by an untrusted party.

The Zarr v3 subset uses axes `time,y,x` in study row order or `time` alone.
Each variable has one array of little-endian float64 or float32 values,
gzip level 6 and no sharding. Conversion to float32 must preserve every
value exactly. No valid dummy sample is missing. Although metadata declares
NaN as the fill value, every scheduled chunk must exist. The reader derives
the expected layout from the study and stored time count. See the
[independent exchange test](../../validation/reports/gates/d0/interchange/README.md).

## Publication and interruption

Writers create an exclusive sibling directory named `.hydroflow-staging-*`.
They write and sync the payload, validate metadata and inventory, write the
manifest last and publish by atomic rename without replacement. Existing
destinations are never updated. Dropping the writer abandons the staging
directory. After abrupt termination a staging directory may remain.
Ignore it during discovery. Opening a staging path as a run fails.

A completed run requires every scheduled frame starting at time zero.
For an unsuccessful terminal run, the writer can publish a contiguous
prefix of scheduled frames or omit the field group before the first
frame. Queued and running states are transient and cannot be published.
The execution layer is responsible for handling stop requests.

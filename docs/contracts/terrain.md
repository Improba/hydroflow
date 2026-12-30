# Terrain import and quality report

Import a single-band elevation GeoTIFF with uncompressed, LZW or PackBits
encoding. It can also be the only member of a stored or deflated ZIP.
The source metadata records the origin, licence and source edition date.
Use the source's date in `YYYY-MM-DD` form. An optional `expected_sha256`
verifies the exact source bytes. For a registered input, copy that digest
from the [data manifest](../../data/manifest.toml).

The initial horizontal profile is metric Lambert-93 (EPSG:2154). The
vertical reference is NGF-IGN69 (EPSG:5720) in metres. When the GeoTIFF
does not identify the vertical CRS and units, supply `vertical_reference`
with `epsg` and `evidence` from authoritative source metadata. Conflicting
or unsupported metadata fails. See the [terrain reader decision](../architecture/adr/lecture-rasters.md).

An options file for an IGN LiDAR HD extract can use the following source
edition date and declaration when they apply to the selected tile.

```json
{
  "source": "IGN, MNT LiDAR HD (Géoplateforme, WMS raster)",
  "licence": "Licence Ouverte 2.0",
  "source_date": "2025-03-13",
  "vertical_reference": {
    "epsg": 5720,
    "evidence": "IGN LiDAR HD product metadata, LAMB93 IGN69 elevations in metres"
  }
}
```

## CLI

```sh
hydroflow --root .work/runs import-terrain elevation.tif options.json
```

Both inputs must be regular files. The source and a decompressed ZIP member
are each limited to 64 MiB. The options file is limited to 16 KiB. Raster
decoding supports at most 8,000,000 cells. ZIP members are decoded in memory.

## HTTP and MCP

Use the [local HTTP API](http.md) or either [MCP transport](mcp.md).
The client reads its own file and sends the bytes in order. Calculate
`input_sha256` from the exact complete file before the first request.

1. Send `input_sha256`, `size_bytes` for the whole file, `offset_bytes`
   starting at zero, and `data_base64` with one standard padded base64 chunk.
   Use `POST /api/v1/terrain/upload-chunk` or `upload_terrain_chunk`.
2. Send each subsequent chunk at `received_bytes` from the previous
   acknowledgement. Each chunk may contain at most 512 KiB before encoding.
   An exact retransmission of an accepted chunk returns the current offset.
3. After the whole file arrives, send `input_sha256` and the `options`
   object to `POST /api/v1/terrain/import` or `import_terrain`. If `options`
   also includes `expected_sha256`, both digests must match. The importer
   verifies the completed upload before decoding it.

The running process retains up to four pending uploads with a combined
declared size of 64 MiB. Pending uploads expire after ten idle minutes
and are lost on restart. A complete upload is consumed by the import
attempt. To repeat an import, send the file again. HTTP and MCP arguments
contain bytes and metadata only.

## Output and storage

Each surface returns `report`, `artefact_path` (relative to the operator's
selected root) and `artefact_sha256` (the digest of the bytes stored there).
The report records grid origin, resolution, axes, row order and pixel
registration, horizontal and vertical EPSG codes, source metadata, hashes
of the input and GeoTIFF bytes, and applied transformations. The
quality section gives valid and missing cell counts, the number of rows with
missing cells, their inclusive zero-based bounding rectangle, the source
no-data marker and the range of valid elevations. Bounds and range are
omitted when they do not apply.

The local JSON artefact contains the same `report` together with
`elevations_m` in row-major order. Missing elevations appear as JSON `null`.
Import preserves source coordinates and elevations and performs no gap
filling or reprojection. A study grid requires complete elevations.
Identical source bytes and metadata produce the same artefact digest.

The [software parity check](../../crates/hydroflow-server/tests/parity.py)
uses an offline synthetic fixture. To also verify the registered Reyran
extract, run it with `HYDROFLOW_TERRAIN_CACHE` set to the directory containing
the manifest's `ign/lidar-hd-mnt/` paths. The optional check reads existing
local files and verifies the registered source digest before import.

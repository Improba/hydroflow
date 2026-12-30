# Deterministic terrain imports

The [software profile excerpt](parity.md) preserves the evidence from
`9b08c7f` before later runs replace the current report. The
[driver](../../../../../crates/hydroflow-server/tests/terrain_parity.py)
loads the registered source after checking length and SHA-256, imports it
twice through the CLI and once each over HTTP and MCP, compares every
report field and output digest and rehashes the bytes in the separate
archive roots. The reference is the original registered input. This
checks interpretation and reproducibility. It cannot determine whether
a channel bed was surveyed below the water surface.

To reproduce, populate the local cache with the `reyran-gorge` entries in
the [manifest](../../../../../data/manifest.toml). From the repository root
with the locked dependencies available, run

```sh
export HYDROFLOW_TERRAIN_CACHE="$PWD/data/cache"
export HYDROFLOW_REYRAN_TILE="$HYDROFLOW_TERRAIN_CACHE/ign/lidar-hd-mnt/LHD_FXX_1003_6275_MNT_O_0M50_LAMB93_IGN69.tif"
cargo test --frozen --profile ci -p hydroflow-geo --test import reproduces_registered_reyran_extract -- --ignored
scripts/validate.sh logiciel
```

The [independent extract control](../../../../../crates/hydroflow-geo/tests/import.rs)
ran explicitly on tile 1003-6275 and checked registration and extrema
against the earlier GDAL measurements. Ordinary CI runs the synthetic
tests without the tile cache. The full profile here used 1003-6276.
That tile has no missing cells. The separate synthetic grid contains
three elevations and one missing value in the northeast cell. Its expected
extent, no-data marker, decoded cells and elevation range are fixed in the driver.

The [contract](../../../../../docs/contracts/terrain.md) states the
accepted encodings. An initial configuration enabling TIFF Deflate
introduced a dependency outside the approved graph. The selected profile
keeps the existing storage backend and rejects that TIFF encoding. ZIP
Deflate remains supported. All imports preserve the source registration.
The Studio import workflow and the two final study examples remain to be tested.

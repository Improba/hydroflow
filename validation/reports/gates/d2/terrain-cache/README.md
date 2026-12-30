# Registered IGN terrain cache and replay

On 30 December 2026, an empty cache refused an extent request without network
consent. With consent, the public IGN WMS request filled it with one registered
Reyran tile. The resulting 30 m square used 5 m cells in Lambert-93
(EPSG:2154) and NGF-IGN69 (EPSG:5720), with 36 valid cells and zero missing
cells. The cached GeoTIFF matched the registered 16,000,513 bytes and SHA-256.
Two subsequent requests with an empty `PATH`, one with consent and one without,
both succeeded without `curl` and returned the exact same bytes as the fill.
The [recorded digests and quality summaries](evidence.json) identify the source
and the CLI response.

A separate offline request read two staged tiles across the seam at easting
1003999.75 m. The third 5 m column spans the seam. An independent Pillow TIFF
read grouped the source samples into 36 blocks of 100 pixels each. The means,
computed with `math.fsum(block) / 100`, matched all 36 returned elevations exactly.

A four-second hydraulic run used the single-tile domain as returned, with wall
boundaries, initially zero discharge and an assumed uniform surface elevation
of 136 m. Both the run and its replay from a copy of the archived resolved
study completed. Inspection verified both archives. The run IDs differed.
The resolved study and field inventory digests matched, and rehashing the
inventoried files verified their bytes and sizes. Both manifests kept the
exact bed declaration and the complete raster provenance, including
Licence Ouverte 2.0, the 2025-03-13 edition, the raster SHA-256, and the clip and
block average transformations. Changing the bed declaration in a copy of
the original manifest made inspection reject it.

The preliminary launch with an older runner paired with the current CLI failed
before the worker published results. Building both binaries together resolved
the failure. The completed run verifies capture and replay of the declared bed
choice on one machine. The initial conditions are synthetic, and the IGN terrain
provides no surveyed bathymetry for this exercise. Studio display and
cross-machine replay were outside the exercise.

## Reproduce the retrieval

Run from the repository root with the locked dependencies already available.
For offline reproduction, stage the files from the
[data manifest](../../../../../data/manifest.toml) at their registered paths
under your local cache. The WMS fetch below is an optional live check outside CI.

```sh
set -eu
cargo build --frozen -p hydroflow-cli -p hydroflow-app --bins
mkdir -p .work
proof=$(mktemp -d "$PWD/.work/terrain-cache-proof.XXXXXX")
bin="$PWD/target/debug/hydroflow"
bed='Use present-day LiDAR terrain as the assumed riverbed.'
cache="$proof/cache"

fetch() {
  "$bin" fetch-terrain "$cache" 1003500.25 6274400.25 1003530.25 6274430.25 5 \
    --bed-assumption "$bed" "$@"
}

# For the live check, run this block before staging any files.
if fetch > "$proof/missing.json" 2> "$proof/missing.log"; then exit 1; fi
test ! -e "$cache"
grep 'is absent' "$proof/missing.log"
fetch --allow-network > "$proof/fill.json"

# With a staged cache or after the live fill.
PATH='' fetch > "$proof/fetch.json"
PATH='' fetch --allow-network > "$proof/reuse.json"
cmp "$proof/fetch.json" "$proof/reuse.json"
if test -f "$proof/fill.json"; then cmp "$proof/fetch.json" "$proof/fill.json"; fi
sha256sum "$proof/fetch.json"
# For the cross-tile check, stage both listed tiles under "$cache" first.
PATH='' "$bin" fetch-terrain "$cache" 1003988.75 6274400.25 1004018.75 6274430.25 5 \
  --bed-assumption "$bed" > "$proof/cross-tile.json"
sha256sum "$proof/cross-tile.json"
```

The [catalogue test](../../../../../crates/hydroflow-geo/src/ign/catalogue.rs)
changes the pinned host to `example.org` and checks rejection during catalogue
parsing, before tile access. It also checks a port change and a modified WMS
request. The [CLI tests](../../../../../crates/hydroflow-cli/tests/terrain.rs)
use local fixtures to verify the default miss, redirect rejection, corrupt
or symlinked cache files, and out-of-coverage requests. All passed.

```sh
cargo test --frozen -p hydroflow-geo rejects_unapproved_host_and_request_before_accessing_tile_bytes
cargo test --frozen -p hydroflow-cli --test terrain
```

## Reproduce the hydraulic run

Construct the study from the existing hydraulic example using the retrieved
domain. Run with an empty `PATH` and copy only the resolved study to the fresh
replay directory.

```sh
python3 - "$proof" <<'PY'
import json
import sys
from pathlib import Path

proof = Path(sys.argv[1])
study = json.loads(Path("crates/hydroflow-model/examples/hydraulic.json").read_text())
study["name"] = "Reyran LiDAR cache replay proof"
study["domain"] = json.loads((proof / "fetch.json").read_text())["domain"]
grid = study["domain"]["grid"]
for boundary in study["conditions"]["boundaries"]:
    axis = "columns" if boundary["edge"] in {"north", "south"} else "rows"
    boundary["end_index_exclusive"] = grid[axis]
z = study["domain"]["terrain"]["elevation_m"]
study["conditions"]["initial"] = {
    "depth_m": [136.0 - value for value in z],
    "qx_m2_s": [0.0] * len(z),
    "qy_m2_s": [0.0] * len(z),
}
study["numerics"]["manning"] = {
    "default": {"n": 0.03, "source": "Assumed roughness for this replay proof"},
    "zones": [],
    "zone_ids": [],
}
(proof / "study.json").write_text(json.dumps(study, indent=2) + "\n")
PY

PATH='' "$bin" --root "$proof/original" run "$proof/study.json" > "$proof/run.json"
run_id=$(jq -er '.run_id' "$proof/run.json")
PATH='' "$bin" --root "$proof/original" inspect "$run_id" > "$proof/inspect.json"
mkdir "$proof/replay"
cp "$proof/original/$run_id/study.resolved.json" "$proof/replay/study.json"
(cd "$proof/replay" && PATH='' "$bin" --root runs run study.json > run.json)
replay_id=$(jq -er '.run_id' "$proof/replay/run.json")
PATH='' "$bin" --root "$proof/replay/runs" inspect "$replay_id" > "$proof/replay/inspect.json"

test "$run_id" != "$replay_id"
for report in "$proof/inspect.json" "$proof/replay/inspect.json"; do
  jq -e '.state == "completed" and .inputs == []' "$report" > /dev/null
  jq -Sc '.terrain_metadata, .resolved_study_sha256, [.artefacts[] | select(.kind == "field")]' \
    "$report" > "$report.replay-check"
done
cmp "$proof/inspect.json.replay-check" "$proof/replay/inspect.json.replay-check"
jq -Sc '.domain.terrain_metadata' "$proof/fetch.json" > "$proof/source-metadata.json"
jq -Sc '.terrain_metadata' "$proof/inspect.json" > "$proof/run-metadata.json"
cmp "$proof/source-metadata.json" "$proof/run-metadata.json"
sha256sum "$proof/replay/study.json"
```

The field inventory digest in `evidence.json` hashes the compact JSON array of
field artefacts in manifest order, with object keys sorted and no final newline.

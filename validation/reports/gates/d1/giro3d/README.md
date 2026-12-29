# Giro3D map trial

Open [Plan](plan.png) and [Relief](relief.png) at the same archive time and probe.
The exercise uses [IGN terrain and unvalidated archived fields](../../../../../docs/design/mockups/field/extract/manifest.json).
It tests a display choice for D2. It provides no evidence about the solver.

## What the agents verified

The React and Giro3D prototype reads Lambert-93 rasters from the same origin.
The coordinator replayed it in Chrome with [RTX 4070](report.json) and
[SwiftShader](software/report.json) rendering. Each report identifies the
WebGL device, input manifest and screenshots. The script verified compressed
and uncompressed raster hashes, then independently read the binary32 depths.

In each report, three probes at four instants in both views gave 24 exact
archive readings. CPU intersections recovered all 24 projected probe cells.
The GPU selection control missed all 24 at this zoom. These are repeated
projections of three centres, not 24 independent locations. The rendering GPU
can still draw the map. Read elevations and depths from the archive because
mesh intersections and filtered surface elevations can differ from cell means.

The [additional controls](controls.mjs) ran in a separate default Chrome
session. Four inner corner locations and four exterior points passed.
A pointer click selected Confluence in Plan. The depth persisted in Relief.
A dry cell and an injected NaN produced distinct states. Keyboard panning,
reset, unmount and a block on off-site requests passed. The narrow viewport
check covers horizontal overflow only.

An early preview failed to load gzip files. The trial server now supplies
the original bytes as gzip media and the client decompresses once.
Vite warned about the single large JS chunk. Measure loading, frame times,
memory, dense fields, visibility and picking under zoom before using this
in the Studio. Windows and Tauri remain untested.

## Replay outside CI

Run from the root with Node.js 24 and Google Chrome. Use a fresh temporary
directory as shown so no report is overwritten in Git.

```sh
mkdir -p .work
trial=$(mktemp -d .work/map-XXXXXX)
cp -R validation/reports/gates/d1/giro3d/. "$trial"
cd "$trial"
npm ci --ignore-scripts --no-fund --no-audit
npm run build
node replay.mjs
```

For the NVIDIA check on this Linux workstation, replace the last line with

```sh
env HYDROFLOW_NVIDIA=1 __NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia \
  __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/10_nvidia.json node replay.mjs
```

Use `npm run preview` to explore the local build on port 4178. See the
[Giro3D guide](https://giro3d.org/tutorials/getting-started.html) for the map API.

## Dependency scope

The [lock](package-lock.json) belongs only to this private experiment.
CI checks its complete SHA-256, registry and package integrity metadata.
Three declarations require explicit handling at this exact path and digest.

| Package | Locked declaration |
|---|---|
| pako 2.2.0 | MIT and [Zlib](https://spdx.org/licenses/Zlib.html) |
| xml-utils 1.10.2 | [CC0-1.0](https://spdx.org/licenses/CC0-1.0.html) |
| zstddec 0.2.0 | MIT and [BSD-3-Clause](https://spdx.org/licenses/BSD-3-Clause.html) |

No production lock or product licence changes. Check notices for bundled
components and review the production lock separately before Studio integration.

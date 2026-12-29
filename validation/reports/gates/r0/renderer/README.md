# Reyran renderer bench

R0 E1 uses the current Reyran terrain, with a fictitious reservoir and an unvalidated 2D
calculation. This is a renderer study. The input archive is the vertical slice's public-data
fixture. The terrain is IGN LiDAR HD from June 2022 under the Open Licence 2.0. The archive
uses 400 × 600 cells on a 5 m grid, with cell centres indexed from the southwest. The
raw report records fixture and script hashes.

## Evidence

- [Chrome hardware runs](renderer-hardware.json) contains the three rotated orders, the
  timing samples and summaries, the power state, the actual WebGL contexts, and the
  functional checks. All nine passes identified the NVIDIA RTX 4070 Laptop GPU on mains
  power. The [generated summary](summary.json) aggregates eligible per-pass statistics.
- The Chrome plan views show the selected cell series and the transect profile for
  [three.js](hardware-three.png), [MapLibre GL JS + deck.gl](hardware-deck.png) and
  [CesiumJS](hardware-cesium.png). For each engine, the script verified the cell index
  and depth series against the archive, the transect endpoint indexes and terrain
  samples against the same grid, and the colours at adjacent cells on either side
  of the 0.01 m display threshold. Both sampled cells have positive archived depth.
  The witness checks the displayed wet and dry-or-shallow classes.
- [three.js](hardware-three-local.png) and [CesiumJS](hardware-cesium-local.png) also
  passed the rendered checks without a CRS. The MapLibre adapter explicitly refused
  local coordinates. Standalone deck.gl orthographic rendering was outside the trial.
  The [three.js relief witness](hardware-three-relief.png) drapes the 2D depth raster over
  the terrain elevations. It has no separate timing or interaction qualification.
- The [Linux desktop-engine runs](renderer-desktop.json) use a disposable GTK window
  with WebKitGTK, the web engine used by Tauri on Linux. Both finalists produced an
  image and ran the camera and animation in three alternated rounds.
  [MapLibre and deck.gl](desktop-deck-round-1.png) and [three.js](desktop-three-round-1.png)
  show the first-round image after animation reset. WebKitGTK reported a generic
  Apple GPU string on the Linux workstation, so those timings have no verified GPU
  identity and are excluded from the renderer comparison. The complete Tauri shell,
  installers, Windows rendering and Windows performance remain to be verified.
- [Preflight diagnostics](preflight.json) preserve the earlier rejected coordinate
  witnesses and the Cesium script-load failure. Cesium's bundle needed `unsafe-eval`
  in this disposable local page. Review its production loading strategy and CSP if
  the Cesium option is reopened. The successful rounds used the corrected coordinate
  conversion and sample positions.
- [Software control](renderer-software.json) deliberately selected SwiftShader to
  verify the timing exclusion. The functional checks remain visible in that raw report.

## Protocol

Chrome started a fresh browser for each pass. The page served local dependencies and
archive files from a loopback HTTP server. The page used a restrictive CSP, and
Playwright intercepted requests from the page to other origins. The Linux native
witness used the same local server and page policy. There were no basemap tiles or
remote services in the test. The browser viewport was 920 × 708 CSS pixels, with a
560 × 660 renderer pane. MapLibre and deck.gl used the two canvases from the original
prototype arrangement. The geographic adapters approximate the grid around its centre.
This validates the visual-to-cell round trip within the bench. Exact external
registration, a real basemap, and scale-up to the demonstrator remain to be tested.

The first-display proxy runs from page navigation through archive reads, startup, an
initial renderer draw and two animation callbacks. The bench then plays 14 archived
frames without interpolating depth while following the same pan and zoom path across
120 `requestAnimationFrame` intervals. It reports per-pass median, nearest-rank 95th
percentile and worst interval. These are browser scheduling intervals. CPU submission
has its own series, and GPU execution time is outside this setup. Chrome process memory
is summed proportional set size (PSS) from `smaps_rollup` for the process IDs returned
by the browser, with page JavaScript heap recorded separately. This measure excludes
GPU VRAM and is unavailable for the WebKitGTK wrapper. The first-display proxy and
memory both include the common fixture and runtime.

The bench is under `conception/essais/prototype/affichage/` outside Git. The original
`index.html`, `run.mjs`, and [vertical slice snapshots](../affichage/README.md) remain
available independently. From the disposable prototype folder, use its existing local
dependencies and an output path outside the source tree.

```sh
env HYDROFLOW_LOT=E1 flock ../commun/machine.lock node renderer-bench.mjs hardware /path/to/evidence
env HYDROFLOW_LOT=E1 flock ../commun/machine.lock node renderer-bench.mjs software /path/to/software --skip-controls

cc -O2 renderer-bench-desktop.c -o /tmp/hydroflow-e1-webkitgtk $(pkg-config --cflags --libs webkit2gtk-4.1)
env HYDROFLOW_LOT=E1 HYDROFLOW_E1_WEBKITGTK=/tmp/hydroflow-e1-webkitgtk GDK_SCALE=1 \
  flock ../commun/machine.lock node renderer-bench.mjs desktop /path/to/desktop
```

The Chrome session needs access to the workstation's NVIDIA device through EGL.
The desktop run needs the local Linux graphical session and WebKitGTK 4.1 development
libraries. The raw report names all screenshots produced by each run. The two
first-round desktop snapshots are retained here. After collecting all three raw
reports and their selected screenshots in one folder, run the disposable
`renderer-bench-summary.py` on that folder to check image hashes and generate the
summary.

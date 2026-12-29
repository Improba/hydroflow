# Interactive Reyran field

Install the pinned dependencies into the Git-ignored work directory once. From the repository root:

```bash
mkdir -p .work/field-view
npm --prefix .work/field-view install --save-exact \
  esbuild@0.28.2 maplibre-gl@6.23.1 @deck.gl/core@10.0.0 @deck.gl/layers@10.0.0 \
  three@0.188.0 uplot@1.6.32 playwright-core@1.66.1
HYDROFLOW_LOT=R-D3 node docs/design/mockups/field/serve.mjs
```

Open the loopback address that the server prints. Stop it with Ctrl+C. A compatible existing installation can be selected with `HYDROFLOW_FIELD_NODE_MODULES` set to its absolute `node_modules` path. The server verifies package versions and builds the bundle in memory. Dependency installation may need network access. The running page uses local files only, with no external basemap, CDN, account, API key or service.

The [fixture manifest](extract/manifest.json) records the source files, exact crop and checksums. The extract comes from the unvalidated Reyran demonstration with a fictional reservoir and real terrain from the June 2022 IGN LiDAR HD survey under Open Licence 2.0. The water depth map uses a 190 × 440 crop of the 5 m grid, copied without resampling from four archived depth fields. All three archived probe series are kept at their 5 s cadence. The map uses the latest **included** frame at or before the selected time. The Plan view uses the E1 local approximation for geographic placement. Relief drapes the same depth raster over the terrain in local metres. The numerical readout accesses the original cell or probe sample independently of the rendering engine.

Click on a curve or move the timeline to select a sample. Hover a curve to preview a different time while the map and selection stay fixed. Select a probe to show its own readings and map position. Plan and Relief stay available as explicit choices.

No exclusion mask accompanies the extract. The selected probe, chart readings, hover previews and map cell readouts are all marked unverified in Plan and Relief. Keep the numbers with the archive for inspection only.

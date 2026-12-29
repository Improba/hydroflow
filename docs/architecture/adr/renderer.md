# Studio renderer

**Status:** Proposed at the R0 gate (O3). Second provider unavailable.

Use MapLibre GL JS for the georeferenced plan view and deck.gl for the hydraulic field
layer. Make the basemap optional so the study opens with its own terrain and results offline.
Use three.js for scenes that have only local coordinates. Treat relief as a separate
experiment for F-STU-008. The plan view remains the entry point, with no automatic
switch to relief.

The [E1 bench](../../../validation/reports/gates/r0/renderer/README.md) compares the
three candidates with the same archived Reyran frames, camera path and application
selection logic. MapLibre and deck.gl offer the geographic context required by the
studio. three.js works in metres directly. The candidates had similar frame intervals
on the tested scene. Revisit CesiumJS if a later phase requires a globe or tiled 3D terrain.

Keep the archive clock, palette, masks, probes and sections independent of the renderer
and interface framework. Each renderer projects and unprojects display coordinates.
Resolve the cell in the study grid and read the archived value for curves and section
samples. Distinguish dry and missing cells and label any future time interpolation.

The Reyran fixture is unvalidated and the georeferenced adapters approximate the grid
around its centre. Before D2, verify registration and cell selection against independent
control points and actual grid edges. Test the optional basemap and the local synthetic
example in the studio, then measure at demonstrator scale. Relief has its own visual
witness and needs a separate performance assessment if approved.

Both finalists rendered in WebKitGTK. The full Tauri shell and Windows installers remain
to be checked. Windows performance also remains unmeasured.

# Studio renderer

**Status** D2-5 uses Giro3D for both views, at the owner's request (O3).

Mount the map in React. Open in a top-down orthographic Plan with an optional
basemap. Let the user switch to Relief and back without changing time, probe,
model or archive. Relief drapes a 2D result over terrain. Keep a lightweight
local Plan when WebGL is unavailable and keep charts and the timeline usable.

The [Giro3D trial](../../../validation/reports/gates/d1/giro3d/README.md)
uses the archived Reyran extract offline in Lambert-93. Use CPU ray intersections
for selection. GPU picking returned neighbouring cells at this scale.
Resolve values from the original grid, never from colours or the rendered mesh.
Keep time, palettes, masks, probes and sections independent of React and Giro3D.
Distinguish dry and missing cells. Label any future interpolation.

The [browser checks](../../../validation/reports/gates/d2/studio/README.md)
cover archive colours, image consent and fallback. The [grid witness](../../../validation/reports/gates/d2/studio/registration/README.md)
checks projected coordinates, edges and repaint times. The locked build emits
third-party notices. The optional Giro3D chunk is about 275 kB gzipped.
Windows, Tauri and sustained playback on the full demonstrator remain unverified.

The [earlier E1 comparison](../../../validation/reports/gates/r0/renderer/README.md)
covered MapLibre GL JS with deck.gl, three.js and CesiumJS. Keep the first two
approaches as alternatives if the new candidate fails the D2 checks.
E1 timings do not transfer to Giro3D.

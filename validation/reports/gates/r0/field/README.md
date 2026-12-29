# R-D3 · Interactive Reyran field evidence

The [interactive mockup](../../../../../docs/design/mockups/field/README.md) combines the E1 plan rendering candidate, MapLibre GL JS with deck.gl, with a manual three.js Relief view and the E6 uPlot charts. Both views render the same archived 2D depth raster. The figure is an unvalidated demonstration with a fictional reservoir and real terrain.

[Playwright witnesses](witnesses.json) were produced by the loopback server and Chrome at 1440 × 900 and 390 × 844 on the reference NVIDIA GPU. The same scenario passed with [SwiftShader software rendering](software-witnesses.json). Keyboard input moved the timeline to the last frame and synchronized both charts. A chart click and a temporary hover were verified on desktop. On mobile, a chart click moved the timeline near its start, and the keyboard selected the exact 155 s record. A probe switch preserved that selection. Both view switches preserved the 150 s field and its exact cell depth. Each map rendering has a distinct screenshot hash and records its GPU renderer. Both viewport widths fit without horizontal overflow. The browser reported no errors or external requests.

[Plan capture](plan.png) and [Relief capture](relief.png) show the same Confluence probe and time selection at desktop size. Expected probe readings come from the original archived series. The [fixture manifest](../../../../../docs/design/mockups/field/extract/manifest.json) records the independent Float32 reads from the uncropped 150 s field and checksums for the stored extract.

## Replay

Follow the local dependency setup in the mockup README. From the repository root, run:

```bash
HYDROFLOW_LOT=R-D3 node docs/design/mockups/field/serve.mjs validation/reports/gates/r0/field
```

The test uses Google Chrome at `/usr/bin/google-chrome` by default. Override with `HYDROFLOW_CHROME`. The reference run selected the local NVIDIA driver with `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/10_nvidia.json`.

## Limits

This result demonstrates the integrated interaction, using a crop, four saved depth fields, one active probe and a fixed map framing. The [standalone E6 report](../charts/README.md) contains the comparative timing measurements. This integrated check does not time the two libraries, measure visual accessibility or close the R-D3 review. The Plan adapter uses the E1 local geographic approximation. No production code, complete terrain archive or downloaded libraries are included.

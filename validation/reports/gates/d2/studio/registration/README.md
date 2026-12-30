# Studio grid registration

The production `StudioMap` component was built with Vite and opened in Chrome
with SwiftShader. The witness used the pinned [Reyran extract](../../../../../../docs/design/mockups/field/extract/manifest.json)
at 150 s. The IGN LiDAR HD terrain is under Licence Ouverte 2.0. The water depths
are archived demonstration values. This replay verifies the renderer's
registration and picking.

The script verifies the compressed and decoded raster hashes, then reverses the
south-first archive rows for the Studio. It checks all four Plan corner cell
centres. In each view it locates the three archived probes, clears each seeded
selection, clicks the projected marker position, and compares the selected
cell and depth with the original archive. It blocks every off-origin request.
The [report](report.json) records the six readings, device, startup duration
and time from the test click to the completed Relief view and 420 s frame.
Both frames are preloaded in this witness. The frame change also checks the
selected Confluence reading against the archive at 420 s.

[Plan](plan.png) and [Relief](relief.png) show the same Confluence selection.

## Replay outside CI

From the repository root, use Node.js 24 and Google Chrome. The pinned D1
Playwright lock supplies the browser control code. The production frontend
lock supplies the map and build dependencies. These commands use the local npm
cache and write the replay outputs to a fresh temporary directory.

```sh
npm --prefix front ci --offline --ignore-scripts --no-fund --no-audit
registration_tools=$(mktemp -d /tmp/hydroflow-registration-tools.XXXXXX)
registration_output=$(mktemp -d /tmp/hydroflow-registration-output.XXXXXX)
cp validation/reports/gates/d1/giro3d/package*.json "$registration_tools/"
npm --prefix "$registration_tools" ci --offline --ignore-scripts --no-fund --no-audit
node validation/reports/gates/d2/studio/registration/replay.mjs \
  "$registration_tools" "$registration_output"
```

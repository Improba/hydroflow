# E6 · Synchronized Reyran charts

**Scope: preparatory evidence.** The [R-D3 field witnesses](../field/README.md) cover integration with the E1 renderer and uPlot. The timings here come from a standalone comparison. The temporary bench uses the actual Reyran elevation and saved depth rasters, with a plan and a hillshade view. Results describe an unvalidated hydraulic prototype with a fictional reservoir. The terrain comes from IGN LiDAR HD under Open Licence 2.0.

## Protocol

Build both candidates from dependencies already installed for the local rendering trials. Serve the bench and recorded data over loopback and block all other browser requests. Use Canvas charts, identical probe data and display ranges, and the same map code. Show depth and speed separately for three probes at 361 times each. The 27 saved depth fields have 240,000 cells each and use a different time cadence from the probe data.

Run six Chrome rounds per candidate, alternating order. First construction measures the two synchronous chart initializations and initial cursor draw once data is loaded. Preload all 27 depth fields. For updates, discard eight warmup operations and keep 24 per interaction and round. The scripted inputs measure browser handler-to-draw submission and a second-animation-frame proxy for a rendering opportunity. The proxy includes refresh scheduling and does not measure when a monitor displays the result.

The standalone bench sits at `conception/essais/prototype/courbes/` beside the shared dependencies in `affichage/node_modules` and input data in `champ-reyran/jeu`. From the bench directory, run `HYDROFLOW_LOT=E6 node run.mjs <output-directory>` to replay, or `HYDROFLOW_LOT=E6 node run.mjs --serve` to open the interactive bench. Both commands use a loopback server without external dependencies at runtime.

## Evidence

[Measurements and raw samples](measurements.json) include versions, environment, source hashes and sample-level data. [uPlot capture](uplot.png) and [ECharts capture](echarts.png) show the same selected sample and the corresponding saved map frame.

Trusted Playwright input exercises keyboard map-to-chart and pointer chart-to-map synchronization, pointer hover, the Plan/Relief switch and the visible readings. The hover and map input also change chart canvas pixels. The selected time and displayed field time are checked independently. The six displayed depth and speed readings are checked against the source at the initial, selected, hovered and end times. Map pixel hashes change between times and modes and agree between candidates for the same time and mode.

The comparisons use a headless Linux machine and preloaded local frames. They cover one record length and two quantities in Chrome. They leave the R-D3 layout, E1 integration, visible display performance, high-density field retrieval and long or discontinuous series for follow-up. No second-provider review has been run.

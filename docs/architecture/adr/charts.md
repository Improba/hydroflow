# Choose the Studio chart library

**Status: proposed for R0.** Provisional answer to Q4 for the synchronized probe charts. Independent second-provider review is pending.

Use **uPlot** as the first D2 implementation candidate. Apache ECharts is the alternative if the Studio needs capabilities that materially increase the effort of a uPlot adapter. Both candidates pass the same synchronization and value checks on the Reyran prototype. See the [E6 evidence](../../../validation/reports/gates/r0/charts/README.md) for timings, bundle sizes and test conditions.

The Studio owns one elapsed simulation clock. The map timeline and either chart update it through the same action. A hover previews the recorded chart sample and leaves the selected time and map frame intact. The map shows the timestamp of the most recent saved field at or before the selection, with no interpolation in this trial. If F-STU-008 is promoted, keep the Plan and Relief switch available in the results view and preserve the clock when switching.

Render depth and speed on separate axes with a shared time domain. Read probe and section values from result data, including units and missing values. Provide a keyboard-operated timeline and a numerical readout alongside the canvas. Keep the chart adapter independent of the UI framework and terrain renderer. Update cursors without replacing series on every time change.

The decision is based on the real terrain and recorded series of an unvalidated Reyran demonstration with a fictional reservoir. The standalone bench uses a Canvas map with plan and hillshade views. The [R-D3 field witnesses](../../../validation/reports/gates/r0/field/README.md) verify the integration with the E1 renderer and uPlot. The comparative timings still describe the standalone bench. Revisit the library if the integration introduces interaction delays or the results workload needs longer records, section discharge or inaccessible interactions that the adapter cannot support.

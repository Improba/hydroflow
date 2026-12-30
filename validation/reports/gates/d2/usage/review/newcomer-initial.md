# First-time Studio review

Model: GPT-6. Role: first-time design engineer. Reviewed all 12 supplied screenshots against the design principles, relevant results, terrain and comparison mockups, F-STU/F-CMP catalogue entries and mockup rubric. Static visual review only: clicks, keyboard operation, contrast and scrolling were not tested.

## Blocking interpretation risk

- `read-giro3d-partial-partial-peak-series-last-saved-frame`: the selected quantity is Peak depth, but the selected excluded cell displays 2.994 m while the corresponding complete-run cell views withhold the saved peak for an excluded cell. The nearby exclusion warning helps, but presenting a peak as an ordinary number in the incomplete view creates an inconsistent and unsafe reading. Withhold it consistently or explicitly explain why it is shown and unusable.

## Disruptive

- `read-canvas-registered-cell-depth`, `read-giro3d-registered-cell-depth` and `read-canvas-registered-probe-edge`: the map says Registered exclusion, but the excluded area is not visibly hatched at this scale. The cell says the peak is withheld while the probe immediately below displays a green peak value, qualified by an orange warning. A newcomer could take the prominent number away without the warning. Make exclusion spatially legible and distinguish informational excluded values from usable peaks.
- `compare-narrow-390`: the numerical summary is clipped on the right, with no visible indication that it can be scrolled horizontally. Long run names in the selectors are truncated, making A and B harder to verify. Reflow the table and expose full selected names. Excessive decimal precision also makes the readings difficult to scan.
- `prepare-terrain-provenance`: the warning that applying the grid resets spatial inputs is cut off below the fixed footer, while the footer says apply or discard without showing either action in this view. A newcomer must discover the inner scroll before deciding. Keep the complete consequences and decision controls together and visible.
- `read-canvas-missing-missing-peak_depth`: a green Complete results banner sits immediately above an all-missing quantity warning. Completion is an execution state, but the wording can imply complete data. Name the completed run and missing field distinctly.

## Minor and positive observations

- The first click on `compare-run-choice` is clear: assign recent runs to A and B, then compare. B minus A is explicit. On narrow screens the recent-run choices start collapsed, making the truncated menus more consequential.
- Preparation has a clear step sequence, editable values with rationales, changed-setting count, provenance and an explicit discard confirmation. The failure screen gives a diagnostics route, although the raw `h=-43.1875 > dry_depth=...` message does not identify which input to correct.
- Failed and interrupted states, saved-frame coverage, no interpolation and model research status are visible. The step-limit screen separates failed execution from unconverged results. The partial peak view explains that only one of 101 frames was saved.
- Plan/Relief, map quantity, timeline and observation controls occupy consistent positions, matching the design direction. The screenshot set does not show Relief selected, so preservation of state and terrain-view labelling cannot be assessed.
- Terms such as registered exclusion, mask registration, dry depth and Courant number need a short contextual explanation for a newcomer. The numerous 12 to 16 digit readings imply precision beyond what the display helps interpret.

First-click expectations are inferred from static images, not observed user actions. No claim is made about functionality or measured accessibility.

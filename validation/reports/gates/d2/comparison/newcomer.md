# D2-8 final independent visual review

Decision: **pass with nonblocking observations for the 35 supplied captured states**. No blocking visual defect is identified in this set. This verdict covers visual conformance, not numerical correctness, interactive behavior, or every possible screen state.

Revision supplied by coordinator: `f035daa`. Capture directory: `.work/compare-focused-iWIXWf/`. All 35 PNG images were opened and visually inspected individually. This is the same independent reviewer's follow-up from a newcomer perspective, not a fresh scored usability attempt. The review used the previously read AGENTS, PRODUCT, D2-8 screen requirements, the R0 fixed rubric and relevant design principles/mockups. No other review, implementation, holdout, external source, or export payload was consulted. Revision provenance was supplied rather than independently established from implementation history. No tracked changes or commits were made.

## Fixed rubric

The five dimensions are those fixed by R0 R-D3 step 4. No numerical threshold has been invented.

| Dimension | Verdict | Visible basis |
|---|---|---|
| Orientation | Pass | Named A/B run choices, variant cards, B minus A wording, paired maps, a shared timeline, and labelled probe readings. Narrow widths retain the same order in a vertical layout. |
| Professional terminology | Pass with observations | Hydraulic variables and units, located input changes, explicit Output interval (s), named mask details. Excessive precision and some storage-oriented nested field labels remain. |
| State feedback | Pass within coverage | Archive loading, interrupted partial results, failed/unconverged status, disjoint saved quantities, local connection error and retry result, actual Relief and an explicit fallback are now shown. |
| Error prevention | Pass | Copy intent and Apply/Discard are explicit. Unsupported differences are withheld. Missing, excluded and edge applicability are identified. The connection error provides a recovery action. |
| Quality and limitations | Pass | Prominent research warning and Model evidence and limits action precede comparison values. Narrow evidence dialogs show readable applicability limits. Raw statistics carry local-applicability qualifications. |

## Findings resolved

The assumptions summary identifies 16 changed cells, previews an increase and a decrease, locates each by row/column and projected coordinates, and offers the complete paginated list. The two expanded screenshots visibly cover all 16 entries. This resolves the original blocking omission of the spatial edit's extent.

Mask metadata has a readable summary and optional named detail fields. The missing-mask numerical summary explicitly warns that exclusion applicability is unverified while labelling its numbers as raw CLI statistics. The Output interval row now includes seconds. Ordinary run selectors now lead with the variant name and include date/status information, resolving the earlier ID-only orientation concern.

The comparison page now prominently states that the model is research, qualified transient validation remains pending, and flood prediction is outside demonstrated scope. The model-limits dialog remains readable at both narrow widths. Actual Relief shows a terrain view at vertical scale 1x; the unavailable-device capture explicitly says it is showing Plan. Neither rendering claims different physics.

## Image-by-image coverage

Each row represents an individual visual inspection. Filenames are relative to the capture directory.

| Image | Observation |
|---|---|
| `compare-original-study.png` | Settled Plan input map, baseline title, copy action, research model and assumed bed are readable. |
| `compare-copy-dialog.png` | Separate-copy intent, name field and Create variant action are clear. |
| `compare-copied-study.png` | New variant identity and retained input context are visible. |
| `compare-variant-edit.png` | Pending grid edit has units, ordering guidance, Apply/Discard and disabled continuation. |
| `compare-variant-complete.png` | Completed 8/8 s run and complete results appear below the model-limits explanation. |
| `compare-run-choice.png` | Unselected A/B controls and disabled comparison action clearly identify the next step. This does not establish an empty run list. |
| `compare-shared-initial.png` | Named selections, research banner, corrected input-change summary, initial maps, +0.25 m selected value and 0 s sample are coherent. |
| `compare-shared-final.png` | Maps, timeline and selected sample show 8 s. |
| `compare-shared-plot-selection.png` | Maps, timeline and plot selection show 4 s. |
| `compare-negative-cell.png` | A selected cell shows -0.25 m and negative map colour, separately from the named probe reading. |
| `compare-saved-peak-difference.png` | Eastern probe peaks occur at different A/B times; saved-peak difference is distinguished from the final instantaneous sample. |
| `compare-assumptions-changes-first-page.png` | Twelve located depth changes and page 1 of 2 are readable. The plot is visibly in its Opening plot state in this capture. |
| `compare-assumptions-changes-last-page.png` | Final four changes and 13 to 16 of 16 shown are visible, with disabled Next page; plot is settled. |
| `compare-assumptions-mask-details.png` | Expanded source/grid fields are readable; missing B mask remains explicit. |
| `compare-unverified-mask.png` | Registered-versus-missing mask summary, withheld local map/probe differences and adjacent raw-statistics applicability warning are visible. |
| `compare-probe-edge.png` | Edge exclusion and withheld cell/probe differences are explicit. |
| `compare-probe-excluded.png` | Inside-mask exclusion and withheld probe comparison are explicit. |
| `compare-partial-results.png` | Interrupted B, partial results and withholding persist across cards, maps, probe and numerical summary; interval values now have units. |
| `compare-unconverged-comparison.png` | Failed execution and Unconverged result state are distinct. Maps explain incompatible grids; probe/summary differences are withheld. This fixture also lacks B probe/mask data, so it is not an isolated matching-grid non-convergence test. |
| `compare-disjoint-saved-quantities.png` | Different saved variables are listed; maps, probe differences and summary explain no matching quantities rather than inventing values. |
| `compare-loading-archives.png` | Spinner and Reading both run archives message show a clear bounded loading state while A/B controls remain. |
| `compare-local-connection-error.png` | Existing A/B maps remain visible. Difference areas explain the local server connection problem; Retry comparison is visible in the summary. |
| `compare-local-connection-retried.png` | Normal difference map, plot and summary are restored for the same named pair. A still image cannot prove that the retry button caused recovery. |
| `compare-relief-canvas.png` | Requested Relief explicitly reports unavailable rendering and Showing Plan in each view; 2 s timeline and readings remain visible. |
| `compare-relief-giro3d.png` | Oblique terrain views and difference map are present with Relief, Terrain view and Vertical scale 1x labels. Shared 2 s context and model warning remain. |
| `compare-narrow-320.png` | Stacked run cards/maps, warning, evidence action, controls and plot remain readable within 320 px. Summary columns extend beyond the visible table area; horizontal access is unverified. |
| `compare-narrow-390.png` | Same content hierarchy survives at 390 px with more breathing room. Right-hand summary columns are still outside the visible table area. |
| `compare-narrow-model-limits-320.png` | Model limits modal fits the width with readable applicability text and Close action; its content extends below the visible modal area. Scrolling/focus behavior cannot be assessed. |
| `compare-narrow-model-limits-390.png` | Evidence modal retains a readable warning, definitions and Close action at 390 px. |
| `compare-export-complete-dialog.png` | Named run and complete status accompany the three described export choices. |
| `compare-export-complete-series.png` | CSV ready message and download action retain complete status. |
| `compare-export-complete-fields.png` | Zarr ready message/download and ZIP/Zarr v3 description are legible. |
| `compare-export-complete-study.png` | Replay package description, ready message and download action are clear. |
| `compare-export-partial-dialog.png` | Partial status remains visible beside the three export choices. |
| `compare-export-partial-series.png` | CSV readiness retains the partial-results label. File contents are outside review scope. |

## Nonblocking observations

1. Readings still commonly show 15 or more digits. A consistent shorter displayed precision would aid scanning and reduce awkward line wraps at narrow widths, while retaining full precision in export/detail.
2. The narrow numerical-summary table is visibly wider than its container. These images do not show whether horizontal scrolling, keyboard access or a discoverable overflow cue permits reading its remaining columns. Verify that behavior separately; the screenshots alone establish neither accessibility nor a blocking failure.
3. The missing-mask assumption section calls the availability change Excluded cells and 360 changed cells although only one cell was excluded in A. The paired Clear/None recorded values explain it, but Mask cell status would be less ambiguous.
4. Deeply nested assumptions in the unconverged/disjoint fixtures remain verbose and expose names such as horizontal_grid and depth_average. This is readable technical detail, but a shorter hydraulic summary would help a newcomer.
5. The unavailable Relief control remains selected while the map is Plan. The explicit fallback message makes this honest; it would be slightly clearer to distinguish requested and displayed view if this becomes a common workflow.
6. Partial differences remain entirely withheld rather than limited to shared recorded times as described by the mockup. This conservative policy is clearly communicated, but its deliberate deviation should remain documented outside this review.

## Remaining limits

The new evidence substantially closes the previous missing-state coverage: actual Relief, fallback, narrow layouts, evidence access, controlled archive loading, local connection failure/recovery, disjoint quantities and failed/unconverged state are now directly visible. The failure capture establishes retained local display during a failed comparison request, not full offline functionality of every action.

Still unshown are an actually empty run list, export preparation/loading failures, failed archive retrieval before any run is loaded, and unconverged results on otherwise compatible grids with common probes. The inconclusive combination of failure, differing grids and missing probes must not be used to infer all those independent behaviors. The provided fixed-state set supports this visual pass; it is not exhaustive proof of all application states.

No screenshot proves interaction timing, keyboard behavior, screen-reader semantics, focus trapping, modal/table scrolling, animation, unchanged original storage, numeric correctness, CLI equality, downloaded content, scientific validity, or timed task success. Renderer names are taken from the supplied filenames; only the visible perspective and fallback labels were verified. No application, implementation or CI was run. This review is not a scored user attempt and does not replace the software/scientific evidence required by D2-8.

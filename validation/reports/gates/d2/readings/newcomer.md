# D2-7 independent novice screen review, final

**Acceptance: I accept the visible D2-7 reading screens at `ae592b9`, within the screenshot scope below. Both blockers from my previous review are resolved. I found no remaining blocking screen-conformance issue in the 77 supplied captures.**

This is an independent novice-perspective review of all 77 `read-*.png` files in `.work/studio-check-U6jugN`. Each image was opened and visually inspected. Equivalent Canvas and Giro3D cases were compared together, but none was omitted. The review uses `docs/PRODUCT.md`, D2-7 in `docs/plans/d2.md`, `docs/design/principles.md`, the relevant results, Plan and evidence mockups and field guidance, and the five-part screenshot rubric in `docs/plans/archive/r0-produit.md`, R-D3 step 4. I did not consult implementation, other reviewers' notes, or holdout tasks. I used no network or GitHub access. This report is the only file written for this re-review.

## Prior blockers

| Finding | Final outcome | Visible evidence |
|---|---|---|
| B1: The profile bed had no visible provenance, making assumed elevation look like measured input. | Resolved. | Normal, drawn, partial and missing profiles now place `Assumed bed` with the explanation that the fictional valley elevations are used as the model bed directly above the chart. The adjacent `Calculated water surface` explanation says it is bed elevation plus saved depth. The same bed assumption is visible at the top of Properties and Diagnostics for these fixtures. Examples: both `registered-section-profile`, both `registered-drawn-profile`, both `missing-profile-missing-water-surface`, both `partial-partial-section-and-profile`, and `read-giro3d-registered-diagnostic-evidence.png`. This closes the provenance and assumption disclosure concern under PRODUCT F-QUA-007, D2-7, and principles 2 and 4 for the shown assumed-bed case. |
| B2: The point was excluded but the map had no visible exclusion overlay or key. | Resolved. | A hatched registered exclusion is now drawn around the small fixture area and a `Registered exclusion` hatch key stays visible. Dedicated depth and speed captures show this before selecting a point, in Canvas Plan, Giro3D Plan and actual Giro3D Relief. Canvas Relief fallback retains the overlay and explicitly explains that Plan is being shown. The inside-cell readout also says `In registered exclusion`. Examples: all eight `registered-exclusion-*` captures, both `registered-probe-inside`, `read-giro3d-registered-relief.png`, and `read-canvas-registered-relief-canvas-fallback.png`. Absent and uncertain registration states display `Applicability unverified` with the cause instead of inventing an exclusion area. |

## Fixed rubric outcomes

| Rubric | Outcome | Novice-facing evidence |
|---|---|---|
| Orientation | Pass for shown states. | Run name, recorded-run context, selected field, Plan/Relief switch, timeline timestamp and observation selector remain identifiable. A blank observation panel instructs the reader to select a cell or location. Registered probes and the section are named on the map. Draw section and Draw profile controls are beside the observation selector. Relief says terrain view, 2D shallow water and vertical scale 1x, so the image does not claim a new physical model. |
| Professional terminology | Pass, with a nonblocking evidence-document readability note. | Water depth, speed, directional velocities, extent, signed discharge, bed and water surface have units and readable legends. The sign of section flow is explained in words. The CRS and vertical datum have short explanations. Assumed bed and calculated surface are now explicitly distinguished. The model sheet and validation matrix remain technically dense, as noted below. |
| Feedback | Pass for captured outcomes. | Selected sample time agrees with map timeline time at 2, 16, 20 and 22 seconds. A separate dashed preview and Preview box at 20 seconds do not replace the selected 2-second sample. Keyboard-next-sample captures show 22 seconds across the relevant controls. Missing values say Unavailable or Missing, and the interrupted run has amber partial/archive messages plus disabled one-frame playback controls. |
| Error prevention | Pass for shown cases. | Inside and boundary probes expressly prohibit peak comparison. An outside probe still states that other model limits apply. Missing or uncertain masks withhold comparison. Peak maps say they are maxima over saved frames and that the timeline controls plots only. Point and section peaks disclose saved-sample cadence and warn that an extreme between frames may be missed. Depth absent from the archive produces a terrain-only warning rather than fabricated wet/dry colouring. |
| Readability of quality and limitations | Pass, with nonblocking wording notes. | Partial record coverage is visible above the map and again beside the plot. Missing quantity maps use a distinct pattern and explanatory warning. Dry cells have explicit dry text, distinct from unavailable data. The exclusion hatch/key and assumed-bed explanations are visible at the reading surface. Diagnostics separates execution, warnings and water-balance residual and provides model sheet, limits, matrix and report links. The model sheet and matrix are legible in open dialogs. |

## D2-7 reading checks

- Map fields: depth, speed, inundation extent, peak depth and peak speed have coherent named legends. Directional velocity cases use signed scales. Cell identifiers, coordinates and units are visible beside selected values.
- Point series: depth, speed, east velocity and north velocity have distinct legend entries, labelled axes and an explicit selected-sample box. The two velocity curves can nearly overlap, but the separate numeric readings remain available.
- Sections and profiles: discharge identifies the positive direction and its peak time. Profiles show one horizontal segment per sampled cell, distance along the line, highlighted span, numeric values and saved time. The 20-to-22-second profile captures preserve the selected 65-to-70-metre span while changing the water-surface reading. Drawn line results and registered line results share the same reading structure.
- Sampling and navigation: the shown map, timeline and plot states agree. A peak-speed jump shows 16 seconds; next-sample states show 22 seconds; preview stays distinct from committed selection. These are state-consistency observations, not proof of the event handlers.
- Applicability: inside, edge, outside, absent mask and uncertain registration all have different explicit wording. The outside case does not promise universal validity. Registered overlay continuity is visible in both views and on return to Plan.
- Missing and partial data: unavailable depth/speed peaks remain unavailable. A missing water surface retains the bed profile and marks the missing surface rather than drawing a zero surface. Missing section discharge shows missing indicators and an unavailable reading. Partial data says one of 101 scheduled frames was saved and does not suggest a completed 4,000-second record.
- Rendering fallback: Canvas states explicitly explain when Relief is unavailable and keep the Plan reading, timestamp, exclusion key and point warning visible. Actual Giro3D Relief preserves the same selected reading and limitations, and returning to Plan retains 20 seconds and the selected point.
- Evidence: the dedicated Diagnostics capture exposes four evidence links. The model sheet explains saved-output sampling and model scope. The matrix gives case references and thresholds and points to a separate verdict report.

## Nonblocking notes

1. In both missing peak-map states, the green `Complete results` banner appears above `No saved samples for this quantity. All map values are missing.` The warning, pattern and unavailable values make the actual condition clear. `Complete frame archive` or equivalent narrower wording could reduce a novice's initial misreading.
2. Numeric selected-sample boxes often expose many decimal places. They fit, but the apparent precision and scanning burden exceed what the compact map readout suggests. This review does not determine the scientifically appropriate rounding policy.
3. The matrix dialog begins with repository regeneration commands and uses `ready` in the Status column. A novice cannot treat that word as a passing verdict. The visible link to the verdict report helps, but a short plain-language distinction between case readiness and validation outcome would improve this secondary evidence view.
4. The registered exclusion is small relative to the displayed domain and its probe labels. It is now visibly marked and keyed, which resolves the prior absence. These captures do not establish its readability at every zoom level or with denser real-world labels.

## Limitations

This acceptance covers visible conformance of the supplied D2-7 states. It is not approval of the whole D2 gate or a scientific validation verdict. Screenshots cannot verify numerical extraction, interpolation rules, mask registration correctness, archive integrity, interaction implementation, keyboard operation, focus order, animation, performance or accessible semantics. State names are not used as proof that the named action succeeded. The visible resulting states were inspected.

The set provides loaded, dry, missing, partial and rendering-fallback cases. It does not provide dedicated empty-run, failed-run, unconverged-run or disconnected/offline captures, a measured-bed provenance example, or a dedicated selected thin-film case. No claim is made about those absent states. The Canvas all-dry capture includes `Opening plot`, so its final plotted series is not demonstrated by that image; the Giro3D counterpart shows the completed dry series. Some Overview Properties panels end partway through explanatory content in the capture; the dedicated Diagnostics view does show the evidence links. This review cannot establish the scrolling behavior.

Contrast ratios, pointer-target sizes and fit at other window sizes were not measured. The fixed first-click and tool-measurement methods from the archive are separate from this screenshot critique. As an agent reviewer, I may also understand hydraulic terminology that a human novice would not. No holdout task or human usability claim is inferred.

## Complete image coverage

Every file below was opened and inspected. `Pass` means no blocking issue was found in the visible state, subject to the limitations and nonblocking notes above. Paths are relative to `.work/studio-check-U6jugN/`.

| File | Outcome and checked state |
|---|---|
| `read-canvas-baseline-all-dry-cell.png` | Pass: Dry cell, numerical readout and dry versus missing distinction; final plot not shown because capture says Opening plot. |
| `read-canvas-baseline-paint-depth.png` | Pass: Depth field, legend, selected time and unverified applicability label. |
| `read-canvas-baseline-paint-extent.png` | Pass: Extent field and inundated/dry/missing legend. |
| `read-canvas-baseline-paint-peak_depth.png` | Pass: Peak depth, saved-frame maximum disclosure and timeline role. |
| `read-canvas-baseline-paint-peak_speed.png` | Pass: Peak speed, saved-frame maximum disclosure and timeline role. |
| `read-canvas-baseline-paint-speed.png` | Pass: Speed field, legend and unverified applicability label. |
| `read-canvas-baseline-probe-absent-mask.png` | Pass: No-mask comparison withheld warning and point series. |
| `read-canvas-missing-missing-peak_depth.png` | Pass: Unavailable peak depth, patterned map and missing samples. |
| `read-canvas-missing-missing-peak_speed.png` | Pass: Unavailable peak speed, patterned map and missing samples. |
| `read-canvas-missing-probe-uncertain-registration-missing-fields.png` | Pass: Uncertain registration, unavailable values and terrain-only warning. |
| `read-canvas-missing-profile-missing-water-surface.png` | Pass: Assumed bed retained, computed surface unavailable, missing indicators. |
| `read-canvas-missing-section-missing-discharge.png` | Pass: Signed flow explanation and unavailable discharge. |
| `read-canvas-partial-partial-peak-series-last-saved-frame.png` | Pass: Interrupted state, one saved frame, limited peak archive and disabled playback. |
| `read-canvas-partial-partial-section-and-profile.png` | Pass: Partial profile, dry span, unavailable surface and assumed-bed disclosure. |
| `read-canvas-registered-cell-depth.png` | Pass: Depth cell readout, units, series and registered exclusion. |
| `read-canvas-registered-cell-extent.png` | Pass: Wet cell readout and registered exclusion. |
| `read-canvas-registered-cell-velocity_east.png` | Pass: Signed eastward field and numerical readout. |
| `read-canvas-registered-cell-velocity_north.png` | Pass: Signed northward field and numerical readout. |
| `read-canvas-registered-chart-keyboard-next-sample.png` | Pass: Visible 22-second selected state with focus outline and consistent values. |
| `read-canvas-registered-drawn-profile.png` | Pass: Drawn line, span values and assumed versus calculated provenance. |
| `read-canvas-registered-drawn-series.png` | Pass: Drawn section, flow direction, saved time and peak disclosure. |
| `read-canvas-registered-exclusion-plan-depth.png` | Pass: Unselected depth map with visible exclusion hatch and key. |
| `read-canvas-registered-exclusion-plan-speed.png` | Pass: Unselected speed map with visible exclusion hatch and key. |
| `read-canvas-registered-exclusion-relief-depth.png` | Pass: Depth exclusion hatch/key retained in Relief or explicit Canvas fallback. |
| `read-canvas-registered-exclusion-relief-speed.png` | Pass: Speed exclusion hatch/key retained in Relief or explicit Canvas fallback. |
| `read-canvas-registered-plot-preview-between-saved-frames.png` | Pass: Selected 2-second state distinguished from 20-second preview. |
| `read-canvas-registered-plot-to-timeline-and-map.png` | Pass: 20-second selected sample agrees with map and timeline. |
| `read-canvas-registered-point-peak-jump.png` | Pass: 16-second selection agrees with displayed point peak time. |
| `read-canvas-registered-probe-edge.png` | Pass: Explicit mask-edge exclusion and comparison warning. |
| `read-canvas-registered-probe-inside.png` | Pass: Explicit inside exclusion, map hatch/key and comparison warning. |
| `read-canvas-registered-probe-outside_mask.png` | Pass: Outside-mask state retains other-model-limits qualification. |
| `read-canvas-registered-profile-follows-saved-time.png` | Pass: 22-second surface reading preserves selected 65-to-70-metre span. |
| `read-canvas-registered-relief-canvas-fallback.png` | Pass: Explicit terrain-rendering failure, Plan fallback and preserved reading. |
| `read-canvas-registered-return-to-plan.png` | Pass: Plan return preserves selected point, 20-second time and limitations. |
| `read-canvas-registered-section-profile.png` | Pass: Segmented bed/surface profile, span values and visible provenance. |
| `read-canvas-registered-section-signed-discharge.png` | Pass: Signed-discharge direction, units, selected value and maximum time. |
| `read-canvas-registered-timeline-to-plot.png` | Pass: 2-second selected sample agrees with timeline and map. |
| `read-giro3d-baseline-all-dry-cell.png` | Pass: Dry cell, numerical readout and dry versus missing distinction. |
| `read-giro3d-baseline-paint-depth.png` | Pass: Depth field, legend, selected time and unverified applicability label. |
| `read-giro3d-baseline-paint-extent.png` | Pass: Extent field and inundated/dry/missing legend. |
| `read-giro3d-baseline-paint-peak_depth.png` | Pass: Peak depth, saved-frame maximum disclosure and timeline role. |
| `read-giro3d-baseline-paint-peak_speed.png` | Pass: Peak speed, saved-frame maximum disclosure and timeline role. |
| `read-giro3d-baseline-paint-speed.png` | Pass: Speed field, legend and unverified applicability label. |
| `read-giro3d-baseline-probe-absent-mask.png` | Pass: No-mask comparison withheld warning and point series. |
| `read-giro3d-missing-missing-peak_depth.png` | Pass: Unavailable peak depth, patterned map and missing samples. |
| `read-giro3d-missing-missing-peak_speed.png` | Pass: Unavailable peak speed, patterned map and missing samples. |
| `read-giro3d-missing-probe-uncertain-registration-missing-fields.png` | Pass: Uncertain registration, unavailable values and terrain-only warning. |
| `read-giro3d-missing-profile-missing-water-surface.png` | Pass: Assumed bed retained, computed surface unavailable, missing indicators. |
| `read-giro3d-missing-section-missing-discharge.png` | Pass: Signed flow explanation and unavailable discharge. |
| `read-giro3d-partial-partial-peak-series-last-saved-frame.png` | Pass: Interrupted state, one saved frame, limited peak archive and disabled playback. |
| `read-giro3d-partial-partial-section-and-profile.png` | Pass: Partial profile, dry span, unavailable surface and assumed-bed disclosure. |
| `read-giro3d-registered-cell-depth.png` | Pass: Depth cell readout, units, series and registered exclusion. |
| `read-giro3d-registered-cell-extent.png` | Pass: Wet cell readout and registered exclusion. |
| `read-giro3d-registered-cell-velocity_east.png` | Pass: Signed eastward field and numerical readout. |
| `read-giro3d-registered-cell-velocity_north.png` | Pass: Signed northward field and numerical readout. |
| `read-giro3d-registered-chart-keyboard-next-sample.png` | Pass: Visible 22-second selected state with focus outline and consistent values. |
| `read-giro3d-registered-diagnostic-evidence.png` | Pass: Bed assumption, diagnostic meaning and four evidence links. |
| `read-giro3d-registered-drawn-profile.png` | Pass: Drawn line, span values and assumed versus calculated provenance. |
| `read-giro3d-registered-drawn-series.png` | Pass: Drawn section, flow direction, saved time and peak disclosure. |
| `read-giro3d-registered-exclusion-plan-depth.png` | Pass: Unselected depth map with visible exclusion hatch and key. |
| `read-giro3d-registered-exclusion-plan-speed.png` | Pass: Unselected speed map with visible exclusion hatch and key. |
| `read-giro3d-registered-exclusion-relief-depth.png` | Pass: Depth exclusion hatch/key retained in Relief or explicit Canvas fallback. |
| `read-giro3d-registered-exclusion-relief-speed.png` | Pass: Speed exclusion hatch/key retained in Relief or explicit Canvas fallback. |
| `read-giro3d-registered-model-sheet.png` | Pass: Legible model scope and sampling explanation in evidence dialog. |
| `read-giro3d-registered-plot-preview-between-saved-frames.png` | Pass: Selected 2-second state distinguished from 20-second preview. |
| `read-giro3d-registered-plot-to-timeline-and-map.png` | Pass: 20-second selected sample agrees with map and timeline. |
| `read-giro3d-registered-point-peak-jump.png` | Pass: 16-second selection agrees with displayed point peak time. |
| `read-giro3d-registered-probe-edge.png` | Pass: Explicit mask-edge exclusion and comparison warning. |
| `read-giro3d-registered-probe-inside.png` | Pass: Explicit inside exclusion, map hatch/key and comparison warning. |
| `read-giro3d-registered-probe-outside_mask.png` | Pass: Outside-mask state retains other-model-limits qualification. |
| `read-giro3d-registered-profile-follows-saved-time.png` | Pass: 22-second surface reading preserves selected 65-to-70-metre span. |
| `read-giro3d-registered-relief.png` | Pass: Actual Relief, 2D identity, 1x scale and preserved reading/exclusion. |
| `read-giro3d-registered-return-to-plan.png` | Pass: Plan return preserves selected point, 20-second time and limitations. |
| `read-giro3d-registered-section-profile.png` | Pass: Segmented bed/surface profile, span values and visible provenance. |
| `read-giro3d-registered-section-signed-discharge.png` | Pass: Signed-discharge direction, units, selected value and maximum time. |
| `read-giro3d-registered-timeline-to-plot.png` | Pass: 2-second selected sample agrees with timeline and map. |
| `read-giro3d-registered-validation-matrix.png` | Pass: Visible reference cases/thresholds, report link and secondary readability note. |

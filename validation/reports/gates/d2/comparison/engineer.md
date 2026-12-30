# D2-8 visual review, revision f035daa

Verdict: pass for the 35 supplied screenshot states, with no blocking visual finding. This is a screenshot critique from the design engineer perspective, not a usability score, functional verification, or complete release sign-off. The previously noted missing transient limitation is addressed by the prominent comparison warning and evidence control.

## Fixed rubric

- Orientation: A and B have names, status, run identifiers, a stated B minus A convention, and a shared saved-frame timeline. Maps and plot have units and labels. At narrow widths the maps stack and the page becomes long. The numerical summary extends beyond the visible right edge at 320 and 390 pixels; whether it can be scrolled and discovered requires interaction testing.
- Professional terminology: saved peaks, initial depth, exclusion masks and partial results are appropriately identified. Long numerical values and schema-like names in complex assumption tables reduce readability but do not prevent interpretation of the depicted examples.
- Feedback: loading states identify archive and plot loading. The local connection error says what to check and offers retry; the retry screenshot shows restored comparison. Export dialogs show completeness and readiness. These images do not establish timing or interaction behavior.
- Error prevention: partial and unconverged runs, disjoint quantities, absent masks, excluded locations and mask edges suppress unsupported comparisons with reasons. The raw aggregate warns it includes excluded cells. The partial state withholds all differences, a conservative restriction compared with the mockup's common-time suggestion.
- Evidence and limits: the comparison warns that transient validation is pending and flood prediction is outside demonstrated scope. The narrow evidence view exposes model assumptions and limitations. The research designation, applicability and completeness remain visible beside results. Screenshots cannot establish the correctness of underlying evidence.

## Interpretation and coverage

All 35 images were opened individually: original, copy dialog, copied study, edit and completed variant; run choice; both assumption pages and mask details; initial, final and selected-plot frames, negative cell and saved peak; partial, excluded, edge, unverified, disjoint and unconverged states; complete export dialog and three ready states, partial dialog and CSV ready state; archive loading, local connection error and retry; 320 and 390 pixel comparison and model limits; actual Relief and its Plan fallback.

The shown negative cell is 2.654 minus 2.904 = -0.25 m. The clear western probe has a +0.25 m saved peak difference; the eastern probe shows its independently timed peak difference separately from the selected-time difference. The 16 changed cells are inspectable over two pages. Actual Relief depicts the same two runs and difference with a terrain-view label; the fallback explicitly reports that Relief is unavailable and shows Plan. The screenshots display all three complete export options and the partial CSV ready state, but not the resulting files.

## Remaining limits

No live interactions, code, CLI outputs, export files, external tools or other reviewers' material were inspected. Screenshots cannot establish input persistence, original preservation, synchronization in use, correct mask registration, contrast and target-size measurements, keyboard and screen-reader access, responsive scrolling, first-click performance, numerical parity, file interoperability, replay or scientific validity. A local server error is shown; this does not demonstrate operation with external network access disabled. The unconverged example also has incompatible grids, so it does not isolate the unconverged condition from grid mismatch. Independent model eligibility and all required project checks must be established separately.

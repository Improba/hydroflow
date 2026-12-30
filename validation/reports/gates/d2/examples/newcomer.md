# Independent newcomer review: D2-10 Studio exercises

Signed: Codex independent newcomer reviewer, 30 December 2026.

Scope: screenshot-only review of the PNGs in `.hydroflow-evidence/usage/bridge-26b95e8/` and `examples/.work/gorge-browser-ra9k41m6/`, using the mockup rubric in `examples/docs/testing.md`. All screens were triaged through downscaled contact sheets in `/tmp`; preparation, completion, diagnostics, comparisons, copy/export dialogs, limits and validation states were inspected at full size. No source implementation, other reviews or live application were inspected. No task-completion, timing, download, keyboard-accessibility or recovery claims follow from these images.

Disposition: acceptable orientation for a guided research exercise, with disruptive interpretation issues to resolve or explicitly retain. No screenshot establishes a blocking navigation failure. This is not a full usability or scientific-validity sign-off.

## What works

- Studies, Run history and Compare establish the main locations. The study title, selected tree item and five-step preparation rail give useful context. My predicted first clicks are Prepare study to calculate, Open results after completion, Copy as variant to change an example, Compare run to inspect differences, and Export followed by Series CSV for tabular data. These are predictions, not observed clicks against a target map.
- Working-copy language and the copy dialog explain preservation of the original. The gorge variant explicitly shows the roughness change from 0.035 to 0.045. Comparison tables expose actual changed inputs, including the bridge's two flow samples.
- Units, legends, initial-input versus calculated-field labels and saved-frame counts help interpretation. Peak maps explicitly say that the timeline controls plots only. Probe text warns that peaks between frames may be missed. B minus A and “Lower in B” make the difference direction understandable.
- Research restrictions, fictional assumptions, excluded areas and the warning that a small volume residual can accompany large local errors are visible. Runtime and resource estimates include ranges and dependence on hardware and flow.

## Disruptive findings

1. Gorge `original-completed.png` and `original-diagnostics.png` expose warnings, but `comparison-summary.png` presents both runs as Completed/Complete results without their warning counts or messages. The generic research banner does not communicate these particular outlet problems. Carry each run's warning status into its comparison card, with a direct route to diagnostics.
2. Gorge warning text asks the newcomer to review `diagnostics.backflow_m3` and uses times such as `5.679935931195396e2 s`. It does not show that diagnostic's value or a concrete next action in the captured panel. Explain backflow in plain language, round elapsed time and link the relevant boundary or diagnostic.
3. “Study validated” followed by a hash can read as scientific approval, especially beside green completion badges. The nearby research caveat helps, but the label should identify what was validated, such as input consistency. The captured Validation report is raw JSON, not an accessible explanation of which evidence applies to this study.

## Minor findings and uncertainties

- Bridge `copy-option.png` shows a checked “Reduced incoming flow” option without specifying the reduction. Add the before/after values here, as the gorge dialog does. Screenshots establish the captured checkbox state, not whether it is the untouched default.
- Numerous decimals, technical acronyms and raw paths increase reading effort. Manning n and CRS receive useful explanations; NGF, free outflow and registered exclusion still ask more of a newcomer. Keep precise data available while shortening the primary presentation.
- The gorge estimate screen ends before any run action is visible; the right panel's continuation is not obvious. This suggests a discoverability issue, not proof of an inaccessible button. Long comparison pages likewise require scrolling before probe conclusions.
- Main actions appear distinct at the captured desktop size. Contrast ratios, target dimensions, smaller windows, loading/error states, invalid inputs, non-convergence and recovery were not established by this packet. Those remain separate checks.

## Interpretation follow-up

Signed: Codex independent newcomer reviewer, 30 December 2026.

Static follow-up limited to the corrected estimate, copy, diagnostics and comparison-warning screenshots in `examples/.work/example-bridge-tq14undg/`, plus gorge comparison, diagnostics, boundary labels and validation report in `examples/.work/disclosures-_ktuhhh0/`. No code inspection or live interaction.

Disposition: the principal visible interpretation concerns are substantially addressed. Gorge comparison cards now show each run's two warnings, readable elapsed times and a named link to that run's diagnostics. The bridge explicitly shows zero recorded warnings. This resolves the missing comparison-warning disclosure. Gorge diagnostics replace the internal field-name instruction with plain-language water-entry warnings and show backflow volumes for both runs. Boundary labels now use “Mirror wall” and “Free outflow.” The bridge estimate's “Input checks passed” clearly narrows the earlier validation claim, and its copy dialog states both changes from 0.9 to 0.5 m²/s at 126 and 156 seconds.

Retained limitations: the gorge diagnostics capture cuts off the explanatory paragraph after “Backflow is the volume that entered through,” so the full remedy or boundary-review route cannot be confirmed visually. The validation report remains raw JSON and is still difficult for a newcomer to interpret; treat that as a remaining evidence-readability issue, not proof of a blocked exercise. The screenshot evidence supports the corrected wording and visible links only, not their behavior. Other findings and scope limits from the initial review remain unchanged.

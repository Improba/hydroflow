# Independent technical follow-up

**Technical V4 verdict: APPROVE the code at b36d120.** The P2 objection raised against 44b6074 is resolved. No remaining blocking technical finding was identified in the reviewed delta.

This review covers tracked code changes from 44b6074 to b36d120, building on my independent technical review of 44b6074 against c224290. It covers the saved-cell reading, precision checks, diagnostic warnings, exclusion rendering and the related guide changes. It does not assess the newly archived reader reports, other reviewers' findings or actual usability. The coordinator should retain the exact reviewer model identity and different-model provenance with the V4 record.

The precision correction is complete in both presentation and verification. `front/src/studio/Workspace.tsx:136` now calls the existing rounded depth formatter, preserving the unrounded archive value in the data attribute. `scripts/software/studio/read-observations.mjs:158` asserts the entire visible depth, unit and time against the independently calculated peak with two decimals. The previous gap, checking only hidden numerical attributes and the visible timestamp, is closed.

The additional diagnostic treatment preserves the underlying values while qualifying their use:

- `front/src/studio/Workspace.tsx:141` labels restricted peak-map cell values as diagnostic and states that they must not be compared. Its restriction combines cell exclusion or unverified registration with incomplete run or sampled coverage. The separately displayed saved depth peak continues to withhold unsupported locations and incomplete series.
- `front/src/results/Readings.tsx:54` adds an explicit diagnostic-only warning for restricted or incomplete peak summaries while retaining the existing applicability decision and exact-value disclosure.
- `front/src/results/Charts.tsx:30` derives point-reading warnings from the sampling source and applicability, distinguishing mask edges, mask interiors, unverified locations and failed, unconverged or incomplete records. The selected sample, preview and accessible slider text carry the warning when numerical values are present.
- The completed-run label now describes execution, with access to the existing model-evidence viewer. A peak map containing only the initial frame explicitly says that no later maximum is available.
- The exclusion-raster border remains inside flagged cells. Its updated unit control checks both boundary opacity and transparency outside the exclusion.

The delta does not change archive reduction, live fixture bindings, scoring tolerances, mission thresholds or checkpoint verification. My earlier review conclusions for those components therefore remain applicable.

Validation limits: this follow-up was static source inspection only. The coordinator reports successful type checking, lint and 73 frontend tests; I did not independently rerun them. No network access, Git writes, holdout reads, other-worktree inspection, existing .work reads, CLI calculations or long tests were performed. Approval of this implementation is separate from the software-profile execution result, the public review panel, actual usage trials and any phase-gate decision.

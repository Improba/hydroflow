# Independent technical review

Decision: REJECT technical approval for 44b6074, compared with origin/main c224290, pending the P2 correction below.

Scope: code and validation implementation for PR 69. This is a fresh static review using tracked sources at the specified revisions. Guidance reviewed includes AGENTS.md, the relevant product entries, docs/plans/d2.md, conventions, decisions V4/V5 and docs/testing.md. No holdouts, other worktrees, previous reviews or existing .work material were read. Reviewer: Codex technical reviewer; the coordinator should record the exact runtime model and confirm the different-model requirement for V4.

## Finding

**P2: The new cell peak bypasses the limited-precision depth presentation.**

At `front/src/studio/Workspace.tsx:123-127`, the always-visible "Saved peak water depth" uses `number(savedPeak.peak.value)`. That formatter (`front/src/studio/grid.ts:54`) displays up to nine significant digits. Consequently a stored 1.37123456 m peak is shown as 1.37123456 m, while the named point for the same cell uses the established two-decimal presentation in `front/src/results/Readings.tsx:40` and `front/src/results/peak-depth.ts:5`. Extra stored digits are deliberately available through the existing "Exact saved peak depth" disclosure. The new primary reading presents those digits without that distinction, contrary to `docs/plans/d2.md:57-58`, which requires displayed precision to remain supported by the evidence.

Use the existing rounded depth formatter for the primary cell peak, retaining exact data attributes and an explicit disclosure if desired. Extend `scripts/software/studio/read-observations.mjs:153-158` to verify the visible depth string: its current check reads the full-precision data attribute and the visible timestamp, so an incorrectly formatted or incorrect visible depth could pass.

A small read-only Node formatter check reproduced the difference: `1.37123456` for the new formatter versus `1.37` for the existing rounded depth formatter. This was a deterministic presentation check, not a hydraulic result or browser replay.

## Other reviewed controls

- `validation/usage/live/archive.py`, `bridge_archive.py` and `records.py` verify inventories, pinned inputs, sampling, registered masks, archive identities and fresh first-study runs. The bridge expected peak is independently reduced from archived field chunks. The reviewed negative controls cover stale runs, missing chunks, common input substitution and invalid masks.
- `validation/usage/scoring/evidence.py:118-130` admits the actual failed/unconverged archive only for the quality mission, requiring the specific accepted-step exhaustion evidence. No mission tolerance or success threshold changes were found in this diff.
- `validation/usage/live/observations.mjs` brackets screenshots with stable page facts and observed HTTP transactions. Terrain recovery additionally requires the ordered rejection, correction, launch and completion observations.
- `validation/usage/runner/checkpoint.mjs` checks a scheduled prefix, immutable fixture and attempt inventories, independent rescoring, distinct sessions and single-use checkpoint claims. Reviewed unit controls exercise changed evidence, reused identities and concurrent claims.

No additional blocking technical findings were identified in these areas. Builds, CLI runs, browser runs and heavyweight tests were not executed, as requested while the software profile runs. Test source review is not a claim that those tests passed. This report does not approve actual usability, README-reader results, the usage gate or phase closure.

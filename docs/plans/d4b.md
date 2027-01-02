# D4b. 3D CFD research trial

> **Reference only.** The [current plan](README.md) replaces this document as working instructions.

| Item | Value |
|---|---|
| Phase | D4b, time-boxed 3D CFD research trial |
| Plan status | Draft |
| Date | 29 December 2026 |
| Budget | Set when the plan is finalized. Indicative time box of two weeks |
| Finalization | At phase entry by the phase lead, with independent review (section 11) |
| Sources | Design archive v1.0, implementation plan (phase order and verification without a human reviewer), science and validation analysis (2D–3D coupling, candidate 3D families and thresholds fixed before engine code), architecture analysis (sparse linear algebra and engine boundaries), and repository rules (profiles). See [conventions](conventions.md), the [guide](README.md) and [decisions T, V, X and O](decisions.md) |

> The design defines the objective, scope, entry requirements and gate evidence. Work items, proposed evidence, order and named technologies are provisional until the plan is finalized at phase entry (section 11).

## 1. Objective

Use one published laboratory case and preregistered criteria to answer a single question within the time box. Can a full 3D solver implemented from the literature reproduce a bounded configuration, such as a jet, detached nappe or under-gate flow, within the criteria set before coding? D4b remains outside the critical path. Retain failed results. A successful trial may lead to new rows `under consideration`. Label each result as research.

Recheck the [single-surface limits](adaptive-physics.md) when selecting
the impact case. A bounded 3D result does not extend an adaptive error
estimate to overturning waves or general impact loads.

## 2. Scope and exclusions

The following `docs/PRODUCT.md` row is currently `under consideration`.

| Row | Scope in D4b |
|---|---|
| F-LOC-004 | Full 3D calculation of the trial case, exposed only by the CLI and labelled as research in every result |

| Out of scope | Reason |
|---|---|
| F-LOC-005, general-purpose 3D CFD | `excluded` because the scope would exceed the project’s capacity |
| Any configuration other than the trial | A successful trial may lead to rows `under consideration`. The project owner decides whether to promote them to `planned` |
| Coupling with the 2D or layered model | No product row authorizes this. F-1D-004 for two-way coupling is `excluded` |
| Interface, 3D scene, API or MCP surface for the full 3D calculation | F-LOC-004 covers only the CLI |
| Extending the trial beyond its time box | Requires a request from the project owner |

## 3. Entry requirements

1. The [D4a](d4a.md) scientific handoff passes independent review under [T10](conventions.md#studio-last).
2. At the D4a scientific handoff the phase lead moves F-LOC-004 to `planned` for the trial only (V11).
3. Preregister the question, laboratory case, observables, criteria and time box before coding (D4b-1).
4. Finalize this plan (section 11).

## 4. Proposed work items

| Work item | Subject | Suggested agent | Proposed evidence | Scope |
|---|---|---|---|---|
| D4b-1 | Preregister the question, published laboratory case, open-licensed files with manifest hashes, observables, pass and fail criteria, time box and a negative control per criterion | Verification (Fable for design, Opus for writing), with independent review of criteria | Preregistration commit precedes trial code. Each negative control fails | F-LOC-004 |
| D4b-2 | Write a research model specification and select the family. Compare Eulerian volume of fluid with projection, the reference family for these configurations, with smoothed particle hydrodynamics, including its limitations for steady flow and inlet and outlet conditions. Choose turbulence treatment, reuse D4a sparse linear algebra for the pressure solver and size the case for the reference machine | Science (Fable) and architecture (Fable). The independent reviewer writes the residual check | Short architecture decision with independent review and programmatic residual check | technical |
| D4b-3 | Qualify open third-party software on an author-published case, then execute it on the trial case in a pinned image. Candidates are OpenFOAM for volume of fluid and DualSPHysics for particles | Execution (Sonnet), with source kept from the engine agent | Reproduced author case and reference outputs with hashes | technical |
| D4b-4 | Implement from the literature in a separate crate following the `-solver3d` roadmap in `docs/architecture/overview.md`. Enable only on request, expose a CLI command and include research status in the manifest and every output | Development (Opus), with independent approval before each merge | The trial runs end to end through the CLI. A test checks research status on every output | F-LOC-004 |
| D4b-5 | Run the trial, compare measurements and third-party results, and judge against preregistered criteria | Execution (Sonnet). Verdict by the lead (Fable), independently reviewed | Retain the research report under `validation/reports/gates/d4b/` whatever the outcome | F-LOC-004 |

## 5. Required checks

| Profile | Role in D4b |
|---|---|
| `smoke` in CI | Must pass for each PR to protect the existing models |
| `rapide` | Rerun if shared code changes, such as the linear solver |
| `standard` | Rerun before the gate to check 2D, the layered model and any integrated 1D behaviour |
| `logiciel` | End-to-end test of the CLI command and research labelling |
| `etendu` | The research trial, including laboratory case and third-party runs |

D4b delivers no screens, so `usage` is optional.

## 6. Gate evidence

1. Git history shows that preregistration preceded trial code.
2. Compare with published laboratory measurements from files with recorded licences and hashes. Apply the preregistered criteria unchanged.
3. Retain the result and its research status regardless of outcome.
4. Meet the four conditions in section 3 of [conventions.md](conventions.md) and have three readers read `README.md` without prior context.

If the trial fails, the gate can still pass with a qualified closeout. Retain the failure as evidence and return F-LOC-004 to `under consideration`. A successful trial moves F-LOC-004 to `delivered` for the CLI with research status. Further work may open rows `under consideration`.

## 7. Documentation delivered

Add a labelled research specification in `docs/science/models/`, verdict and limits in `docs/science/limits.md`, the laboratory case in `docs/data/sources.md`, the model family decision in `docs/architecture/adr/` and a command guide in `docs/guides/` with explicit research status.

## 8. Defaults used

T2 (no human scientific reviewer), V2 (time box), V3 (no spending), V4 (independent review), V5 (reference machine), V11 (promotion to `planned`) and V13 (time-boxed D4b research trial). Apply the interim defaults for X1, X5 and X7.

## 9. Phase-specific risks

Overall risk is very high.

| Risk | Mitigation |
|---|---|
| 3D CFD absorbs project capacity | Limit the trial to one question and one time box off the critical path. Extension requires a request from the project owner |
| The pressure solver and turbulence model fail to converge within the time box | Retain the failure and document it in the limitations |
| The case exceeds the reference machine’s capacity (indicative scale 10⁶ to 10⁸ cells) | Size the case at phase entry using the machine available. V3 and X7 exclude paid machines |
| A research result is used as a qualified result | Test explicit research labelling on every output and state the evidence behind each result |
| Copyleft comparison software | Run in a pinned image and keep its source and files out of the repository. Avoid linking it (X1) |
| Criteria are adjusted to make the trial pass | Version and independently review the preregistration before coding. Keep criterion changes out of a PR that passes them |

## 10. Grounds for changing the order

| Event | Effect |
|---|---|
| A project-owner decision | The owner can advance, postpone, abandon or extend the trial |
| The trial fails | Other phases proceed on their existing schedule |
| The trial succeeds | Propose rows `under consideration` in closeout. The owner decides any promotion to `planned` |

## 11. Plan finalization

At phase entry the lead defines the work items per section 5.2 of [conventions.md](conventions.md), sets the time box, selects one of the three F-LOC-004 configurations, and chooses the laboratory case and comparison code. The independent reviewer reviews the plan before the first work item. The lead revisits section 10 and records the conclusion at the top.

## 12. End-of-phase cleanup

Run `scripts/clean.sh phase`. In addition to common cleanup, remove third-party containers and images that no longer serve as references, along with 3D fields and intermediate meshes outside retained evidence. Keep the research report, preregistration and reference outputs. Record the outcome in the closeout.

## 13. Closeout

The phase lead completes this section when the gate passes, per section 5.6 of [conventions.md](conventions.md).

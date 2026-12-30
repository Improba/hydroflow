# D4a. Local non-hydrostatic model

> **Reference only.** The [current plan](README.md) replaces this document as working instructions.

| Item | Value |
|---|---|
| Phase | D4a, local layered non-hydrostatic model |
| Plan status | Draft |
| Date | 29 December 2026 |
| Budget | Set when the plan is finalized. Indicative duration of four weeks |
| Finalization | At phase entry by the phase lead, with independent review (section 11) |
| Sources | Design archive v1.0, implementation plan (phase order and verification without a human reviewer), science and validation analysis (2D-to-local coupling, model families and measured cases), architecture analysis (sparse linear algebra, VTK and local rendering), and repository rules (profiles and usage tests). See [conventions](conventions.md), the [guide](README.md) and [decisions T, V, X and O](decisions.md) |

> The design defines the objective, scope, entry requirements and gate evidence. Work items, proposed evidence, order and named technologies are provisional until the plan is finalized at phase entry (section 11).

## 1. Objective

Extend the 2D model with a layered local model for non-hydrostatic flow, such as a broad-crested weir, undular hydraulic jump or moderate curvature. The model introduces a linear system at every time step and follows the [D6](d6.md) technical handoff. The primary evidence comes from published laboratory measurements and independently executed third-party software. The engine agent works from publications and has no access to the third-party source.

Before D4a-1, review [U1 to U5](adaptive-physics.md) and the D6 decision.
Record whether a shared-state hierarchy can proceed, must be restricted to a
separate local study or needs further research. A separate local study alone
cannot deliver F-ADP-001.

## 2. Scope and exclusions

The following `docs/PRODUCT.md` rows are currently `under consideration`.

| Row | Scope in D4a |
|---|---|
| F-LOC-001 | Layered model on all four surfaces, with model specification and limitations |
| F-LOC-002 | Basic 3D scene of a local study without georeferencing, with free surface, sections and probes |
| F-LOC-003 | One-way transfer from a 2D simulation to a local study |

| Out of scope | Reason |
|---|---|
| F-LOC-004, full 3D calculation of a bounded case | Phase [D4b](d4b.md), a time-boxed research trial |
| F-LOC-005, general-purpose 3D CFD | `excluded` |
| F-1D-004, two-way coupling | `excluded`. The 2D model supplies the local study in one direction |
| F-2D-005, hydraulic structure laws within the 2D model | Under consideration for D5 in the product catalogue. The local model is a separate calculation |
| Spillway jets, detached nappes and intake vortices | Outside the domain of a single-valued free-surface model. Addressed by [D4b](d4b.md) |

## 3. Entry requirements

[Studio is last](conventions.md#studio-last) under T10. Proceed with bounded research and eligible model work only after the scientific handoff.
Defer screens, usage missions and their gate checks to final integration.
Freeze the relevant usage protocol before implementing any screen.

1. The [D6](d6.md) technical handoff passes independent review under [T10](conventions.md#studio-last). The integrated alpha gate remains due.
2. At the D6 technical review, the phase lead moves F-LOC-001, F-LOC-002 and F-LOC-003 to `planned` because they are in scope here (V11).
3. Freeze the corpus and thresholds before the first engine code (D4a-3).
4. Bounded trials select the model family and sparse linear algebra library. Record each choice in an architecture decision (D4a-1 and D4a-2).
5. Finalize this plan (section 11).

## 4. Proposed work items

| Work item | Subject | Suggested agent | Proposed evidence | Scope |
|---|---|---|---|---|
| D4a-1 | Two-day trial comparing depth-averaged and multilayer non-hydrostatic models, starting from the [R0](archive/r0.md) local-model roadmap in `docs/science/local-models.md`. Specify the equations, pressure boundary conditions, wetting and drying, and validity domain | Science (Fable). Independent reviewer writes the residual check from the papers | Short architecture decision with independent review. Programmatic residual check and negative control | technical |
| D4a-2 | Two-day sparse linear algebra trial using an actual pressure system from the chosen model. Evaluate pure Rust libraries to preserve the engine boundary from native dependencies. Define the boundary of the new local-model crate | Architecture (Fable for selection, Opus for implementation) | Architecture decision with solve time, residual and matching results across thread counts. Boundary check passes | technical |
| D4a-3 | Freeze corpus and thresholds for hydraulic jumps over obstacles and weirs using two public laboratory datasets and any other published datasets the selected family requires. Record open licences and hashes in the manifest, specify mandatory layered-model cases and qualify open third-party code on an author-published case | Verification (Fable for design, Opus for writing), execution (Sonnet) for third-party code, and independent review of thresholds | Case commit marked `ready` precedes the first engine commit. Third-party code reproduces the authors’ case. Each negative control fails | F-LOC-001 |
| D4a-4 | Write the layered solver from the papers using the same horizontal mesh and wetting and drying treatment as the 2D solver | Development (Opus), with independent reviewer approval before each merge | Mandatory cases pass and the 2D `standard` profile stays unchanged | F-LOC-001 |
| D4a-5 | Feed a local study from a 2D simulation in one direction, with a transfer balance. Measure the effect of the chosen vertical profile reconstruction from depth-averaged values | Development (Opus) and science (Fable) for reconstruction | Transfer balance closes. The report quantifies sensitivity to reconstruction | F-LOC-003 |
| D4a-6 | Two-day rendering trial comparing the R0 choice (O3) with VTK.js. Design mockups and usage missions before screen implementation. Expose the local model through the study file, CLI, API and MCP | Architecture (Fable), product and interface (Opus), and development (Opus) | Scene architecture decision, matching CLI/API/MCP hashes and `usage` report | F-LOC-001, F-LOC-002, F-LOC-003 |
| D4a-7 | Validate the local model against measured cases and executed third-party code. Document limitations | Execution (Sonnet) and science (Fable) for limitations | `etendu` report retains each case result, including failures | F-LOC-001 |

### Conditional adaptive implementation

F-ADP-001 remains under consideration. Only promote it at the D6 technical review under V11
with independent evidence from [U2 to U5](adaptive-physics.md). If promoted,
add separate work items during finalization for the common-state engine,
its physical and error checks, engineer-approved proposals, replay and usage
tests. Freeze their cases before coding. The one-way study in D4a-5 stays
a comparator. If the evidence is insufficient, record the failed condition
and continue the independently justified local scope.

## 5. Required checks

| Profile | Role in D4a |
|---|---|
| `smoke` in CI | Include short mandatory layered-model cases and keep the 2D checks passing |
| `rapide` | Run before pushing changes to the local model or its linear solver |
| `standard` | Rerun daily when the engine changes to verify 2D and any integrated 1D behaviour |
| `logiciel` | Compare CLI, API and MCP for a local study and test the scene in a browser |
| `usage` | Required for the local scene, sections and probes. Write missions and thresholds before screen code as specified in `docs/testing.md` |
| `etendu` | Run laboratory benchmarks and third-party software before the gate |

## 6. Gate evidence

1. Git history shows the corpus and thresholds were frozen before the first engine code.
2. Compare the model against published measurements from open-licensed files with recorded hashes. Use data files for the comparison. Retain all preregistered case results and explain failures in the limitations.
3. Qualify third-party software on an author-published case and execute it on the same cases without exposing the source to the engine agent.
4. Rerun the mandatory layered-model cases successfully from a clean clone.
5. Meet the four conditions in section 3 of [conventions.md](conventions.md) and have three readers read `README.md` without prior context.

## 7. Documentation delivered

Add the layered-model specification in `docs/science/models/`, limitations in `docs/science/limits.md`, the regenerated matrix in `docs/science/validation.md`, laboratory datasets in `docs/data/sources.md`, model-family, sparse-algebra and scene decisions in `docs/architecture/adr/`, the local study schema in `docs/contracts/`, mockups in `docs/design/` and a local study guide in `docs/guides/`.

## 8. Defaults used

T2 (no human scientific reviewer), V2 (phase budget), V3 (no spending), V4 (independent review), V5 (reference machine), V9 (validation before merges), V11 (promotion to `planned`), V13 (order after the first demonstrator) and O3 (scene trial). Apply the interim defaults for X1, X5 and X12.

## 9. Phase-specific risks

Overall risk is moderate to high.

| Risk | Mitigation |
|---|---|
| The per-step linear solve produces different results across thread counts | Include determinism in D4a-2 and test exact reproducibility as for 2D |
| Rust sparse linear algebra libraries are still at version 0.x | Compare candidates on a representative system in a time-boxed trial. At the deadline, take the simplest choice |
| Runtime exceeds the CI budget | Keep short cases in `smoke` and benchmarks in `etendu` |
| Third-party candidates use copyleft licences | Execute in pinned images. Keep their source and files outside the repository and avoid linking them (X1) |
| Measurement datasets take too long to download | Keep the corpus out of Git and record URLs, licences and hashes. CI runs without downloads |
| Inlet profile reconstruction biases the local study | Measure the effect and document it in the limitations (D4a-5) |
| Rust VTK support is limited | If a 3D exchange format is needed, the architecture agent chooses an in-house VTK XML writer |

## 10. Grounds for changing the order

| Event | Effect |
|---|---|
| The project owner or real user confirms that hydraulic structures are a priority | Move D4a ahead of [D3](d3.md) |
| Agents cannot use the reference GPU | Move [D5](archive/d5.md) after D4a |
| D4a closes with unresolved requirements | Leave unproven rows `under consideration`. The [D4b](d4b.md) prerequisite still applies |

## 11. Plan finalization

At phase entry the lead defines work items per section 5.2 of [conventions.md](conventions.md), sets the phase budget, lists laboratory datasets, chooses an open comparison code from SWASH, NHWAVE and Basilisk, names the local-model crate and assigns cases to `smoke`, `standard` and `etendu`. Record the model family, sparse algebra and scene trials as open points in [decisions.md](decisions.md), linking to their architecture decisions. The independent reviewer reviews the plan before the first work item. The lead also revisits section 10 and records the conclusion at the top.

## 12. End-of-phase cleanup

Run `scripts/clean.sh phase`. In addition to common cleanup, remove the three trial prototypes, third-party containers, images no longer used as references and large field outputs outside retained evidence. Keep the measurement corpus in the cache described by its manifest. Record the outcome in the closeout.

## 13. Closeout

The phase lead completes this section when the gate passes, per section 5.6 of [conventions.md](conventions.md).

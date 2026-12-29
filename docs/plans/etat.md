# Progress tracker

Read this first when [resuming work](lancement.md). Update each row in the corresponding PR.
Under [section 11 of the conventions](conventions.md), the states are `pending` before a
branch or PR exists, `in progress` for a draft or open PR, `complete` after merge and
`deferred` when a PR is closed with a reason. State explicitly if the work was abandoned.

## Current phase

R0 is active. The [scientific gate](r0.md#13-closeout) is open. S0 closed in
[PR 2](https://github.com/Improba/hydroflow/pull/2). See its [evidence](archive/s0.md#12-closeout).
[PR 13](https://github.com/Improba/hydroflow/pull/13) integrated the initial studies,
including PRs 5 and 9 through 12. The plans and follow-ups in PRs 14 through 19
are also on main. Completed studies may have negative results or limited scope.
D0 requires a separate gate decision.

## R0 consolidation

See the [plan](r0.md), [technical trials](r0-essais.md) and [product work](r0-produit.md).

| ID | Work item | Wave | Status | PR or branch | Evidence and outstanding work |
|---|---|---|---|---|---|
| R-C1 | Data access and real terrain | 1 | complete | [6](https://github.com/Improba/hydroflow/pull/6) | [Reyran report](../../validation/reports/gates/r0/terrain-reyran.json) |
| V | Disposable vertical slice | 1 | complete | [12](https://github.com/Improba/hydroflow/pull/12) | [Proposal](../architecture/adr/fil-vertical.md) |
| R-A1 | 2D scheme and reference prototype | 1 | complete | [9](https://github.com/Improba/hydroflow/pull/9) | [Decision 0010](../architecture/adr/0010-schema-2d.md), boundary and dry-step fixes tested, [equations accepted for D1 trials](../../validation/reports/gates/r0/scheme-review/README.md) |
| R-A2 | Model specifications, limits and path to 3D | 1 and 2 | complete | [9](https://github.com/Improba/hydroflow/pull/9) | [Limits](../science/limits.md) and [unified physics and waves](../science/precision-adaptable.md), [column reduction](../../validation/reports/gates/r0/column-limit/README.md), dispersion and reflection experiments |
| R-A2 | Test layer changes and wave propagation in time | Follow-up | complete | [15](https://github.com/Improba/hydroflow/pull/15) | [Layer transfer](../../validation/reports/gates/r0/layer-transfer/README.md) and [time-dependent wave test](../../validation/reports/gates/r0/wave-switch/README.md). Local losses and temporal artifacts measured. Spatial transitions open |
| R-B1 | Validation tools and protocol | 1 | complete | [9](https://github.com/Improba/hydroflow/pull/9) | [Protocol](../science/protocol.md), provenance and minimum successive slopes, [tooling approved](../../validation/reports/gates/r0/tooling-review/README.md) |
| E0 | GazFlow reuse and interface framework | 1 | complete | [12](https://github.com/Improba/hydroflow/pull/12) | [Proposal](../architecture/adr/cadre-interface.md) |
| E2 | Raster reading | 1 | complete | [12](https://github.com/Improba/hydroflow/pull/12) | [Proposal](../architecture/adr/lecture-rasters.md) |
| E3 | Field format | 1 | complete | [12](https://github.com/Improba/hydroflow/pull/12) | [Proposal](../architecture/adr/format-champs.md) |
| E4 | Contract pipeline | 1 | complete | [12](https://github.com/Improba/hydroflow/pull/12) | [Proposal](../architecture/adr/chaine-contrats.md) |
| E7 | Representative CI run | 1 | complete | [10](https://github.com/Improba/hydroflow/pull/10) | [Measurements](../../validation/reports/gates/r0/e7-ci.json) |
| R-D1 | Product, workflows and screen structure | 1 | complete | [5](https://github.com/Improba/hydroflow/pull/5) | [Screen walkthrough](../design/mockups/README.md) |
| R-B3 | Independent reference solver | 1 and 2 | complete | [9](https://github.com/Improba/hydroflow/pull/9) | [Decision 0011](../architecture/adr/0011-code-tiers-oracle.md), SERGHEI unqualified, TELEMAC qualified on three controls, [matched spacing on A05 and A06](../../validation/reports/gates/r0/equal-grid/README.md), different control volumes |
| R-B2 | Corpus, references and thresholds | 2 | in progress | [9](https://github.com/Improba/hydroflow/pull/9) and wave 2 | [Rejected thresholds](../../validation/reports/gates/r0/seuils/README.md) and [counterexamples](../../validation/reports/gates/r0/threshold-review/README.md), 28 drafts including [seven complete candidate sets](../../validation/reports/gates/r0/readiness/README.md), no threshold frozen |
| R-B2 | Add the missing controls and challenge convergence claims | Follow-up | complete | [16](https://github.com/Improba/hydroflow/pull/16) | [A12 bounds](../../validation/reports/gates/r0/order-certificate/README.md), [L07 and L08](../../validation/reports/gates/r0/reproducibility/README.md), [obstacle](../../validation/reports/gates/r0/isolated-building/README.md), [vortex](../../validation/reports/gates/r0/manufactured/README.md). Drafts only |
| R-B2 | Register separate measured references and protect the offline cache | Follow-up | complete | [17](https://github.com/Improba/hydroflow/pull/17) | [Two Córdoba datasets](../data/sources.md), registered and checked against the main manifest. Measurement qualification pending |
| R-C2 | Candidate sites | 2 | complete | [11](https://github.com/Improba/hydroflow/pull/11) | [Site comparison and reports](../data/sites.md) |
| E1 | Renderer | 2 | complete | [13](https://github.com/Improba/hydroflow/pull/13) | [Renderer trial](../architecture/adr/renderer.md) |
| E5 | Binary portability | 2 | complete | [13](https://github.com/Improba/hydroflow/pull/13) | [Linux trial](../architecture/adr/static-binary.md) |
| E6 | Chart library | 2 | complete | [13](https://github.com/Improba/hydroflow/pull/13) | [Chart trial](../architecture/adr/charts.md) |
| R-D2 | Personas, usability tasks and full README | 1 and 2 | complete | [13](https://github.com/Improba/hydroflow/pull/13) | [Tasks](../../validation/usage/README.md) and [reading test](../../validation/reports/gates/r0/usage/readers.json), V4, repeat review when another provider is available |
| R-D3 | Detailed interactive mockups and review | 2 | complete | [13](https://github.com/Improba/hydroflow/pull/13) | [Plan and Relief on the Reyran](../../validation/reports/gates/r0/field/README.md), [review](../../validation/reports/gates/r0/usage/README.md) and [probe correction](../../validation/reports/gates/r0/probe-review/README.md), bridge finding closed, real masks required for D2 |
| R-D2 | Review the public mission fixtures and boundaries | Follow-up | complete | [18](https://github.com/Improba/hydroflow/pull/18) | [Independent audit](../../validation/reports/gates/r0/usage-audit/README.md). [Fixture controls](../../validation/reports/gates/r0/fixture-controls/README.md). Live D2 study checks outstanding |
| R-SYN | Decision record and plan refinement | Synthesis | complete | [14](https://github.com/Improba/hydroflow/pull/14) | [Decisions and evidence gaps](r0.md#13-closeout). Gate open |
| R-B2 | Test conditional orders and verify measurement coverage | Follow-up | complete | [19](https://github.com/Improba/hydroflow/pull/19) | [Follow-up reports](../../validation/reports/gates/r0/README.md#follow-up-evidence). Limited to the recorded configurations |
| R-B2 | Register Liège and VAMONOS, test ten-period references | Follow-up | in progress | `feat/measurement-inputs` | [Source registration](../data/sources.md), [ten-period replay](../../validation/reports/gates/r0/ten-periods/README.md). Qualification remains open |

## Later phases

The coordinator adds the work items for each phase when refining its plan at entry.

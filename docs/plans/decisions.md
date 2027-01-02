# Decisions, defaults, and open questions

> **Reference only, except the reserved decisions (X) in section 3, which remain in force.** See the [current plan](README.md).

> Status as of 30 December 2026. Plans refer to the T, V, X, and O identifiers in this companion to the [roadmap](README.md).
> The [conventions](conventions.md), section 5.4, propose roles and models. The project owner chooses which agents to launch.
> Agents can proceed using these defaults. If the project owner changes a default, the coordinator records the change in a PR and applies it from the next work item.
> When a trial settles a choice, record it in an architecture decision in `docs/architecture/adr/` and link it from the corresponding O row.

## 1. Decisions in force (T)

| ID | Decision | Where it applies |
|---|---|---|
| T1 | Agents perform all development reviews, tests, and approvals, including usability tests | Programs and agents in separate roles check the gates ([conventions](conventions.md), section 3) |
| T2 | Scientific review is performed without a human reviewer | Four verification methods and three safeguards ([R0 plan](archive/r0.md), section 5) |
| T3 | Every phase has an implementation plan in `docs/plans/` | This directory |
| T4 | The product reference lives in `docs/PRODUCT.md` | Copied in S0. The repository copy is authoritative |
| T5 | Clean up the workspace regularly | [Conventions](conventions.md), section 6 |
| T6 | Agents produce and review mockups. The project owner can participate while work continues | [R0 product plan](archive/r0-produit.md) |
| T7 | English is the default language of the repository, including its documentation and README. The project owner may communicate in French | Revised in R0 (see V1) |
| T8 | The 500-line limit is enforced for code, tests, and scripts, and advisory for documents | Check delivered in S0 |
| T9 | Put [unified physics](adaptive-physics.md) on the roadmap now. Begin with mathematical feasibility alongside D2 | Owner direction on 30 December 2026 to plan the path. The coordinator chose an immediate technical trial and a conditional D4a target. V11 still governs implementation and V13 still governs phase order |
| T10 | Put all remaining Studio work last. Start D5 with the existing engine and examples. Keep unified physics research active | Owner direction on 30 December 2026. Preserve outstanding UI checks for final integration and keep the demonstrator and alpha gates open until they actually pass |
| T11 | Establish scientific feasibility first. Budget agent work, use targeted checks during development and reserve full local runs for milestones. Keep independent gate evidence. | Owner direction on 30 December 2026. See [working method](conventions.md#feasibility-and-cost-before-implementation) and [check selection](../testing.md#checks-on-every-change) |

The project owner starts plan execution.

## 2. Current defaults (V)

| ID | Topic | Default | Rationale | Cost of a late change |
|---|---|---|---|---|
| V1 | Repository language | Use English for documentation, including the README, comments, commit messages, user-facing messages, code identifiers, commands, fields, and schemas. Maintain one version of each document. The project owner may communicate in French | A common repository language follows the conventions of the project's tools and libraries | High after D0 |
| V2 | Time boxes | S0 has one day. R0 has two one-week waves and three days for synthesis. The respective plans set caps for subsequent phases | Give research phases an end date | None |
| V3 | Spending | No new spending on machines, services, or certificates. The coordinator flags approaching CI minute limits and reduces triggers to stay within the allowance | Spending commits the company (X7) | None |
| V4 | Independent agent review | Owner decision, 29 December 2026. Use a fresh context and a different model. One AI provider is sufficient for all roles. See [review rules](conventions.md#54-roles-and-models) | Isolate the critic from the author's conversation and record reproducible checks | Low |
| V5 | Reference machine | Project owner's workstation with 22 threads, 62 GB, and an NVIDIA RTX 4070 Laptop GPU. Run one long validation at a time at low priority. Windows responsiveness remains unmeasured because there is no Windows machine | This is the machine accessible to agents | Low. Read measurements as trends |
| V6 | GitHub identity for agents | Use the identity already configured on the machine. Record the independent reviewer's approval in the PR as text | The project owner decides whether to create an account or app (X10) | Low |
| V7 | Design archive | Keep it on the reference machine, outside the repository. Copy what agents need into the repository with personal and prospect names removed | It contains prospecting material. Uploading it is reserved to the project owner (X11) | None. The lack of off-machine backup is an accepted risk |
| V8 | First demonstrator | Model a dam-break wave and downstream inundation on present-day Reyran valley terrain, with open data and an explicit exercise label. Fall back to a river flood if the data workstream finds the site unsuitable | Relevant to dam safety. Missing bathymetry matters less in a dry valley | Medium before D2, high afterwards |
| V9 | Merge validation gate | Run `smoke` in CI for every PR. Run `standard` (45 minutes) once a day on the reference machine when the engine changes | Two levels of verification without a 45-minute gate on every PR | Low |
| V10 | Cold-cache CI | Document the exception and cache-warming workflow, based on E7 | No cost. The two other options require spending or an always-on machine | Low |
| V11 | Moving a feature to `planned` | The `planned` entries copied in S0 through D2 are in force. Under T10 use the reviewed D5 branch decision and the reviewed technical handoffs for the next non-UI scope. Keep screen gates outstanding. Record new agent ideas as `under consideration` in the closeout. Only the project owner can set `excluded` | Control scope while work proceeds | Low |
| V12 | D0 start | After the R0 gate | R0 closes when the evidence is ready. Starting D0 earlier saves little and risks having to revise contracts | None |
| V13 | Order under T10 | D5, then D3 and non-UI D6 in parallel. D4a follows the scientific review at D6. D4b follows the D4a scientific review. Finish [Studio last](conventions.md#studio-last) | Use existing examples without declaring a demonstrator. All screen gates remain due | Recheck shared paths at integration |
| V14 | Mesh after D1 | Keep a uniform reference grid. Test a fixed nested zoom at D3 entry or earlier if the demonstrator proves infeasible. Promote only on measured benefit | Simplicity, determinism, and GPU portability | High |
| V15 | Formal proof (Lean) | No trial has begun. Mandatory cases cover positivity. A bounded three-day trial remains available on request | Positivity is covered by mandatory cases | None |
| V16 | Compute cluster | Verify C1 on local, containerised Slurm. Record the real cluster trial as outstanding | Requesting access commits the company (X8) | Low |
| V17 | Installer signing | Ship unsigned installers and document that limitation | A certificate incurs a cost and requires action on behalf of the company (X7) | Low |
| V18 | Scene terrain and imagery | Use open sources or study data. No dependency on a paid service, including Cesium ion | Spending is reserved (X7) | Medium if CesiumJS is selected |

## 3. Decisions reserved to the project owner (X)

These decisions commit the company externally. Agents proceed using the interim rules below.

| ID | Decision | Interim approach | What depends on it |
|---|---|---|---|
| X1 | Product licence | The repository grants no use licence. Keep out third-party copyleft files (TELEMAC cases use GPL v3 and SWASHES uses CeCILL-V2). Use permissively licensed dependencies only, checked by the `hygiene` job | Any distribution |
| X2 | Private or public repository | Settled by the owner: the repository is public. No licence follows from it (X1) | CI budgets measured in E7 while the repository was private |
| X3 | Public name | HydroFlow is a working name already used in the Rust ecosystem and similar to existing names in the field. Keep identifiers neutral and avoid publishing under the working name | Trademark search before any external demonstration |
| X4 | Industry contact or external demonstration | Prepare the demonstrator and its evidence | No phase |
| X5 | Publication of results or figures outside the company | Reports disclose that agents performed verification and usability tests and document the methods | Communications and solver documentation |
| X6 | Alpha release to a real user | D6 produces an installable alpha tested by agents | First user feedback, to become new cases and usability tasks |
| X7 | New expenditure on paid CI hardware, Cesium ion, a signing certificate, or a Windows machine | V3, V10, V17, and V18 apply | Windows responsiveness measurements and signed installers |
| X8 | Request for cluster access | Apply V16 | Trial on a real cluster |
| X9 | Legal opinion on ownership of agent-written code and the clean-room rule | The clean-room rule applies from the first commit | Required before distribution |
| X10 | Separate GitHub account or app for agents | Apply V6 | Enforcing independent reviewer approval through GitHub |
| X11 | Upload of the design archive to a private online repository | Apply V7 | Off-machine backup |
| X12 | Customer data provided to agents | Use openly licensed public data only | Studies on real structures |

## 4. Open questions (O)

Agents resolve these questions through trials or measurements, and record each in a short architecture decision checked by the independent reviewer. The phase closeout informs the project owner, who can revisit the decision.

| ID | Question | Decision-maker and timing | Evidence | Work item |
|---|---|---|---|---|
| O1 | 2D numerical scheme | Science workstream and independent reviewer, R0 gate | [First-order hydrostatic limit](../architecture/adr/0010-schema-2d.md), [review](../../validation/reports/gates/r0/scheme-review/README.md) | R-A1 in the [R0 plan](archive/r0.md) |
| O2 | Demonstrator site | Synthesis agent, R0 gate | [Reyran exercise](../architecture/adr/0012-demonstrator.md) | R-C2 and R-SYN in the [R0 plan](archive/r0.md) |
| O3 | Rendering engine | Owner direction after D0 | [Giro3D for Plan and optional Relief](../architecture/adr/renderer.md), [uPlot](../architecture/adr/charts.md). Windows unmeasured | [Giro3D trial](../../validation/reports/gates/d1/giro3d/README.md) following E1 in the [R0 trials](archive/r0-essais.md) |
| O4 | UI framework | Owner decision after D0 | [React, TypeScript and Vite](../architecture/adr/cadre-interface.md) | E0 in the [R0 trials](archive/r0-essais.md) |
| O5 | Field format, contracts, raster reading | Architecture agent, R0 wave 1 | [GeoTIFF](../architecture/adr/lecture-rasters.md), [Zarr v3](../architecture/adr/format-champs.md), [contracts](../architecture/adr/chaine-contrats.md) | [R0 trials](archive/r0-essais.md) |
| O6 | CI budgets and cap on the cold-cache exception | Architecture agent, R0 wave 1 | E7 trial | Decided in [CI budgets](../architecture/adr/budgets-ci.md) |
| O7 | Third-party reference code and licence | Validation workstream, R0 wave 2 | [TELEMAC qualification](../architecture/adr/0011-code-tiers-oracle.md) within its tested scope | R-B3 in the [R0 plan](archive/r0.md) |
| O8 | Second-order solver | Coordinator, third stage of D1 | [Keep first order](../architecture/adr/0014-second-order.md) | D1-10 in the [D1 plan](archive/d1.md) |
| O9 | GPU strategy, library and single precision | Architecture agent, start of D5 | [CUDA binary64 candidate](../architecture/adr/device-transport.md) | [Bounded transport trial](../../validation/reports/gates/d5/transport.md) |
| O10 | Workload and pace from D0 to D2 | Coordinator, R0 gate | [Workload and calendar caps](../architecture/adr/0013-workload.md) | R-SYN in the [R0 plan](archive/r0.md) |

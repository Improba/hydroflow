# Implementation guide

> Status as of 29 December 2026. This roadmap gives the phase sequence and shared rules. Each phase has a detailed plan.
> The [conventions](conventions.md) are authoritative and use the same numbering for sections 3 to 9. See [launch instructions](lancement.md) to start or resume agents and the [progress tracker](etat.md) for current work.
> Plans define what to do, in what order, and with what evidence. The project owner chooses agents and how to launch them at each launch.
> `docs/PRODUCT.md` governs product scope and takes precedence over architecture decisions in `docs/architecture/adr/`, which take precedence over phase plans.
> This guide draws on version 1.0 of the design archive dated 29 December 2026, kept outside the repository. Decisions depending on R0 remain open here, with a specific decision point. Design defaults are provisional.

## 1. Roadmap at a glance

```text
S0  Repository foundations   Rules, product reference, checks, cleanup
         |
R0  Consolidation            Wave 1. Disposable vertical slice, science, data access,
    (two waves)                       tooling trials, initial mockups
                             Wave 2. Corpus and thresholds, visualisation trial, sites, mockups
                             Synthesis. Decision record
         |  == R0 gate. Decide open questions ==
         |
D0  Foundations              Contracts, run record, CLI, API, local MCP, dummy case
D1  2D solver                Core verified case by case
D2  Studio and first study   Real terrain, interface, variant comparison
         |  == First demonstrator. End-to-end workflow tested by agents ==
C1  Campaigns                After D1, alongside D2
         |
    Default order after the first demonstrator (V13)
D5  Scaling  ->  D3  1D and nesting  ->  D6  Integrated alpha
D4a Non-hydrostatic model (after D6)     D4b Bounded 3D CFD research trial (after D4a)
```

**Product goals.** Section 1.5 of `docs/PRODUCT.md` targets a simulation of a real valley at terrain data resolution, on the user's own machine, at the speed of the best published codes, with reproducible evidence. To prioritise speed, on 29 December 2026 the project owner put GPU work (D5) ahead of 1D (D3) after the first demonstrator (V13). Later phases are finalised at their start.

| Plans | Status | Detail | Finalisation |
|---|---|---|---|
| [S0](archive/s0.md) | `closed` | Phase closed on 29 December 2026 with Closeout complete | Already closed |
| [R0](r0.md), [R0 trials](r0-essais.md), [R0 product](r0-produit.md) | `active` | Work items in progress since 29 December 2026 | Already active |
| [D0](d0.md), [D1](d1.md), [D2](d2.md) | `ready, to be finalised at the R0 gate` | Detailed work items based on design defaults, with open parameters identified | R0 synthesis agent at the gate, checked by the independent reviewer |
| [C1](c1.md), [D3](d3.md), [D5](d5.md), [D6](d6.md), [D4a](d4a.md), [D4b](d4b.md) | `outline` | Goal, scope, entry, gate, candidate work items, and risks. Details remain open | Coordinator at phase start, checked by the independent reviewer |

The [decisions](decisions.md) record decisions (T), defaults (V), decisions reserved to the project owner (X), and questions for trials (O). Closed plans move into `archive/`.

S0 has one day, R0 has two one-week waves followed by three days for synthesis, and each technical trial has two days (V2). A phase closes as soon as its evidence is ready. The coordinator sets time caps and workloads for D0 to D2 at the R0 gate based on measured throughput (O10), then at the start of each later phase.

## 2. Phase by phase

### S0. Repository foundations ([closed plan](archive/s0.md))

| | |
|---|---|
| Goal | Establish repository rules before development |
| Work | Check GitHub API access, second model provider, Docker, and permissions. Add `README.md`, `AGENTS.md`, checks for the existing `docs/PRODUCT.md`, the documentation index, `docs/testing.md`, file length, link and index checks, the `hygiene` CI job, `scripts/clean.sh`, and the project label |
| Entry | The project owner starts execution after setting session permissions. The first commit contains the product reference and plans. S0 runs where the design archive is stored |
| Gate | A 501-line code file and a broken `docs/` link each fail CI. `scripts/clean.sh` previews removals and leaves unlabelled resources in place. Record second provider availability |
| Open | None |

### R0. Consolidation ([plan](r0.md), [trials](r0-essais.md), [product](r0-produit.md))

| | |
|---|---|
| Goal | Set scope, support decisions with trials, prepare the validation corpus and thresholds, and review mockups. Use disposable prototypes outside the repository for this phase |
| Work | A disposable vertical slice measures actual 2D core throughput. Confirm the 2D scheme and prepare model sheets and limits. Assemble validation cases and references, freeze thresholds before implementing the engine, and select third-party reference code. Confirm data access and quantify candidate sites. Run eight bounded technical trials. Deliver the workflow, mockups, usability tasks, and full `README.md`. Synthesis resolves open questions |
| Entry | S0 closed |
| Gate | Vertical slice measurements, sourced claims, twelve CI checks and one local checklist ready, frozen thresholds, quantified sources and sites, an architecture decision per trial, reviewed mockups with no blocking findings, and `README.md` read by agents unfamiliar with the project. Finalise D0 to D2 plans |
| Open | Resolve O1 to O7 and O10 from [decisions](decisions.md). At the deadline, use the evidence available and the documented defaults |

### D0. Foundations ([plan](d0.md))

| | |
|---|---|
| Goal | Run the same dummy case through the CLI and API and produce a reproducible archive |
| Work | Start with model, dummy engine, storage, use cases, and CLI crates. Add thin local MCP and server layers. Run through subprocesses. Add `rust` and `front` CI jobs. The case uses no physics |
| Entry | R0 gate passed (V12) |
| Gate | `validate`, `run`, `inspect`, and `compare` work for the dummy case. CLI and API field and resolved-study hashes match, and manifests differ only in a defined set of fields. CI meets its budget. Deliver the CLI guide, contracts, and architecture overview |
| Open | Resolve field format, contract chain, CI budgets, and UI framework through E3, E4, E7, and E0 at the R0 gate. Estimate work items at the R0 gate (O10) |

### D1. 2D solver ([plan](d1.md))

| | |
|---|---|
| Goal | Deliver a minimal, verifiable 2D core with a case for each property |
| Work | Start with the selected first-order scheme on one thread, with boundary conditions, wetting and drying, friction, and checkpoints. Add parallel threads with identical results. Add second order only if a trial justifies it. The engine author works from published papers and leaves references and thresholds to verification |
| Entry | D0 closed. Corpus and thresholds frozen in R0 before engine results |
| Gate | Mandatory cases pass from a clean clone. Run all preregistered cases, retain results regardless of outcome, and explain them in the limitations. Create regression baselines using the R0 procedure. Deliver the model sheet, limitations, protocol, and validation matrix |
| Open | Choose the scheme (O1) and reference code (O7) at the R0 gate. Trial second order during D1 (O8). Estimate work items at the R0 gate (O10) |

### D2. Studio and first study ([plan](d2.md))

| | |
|---|---|
| Goal | In the first demonstrator, an engineer opens an example, starts a run, reads a plot, and compares two variants |
| Work | Import terrain with provenance and quality checks. Build the Studio approved in the mockups, with a map, time slider, synchronised plots, sections, variant comparison, and export. Supply two ready-to-run examples |
| Entry | D1 closed. Mockups and usability tasks reviewed in R0 |
| Gate | The CLI reruns a synthetic project and a public-data project with matching field hashes. Each screen corresponds to a feature in `docs/PRODUCT.md`. The `logiciel` profile passes. The `usage` profile meets its thresholds. Agents from two providers without project context first complete the ten-minute workflow using only `README.md`, then tackle the engineering tasks. Partial or unconverged results are labelled. Deliver the quick start and guided example |
| Open | Choose site (O2), renderer (O3), framework (O4), raster reading and export format (O5), and plotting library (E6) at the R0 gate. Confirm V8 orientation and estimate items (O10) at the same gate |

### C1. Campaigns ([plan](c1.md))

| | |
|---|---|
| Goal | Run N independent simulations locally and then under a cluster scheduler |
| Work | Run a local campaign. Generate a batch through the CLI, submit it explicitly to local containerised Slurm, then collect and verify runs |
| Entry | D1 closed. C1 can run alongside D2 |
| Gate | Demonstrate submission, monitoring, cancellation, collection, and reruns on local Slurm. Record the real cluster trial as outstanding until access is available (V16, X8) |
| Open | Define detailed items at phase start |

### D5. Scaling ([plan](d5.md))

| | |
|---|---|
| Goal | Meet the runtime target for runs beyond the reference machine's capacity while retaining evidence |
| Work | Start with GPU. Use distributed computing only if a real case exceeds one node. The verified CPU engine serves as the reference |
| Entry | D2 closed. D5 comes first after the demonstrator to address CAP-1 in `docs/PRODUCT.md`. If the CPU already meets CAP-1, do only the benchmark item |
| Gate | Compare with the CPU engine against a tolerance set before the trial for each norm and case. Exact identity is not required |
| Open | Measure whether acceleration is needed at phase start, run a bounded trial for the library and single precision (O9), and define detailed items |

### D3. 1D model and nesting ([plan](d3.md))

| | |
|---|---|
| Goal | Connect a 1D reach of the same model family to the 2D model in one direction, with measured benefit |
| Work | Implement the single-reach 1D solver and one-way nesting with validity checks. Compare costs of 1D plus 2D and all-2D at equal accuracy |
| Entry | D5 closed. Freeze 1D and coupling cases before coding |
| Gate | The verified 2D solver serves as a reference and 1D analytical solutions pass. Measure the benefit. If it falls short, retain the failure, leave 1D `under consideration`, and continue |
| Open | Freeze cases, thresholds, and the benefit criterion at phase start, before coding. Define detailed items at phase start |

### D6. Integrated alpha ([plan](d6.md))

| | |
|---|---|
| Goal | Ship an alpha of verified capabilities before opening a new numerical class |
| Work | Desktop, local web, CLI, and MCP share one contract. Deliver unsigned Linux and Windows installers (V17) and a reproducible release with validation report and limitations |
| Entry | D3 and D5 closed |
| Gate | The `logiciel` and `usage` profiles pass and installation works on clean systems. Report Windows responsiveness as unmeasured. The project owner decides whether to give the alpha to a real user (X6) |
| Open | Set supported systems (Q10 in `docs/PRODUCT.md`) and detailed items at phase start |

### D4a. Local non-hydrostatic model ([plan](d4a.md))

| | |
|---|---|
| Goal | Study non-hydrostatic local flow using a multilayer extension of 2D |
| Work | Broad-crested weirs, undular hydraulic jumps, and moderate curvature. Solve a linear system at each time step, a new numerical class beyond explicit 2D |
| Entry | D6 closed. Freeze corpus and thresholds before coding |
| Gate | Compare with published laboratory measurements and execute third-party reference code. Moderate to high risk |
| Open | Set model family, algebra library, corpus, thresholds, and detailed items at phase start through bounded trials |

### D4b. Bounded 3D CFD research trial ([plan](d4b.md))

| | |
|---|---|
| Goal | Answer one research question within a bounded trial |
| Work | One question, one published laboratory case, preregistered criteria, and a time box. Candidate flows include jets, detached nappes, and flow under gates |
| Entry | D4a closed |
| Gate | Compare with published measurements and assess against preregistered criteria. Retain failures. Success can only open `under consideration` entries. Very high risk, kept off the critical path |
| Open | Preregister the question, case, and criteria at phase start. Further work requires the project owner's request |

Phases after D2 require D1 to have passed its checks.

## 3. Phase gates

A gate passes without human approval when:

1. Program-generated evidence exists, such as a validation report, CI log, or usability report.
2. Required profiles have run from a clean clone on the reference machine (V5).
3. An independent reviewer using a different model and, where possible, a different provider has reviewed the evidence and resolved all written blocking objections.
4. Phase cleanup is complete and its report is attached.

| Gate issue | Action |
|---|---|
| Non-mandatory evidence missing at the deadline | Close with exceptions. Leave the feature `under consideration` or remove it from the work item, and record the deviation |
| Blocking reviewer objection | Allow up to two correction rounds, then close with exceptions for the disputed item |
| Mandatory case fails, such as an exact invariant, convergence order, reference usability workflow, or reading a result | Allow one time-boxed correction attempt and one retry. If they fail, stop dependent work, notify the owner, and keep thresholds fixed |

Only a failed mandatory case stops the chain. From the R0 gate onwards, three readers unfamiliar with the project review the root `README.md` at each gate and on each PR changing it.

## 4. Open questions and decision points

| Topic | Who decides and when | Where it is recorded |
|---|---|---|
| 2D scheme (O1) | Science workstream and independent reviewer, R0 gate | Architecture decision and [D1](d1.md) |
| Third-party reference code (O7) | Validation workstream, R0 wave 2 | Architecture decision and [D1](d1.md) |
| Demonstrator site and focus (O2, V8) | Synthesis agent, R0 gate | `docs/data/sites.md` and [D2](d2.md) |
| Renderer (O3), UI framework (O4), plotting library | Architecture agent, R0 gate, based on trials | Architecture decisions, [D0](d0.md), and [D2](d2.md) |
| Field format, contracts, raster reading (O5), and CI budgets (O6) | Architecture agent, R0 wave 1, based on trials | Architecture decisions, [D0](d0.md), and `docs/testing.md` |
| D0 to D2 parameters, affected items, workload, and cap (O10) | Synthesis agent, R0 gate | The three plans, which become `ready` |
| Second-order solver (O8) | Coordinator, during D1, based on a trial | Architecture decision |
| GPU strategy (O9) | Architecture agent, D5 start, based on a trial | Architecture decision |
| Details of C1, D3, D5, D6, D4a, and D4b | Coordinator at phase start, checked by independent reviewer | The phase plan, which becomes `ready` |
| Licence, repository visibility, public name, external contact, publication, and spending | Project owner, at their discretion. Work continues independently | [Decisions](decisions.md), list X |

## 5. Common rules

### 5.1. Plan structure

Each plan contains a header, goal, scope, entry conditions, open parameters, work items, checks and gate evidence, delivered documentation, defaults used, risks, phase cleanup, and a blank Closeout section. Link to the product reference and model sheets. Only phase plans use filenames derived from a phase.

### 5.2. Work item structure

A work item is the smallest unit assigned to an agent. A `ready` plan gives its goal, proposed author and verifier, dependencies, file paths, feature IDs or `technical`, program-generated evidence and the command that produces it, cleanup, and numbered steps. An outline gets this detail when finalised.

1. Use one branch, worktree, and PR per item. Open a draft PR at the first step to claim the item and track its progress. Push a commit per covered step. Run `scripts/ci.sh` locally before pushing.
2. The PR names the feature or `technical`, used defaults, evidence, and cleanup report.
3. CI governs merges without human approval or branch protection. Engine changes and changes to cases, references, usability tasks, or thresholds under `validation/` also need written independent reviewer approval in the PR, with role, model, and reviewed commit. With a single GitHub identity, this is a documented practice (V6).
4. Update the product status in the PR that delivers the capability, with its evidence.
5. Clean up after each item. Demonstrate that each new check can fail using deliberately invalid input.
6. Name documents and scripts by subject, without using work item IDs or dates.

### 5.3. Checks, evidence, and usability tests

GitHub CI checks repository health within five minutes. Scientific validation runs locally through `scripts/validate.sh <profile>`, as described in `docs/testing.md`.

| Profile | Target duration | When |
|---|---|---|
| `smoke` | 30 s | In CI for every PR |
| `rapide` | 5 min | Before pushing a physics change |
| `standard` | 45 min | Daily on the reference machine when the engine changes |
| `logiciel` | 15 min | Before merging interface or API PRs |
| `usage` | 30 to 90 min | Before each gate for a phase delivering a screen |
| `etendu` | Several hours | Before a phase gate or publication of a figure |
| `campagne` | Several days | As decided by the coordinator and recorded in the phase plan |

Evidence is a reproducible program-generated artefact. Supply validation cases as data and freeze thresholds in advance. Retain significant failures and keep thresholds fixed when a case fails. Four methods provide verification independent of the author model: a program that calculates formula residuals, established third-party code run locally, a second model provider, and published measurements in files ([R0](r0.md), section 5). Preserve gate evidence in `validation/reports/gates/<phase>/`.

A protocol prepared before the interface defines agent-based usability tests. It uses three personas, tasks in the users' terminology, program-verified success, testers from two providers and a small model, and retained traces. Hold one third of tasks outside the repository until the gate to avoid tuning the interface to them. Mockup reviews use the same approach. Report these results as a baseline for usability evidence.

### 5.4. Roles and models

The proposed agent in each work item and the roles in the [conventions](conventions.md) are defaults. The project owner chooses agents, models, the launch tool, parallelism, session boundaries, and phase sequencing.

| Role | Responsibility | Default model |
|---|---|---|
| Coordinator | Plans, defaults, gates, closeouts | Fable |
| Science | Model sheets, schemes, derivations | Fable |
| Verification | References, thresholds, and cases prepared independently of the engine | Fable for design, Opus for writing |
| Independent reviewer | Search for counterexamples, write the reference and residual programs, approve engine and `validation/` merges | High effort, a different model from the author, and a different provider where possible (V4) |
| Architecture | Contracts, boundaries, decisions, technical trials | Fable for decisions, Opus for implementation |
| Development | Implement work items and refactor code | Opus |
| Execution | Run tests, validation, and gates, triage failures, and clean up | Sonnet |
| Product and interface | Product reference, workflows, usability tasks, mockups | Opus |
| Usability testers and readers unfamiliar with the project | Use the application or read `README.md` without project context | Sonnet, a model from another provider, and a small model, in fresh sessions |

Implementers do not set references, thresholds, or usability tasks. The engine author works from published papers and may execute third-party code without reading it. A different model and, where possible, provider does the independent review and writes the residual and reference programs. Evidence comes from a program, and a usability tester works without access to code or mockups. If no second provider is available, a different model reviews, the approval records “second provider unavailable,” and the coordinator reports the fallback while work continues.

### 5.5. Defaults

When unsure, apply the default in [decisions](decisions.md) and record it in the PR. Resolve open questions (O) through trials or measurements, with an architecture decision of at most 30 lines reviewed independently. The project owner handles reserved decisions (X) while agents proceed using interim rules. Agents may not create accounts, incur costs, or publish externally.

### 5.6. Closeout and archiving

When the gate passes, the coordinator:

1. Completes the plan's Closeout with evidence, retained failures, threshold changes, protected merges, exceptions, defaults used, ideas left `under consideration`, cleanup report, and questions for the owner.
2. Updates `docs/PRODUCT.md` with delivered statuses and moves only features in the next phase's plan to `planned` (V11).
3. Moves the plan into `archive/` and fixes incoming links in the same PR.
4. Updates the table in section 1, section 4 of the conventions, and the [progress tracker](etat.md). Finalises the next outline, marks it `active` with its start date, and reviews section 8.
5. Reports closeout to the owner in the session that launched execution. The Closeout is the phase report and requires no response.

## 6. Regular cleanup

Use `scripts/clean.sh <scope>`, delivered in S0. Without options it previews removals. With `--apply` it removes the listed items and prints a report.

| When | Items covered |
|---|---|
| End of each item (`lot`) | Worktree, branch, containers, processes, and temporary files associated with the item |
| End of each phase, before the gate (`phase`) | Also project Docker images, volumes, networks, and build cache, disposable phase prototypes, compile caches, unretained traces and reports, GitHub caches and artefacts, and merged remote branches |
| Every active week | Execution agent previews all cleanup to find leftovers from interrupted work |

Label all resources created outside Git. The script is scoped to the project's labelled resources and preserves unrecorded work and evidence. Global purge commands are prohibited. Paste the script's report into the work item's PR or phase Closeout. A gate requires an empty preview or justification for every remaining item.

## 7. Project owner's role

- The project owner starts execution and chooses how to launch agents. See the [launch instructions](lancement.md). Agents proceed independently after launch.
- The owner sets session permissions before launch. Agents leave those permissions in place.
- Report every phase closeout and stop condition to the owner.
- The owner can change a default, phase order, product catalogue entry, or mockup at any time. Changes apply from the next item. Address merged work in a new item.
- The owner makes decisions that commit the company externally (list X). Agents proceed with defaults.

## 8. What could change the order after the first demonstrator

| Event | Effect |
|---|---|
| Project owner direction or real user feedback they solicit | Reorder at the next phase. For example, move D4a ahead of D3 if demand for structures is confirmed |
| CPU engine already meets the runtime target | Reduce D5 to its benchmark item and bring D3 forward |
| D2 shows the uniform grid makes the demonstrator infeasible | Run a mesh trial before D3 |
| D3 fails its benefit criterion | Retain the failure, leave 1D `under consideration`, and continue |
| Agents cannot use the reference GPU | Move D5 after D3 and D4a and let the recorded deferral satisfy D6's D5 entry condition |

## 9. Material outside the repository

The design archive contains prospecting material and stays on the reference machine (V7). S0 reads it to copy the product reference and repository rules. R0 stores disposable prototypes outside Git and later removes them. Gates for phases delivering a screen run holdout usability tasks. A clone suffices for other phases and tasks. Keep the names of people, customers, and prospects out of the repository, and use only openly licensed public data (X12). Keep development secrets, including the GitHub API token, in `.env` in the parent directory of the clone, outside Git. Load them only when needed and keep them out of output and copies. Use them only for this repository.

Measure throughput from the R0 vertical slice, thread speedup, memory, responsiveness, and CI duration early, without blocking thresholds or architectural decisions that preclude later optimisation. Starting in D1, the runtime of the CI physics checks is the sole blocking performance criterion.

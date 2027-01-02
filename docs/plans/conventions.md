# Implementation plans and conventions

> **Reference only.** The [current plan](README.md) replaces this document as working instructions.

> Status as of 30 December 2026. This document governs the detailed roadmap and conventions. The [implementation guide](README.md) summarises them and uses the same numbering for sections 3 to 9. Resolve discrepancies in the guide. `docs/testing.md` governs verification profiles and usability tests once available.
> The project owner chooses agents and how to launch them at each launch. The plans define scope, sequencing, and evidence. See [launch instructions](lancement.md) and the [progress tracker](etat.md).
> These plans are based on version 1.0 of the design archive dated 29 December 2026, which includes the implementation plan, repository rules, and decisions. A clone suffices to execute the plans except as described in section 9.
> `docs/PRODUCT.md` takes precedence over architecture decisions in `docs/architecture/adr/`, which take precedence over phase plans. Resolve any conflict in the lower-ranking document.

## 1. Contents

| File | Purpose |
|---|---|
| [Implementation guide](README.md) | Phase-by-phase overview and shared rules |
| `conventions.md` | Detailed phase order, gates, plan states, and common conventions |
| [Launching and resuming](lancement.md) | Starting agents, resuming work, stop conditions, and reporting to the project owner |
| [Progress tracker](etat.md) | One row per work item in an open phase |
| [Decisions](decisions.md) | Decisions (T), defaults (V), reserved decisions (X), and open questions for trials (O), referenced by identifier |
| [S0](archive/s0.md) | Repository foundations, closed plan |
| [R0](archive/r0.md), [R0 trials](archive/r0-essais.md), [R0 product](archive/r0-produit.md) | Consolidation of science, validation, data, and synthesis, plus technical trials, product, and mockups. Closed plans |
| [D0](archive/d0.md) | Foundations |
| [D1](archive/d1.md) | 2D solver |
| [D2](d2.md) | Studio and first study, forming the first demonstrator |
| [C1](archive/c1.md) | Campaigns |
| [Unified physics](adaptive-physics.md) | Technical research alongside delivery, starting in D2 |
| [D3](d3.md) | 1D model and nesting |
| [D5](archive/d5.md) | Scaling |
| [D6](d6.md) | Integrated alpha release |
| [D4a](d4a.md) | Local non-hydrostatic model |
| [D4b](d4b.md) | Bounded 3D CFD research trial |
| `archive/` | Closed plans with completed Closeout sections. Create the directory at the first closeout |

## 2. Phase order and dependencies

```text
S0  Repository foundations   Top-level files, product reference, checks, cleanup
         |
R0  Consolidation            Wave 1. Disposable vertical slice, science, data access,
    (two waves)                       tooling trials, initial mockups
                             Wave 2. Corpus and thresholds, visualisation trial, sites, mockups
                             R-SYN. Decision record
         |  == R0 gate ==
         |
D0  Foundations              Contracts, run record, CLI, API, local MCP, dummy case
D1  2D solver                Verified core, verification ladder, benchmarks
C1  Campaigns                Closed with local Slurm evidence
D2  Terrain and studies      Ten items merged, Studio completion held
         |
D5  CPU capacity, then GPU if needed     Q12 unified physics in parallel
         |
         +--> D3   Zoom, 1D and nesting
         +--> D6   Non-UI integration and scientific review
                    |
                   D4a  Local model and conditional unification
                    |
                   D4b  Bounded 3D research
         |
LAST     Studio integration and outstanding screen gates
         D2 demonstrator, D3 and D4a screens, then D6 integrated alpha
```

On 30 December 2026 the owner put Studio last ([T10 and V13](decisions.md)).
Retain the D2 draft and failed attempts. Resume screens only after
the remaining non-UI work, including the bounded D4b trial. No
demonstrator or distributable alpha is claimed. See the [handoff rules](conventions.md#studio-last).

[Unified physics](adaptive-physics.md) continues alongside scaling.
U4 rejected the current transition. Keep the D1 backend replaceable.
U5 still requires a successful shared-state trial. The D6 scientific
review decides D4a eligibility independently of screen readiness.


| Order | Phase | Plan | Entry condition | Time cap |
|---|---|---|---|---|
| 1 | S0, repository foundations | [S0](archive/s0.md) | Project owner starts execution | One day (V2) |
| 2 | R0, consolidation | [R0](archive/r0.md) | S0 closed | Two one-week waves, then three days for synthesis and gate (V2) |
| 3 | D0, foundations | [D0](archive/d0.md) | R0 gate passed (V12) | 14 calendar days from entry (O10) |
| 4 | D1, 2D solver | [D1](archive/d1.md) | D0 closed. Corpus and thresholds frozen | 21 calendar days from entry (O10) |
| 5 | D2, Studio and first study | [D2](d2.md) | D1 closed. Remaining work parked until final integration | 28 active calendar days, paused under T10 |
| 5a | C1, campaigns | [C1](archive/c1.md) | D1 closed. Runs alongside D2 | Seven calendar days from entry |
| 6 | D5, scaling | [D5](archive/d5.md) | D1, C1 and D2-10 complete. Run only the benchmark if all targets pass | 14 calendar days, three on the reduced branch |
| 7a | D3, zoom trial, 1D and nesting | [D3](d3.md) | D5 closed or formally deferred. Freeze cases before coding | 21 calendar days for technical work |
| 7b | D6, integrated alpha | [D6](d6.md) | D5 closed or formally deferred. D3 is independent | 14 days for technical work, seven at final integration |
| 8 | D4a, non-hydrostatic model | [D4a](d4a.md) | D6 technical review. Freeze corpus and thresholds before coding | Set at phase start. Proposed four weeks |
| 9 | D4b, 3D CFD | [D4b](d4b.md) | D4a scientific review | Set at phase start. Proposed two weeks for a bounded trial |
| 10 | Studio integration | [Return to D2](d2.md) | All non-UI work accounted for under T10 | Reconcile remaining caps at restart |

A phase closes as soon as its evidence is ready. The design archive sets caps only for S0, R0, and the trials. The other figures are tentative. Set D0 to D2 caps at the R0 gate using measured throughput (O10), and the rest when finalising each outline. Each technical trial has two days. At the deadline, use the simplest option and reopen the question later.

D3 and D6 use separate worktrees, release scopes and evidence. Serialise
long runs on the reference machine (V5). Reserve disjoint unseen missions
for each screen gate before either assessment. Keep them sealed until their
respective gates. Preserve shared resources until all their consumers finish.
Recheck shared changes against the exact alpha revision. An unresolved
mandatory failure affecting that revision still blocks the alpha.

All later work requires the D1 gate and its recorded limitations. D4b stops after its trial unless the project owner requests more work.

### Studio last

On 2 January 2027 the owner lifted this rule for creating a study through to reading its results. See the [current plan](README.md). The rest of this section records the earlier rule.

Use the merged D1, C1 and D2-10 evidence for the D5 entry review.
Leave D2-11, its unpublished changes and its gate on hold. Suspend
the D2 clock from 30 December 2026 and record remaining time on return.
Do not start new Studio changes, screen assessments or holdouts.
Reuse existing examples through the CLI. Keep routine regression checks
on merged code. Preserve failures and unmeasured display targets.

After D5 or its reviewed deferral, D3 and D6 can proceed on their
qualified non-UI scopes. At D6 review the engine, contracts, packaging
and Q12 evidence before D4a. At D4a review the local model evidence
before D4b. Each handoff requires the four checks in section 3 for
the non-UI scope, including independent review and recorded exceptions.
Retain applicable mandatory failures as blockers. Record V11 decisions
at these reviews for the next technical scope only. A handoff does
not close a phase with outstanding obligations or qualify a screen.

After D3, D6 and D4a technical work and the bounded D4b trial, resume
Studio. Reconcile the parked branch with the current engine. Check
the D2 demonstrator first, then D3 and D4a screens, then the exact D6
alpha revision. Complete each open gate with its own required profiles,
fresh readers, separate sealed tasks and cleanup. Keep unsupported
capabilities out of release claims. External distribution remains
a decision for the owner.

## 3. Phase gates

Agents can clear gates without human approval when all four conditions are met.

1. Program-generated evidence exists, such as a validation report, CI log, or usability report.
2. Required profiles have run from a clean clone on the reference machine (V5). Place the clone under `.work/gate-clone/` so it carries the project label and is removed during cleanup.
3. An independent reviewer using a different model in a fresh session has reviewed the evidence and resolved all written blocking objections. See section 5.4.
4. Phase cleanup is complete and its report is attached.

| Gate issue | Action |
|---|---|
| Evidence missing at the deadline, outside a mandatory case | Close with exceptions. Leave the capability `under consideration` or remove it from the work item, and record the deviation in the closeout |
| Independent reviewer maintains a blocking objection | Allow up to two correction rounds, then close with exceptions for the disputed item |
| A mandatory case fails, such as an exact invariant, convergence order, reference usability workflow, or reading a result | The phase cannot pass. Allow one time-boxed correction attempt and one retry. If they fail, stop dependent work, notify the project owner, and keep thresholds fixed |

Only a failed mandatory case stops the chain, so work does not advance on invalid physics.

From the R0 gate onwards, three readers unfamiliar with the project review the root `README.md` at each gate. The same applies to every PR changing the README after R-D2, following the protocol in `docs/testing.md`.

## 4. Plan states

| State | Meaning |
|---|---|
| `ready` | Detailed and executable once entry conditions are met |
| `outline` | Future phase with goal, scope, entry conditions, evidence, candidate items, and risks. The coordinator finalises details at phase start and the independent reviewer checks them |
| `active` | Phase in progress |
| `on hold` | Owner postponed the remaining scope. Resume from its recorded evidence |
| `closed` | Closeout completed and plan archived |

| Plan | Status as of 30 December 2026 | Finalisation |
|---|---|---|
| S0 | `closed` on 29 December 2026 | Already closed |
| R0 | `closed` with exceptions on 29 December 2026 | [Closeout](archive/r0.md#13-closeout) |
| D0 | `closed` on 29 December 2026 | [Closeout](archive/d0.md#13-closeout) |
| D1 | `closed` with an exception on 30 December 2026 | [Closeout](archive/d1.md#13-closeout) |
| D2 | `on hold` since 30 December 2026 | [Studio last](#studio-last) |
| D5 | `closed` with exceptions on 30 December 2026 | [Closeout](archive/d5.md#13-closeout) |
| C1 | `closed` on 30 December 2026 | [Closeout](archive/c1.md#13-closeout) |
| D3 and D6 | `active` from 30 December 2026, non-UI scope | [D3](d3.md) and [D6](d6.md) |
| D4a, D4b | `outline` | Coordinator at phase start, checked by the independent reviewer |

The coordinator updates this table in the PR that changes plan status. Present design defaults as defaults, and identify unsettled values as open with when and where they will be decided.

## 5. Common conventions

### 5.1. Plan structure

Each plan contains, in order, a header with phase, status, date, and sources, then goal, scope and exclusions, entry conditions, open parameters if any, work items, required checks, gate evidence, delivered documentation, defaults used, phase-specific risks, phase cleanup, and a blank Closeout section for the coordinator.

Link to `docs/PRODUCT.md` or a model sheet by identifier or path. Only plans in this directory use filenames derived from a phase.

### Feasibility and cost before implementation

Under [T11](decisions.md), start each scientific question with one
decision and one coordinator. Put the reasoning in the existing model
sheet or plan. Before writing a solver or scheduling a campaign, cover
the following points.

1. Map the requested outputs, tolerances, operating regimes and cost
   targets to [product requirements](../PRODUCT.md). Identify incompatible
   combinations, missing observations and quantities that cannot be
   inferred from the available state. Separate necessary conditions,
   proven results and hypotheses.
2. Check the equations, limiting cases, conservation, stability assumptions
   and counterexamples. Compare with the simplest adequate alternative.
   Estimate total work, memory and data movement at matched accuracy.
   Include pressure recovery, diagnostics, transfers and output costs.
3. Record whether to proceed, restrict the domain or defer. Explain what
   evidence could change the decision. For a major choice, compare
   independent mathematical, physical and HPC software assessments. Ask
   each specialist only for the unresolved part and preserve disagreement.
4. If theory leaves a decision open, design the smallest discriminating
   experiment. State the comparator, stopping rule and expected failure
   control first. A short numerical cross-check of a derivation is useful
   when it can reveal an error. Label retrospective checks explicitly.
   Freeze independent references and thresholds before prospective trials.
   Expand to a validation campaign only for a viable candidate.

Before starting, record a practical budget in the work item or PR.
Include agent roles, time and compute limits, checks and a stop condition.
Distinguish model usage, local execution and hosted CI. Record unknown
credit usage as unknown. Do not infer it from elapsed time. Respect owner
limits, avoid new spending and preserve a short handoff at the limit.

Use one context for routine work. Delegate only a separable question or a
required independent review. Share relevant file paths, revisions and
specific questions instead of duplicating whole histories. Keep evidence
in one place and link to it. Mandatory independent reviews, frozen
thresholds and phase gates still apply.

### 5.2. Work item structure

A work item is the smallest unit assigned to an agent, with an identifier such as `S0-2`, `R-A1`, `E3`, or `D1-4`.

| Field | Contents |
|---|---|
| Goal | What the item changes, in one or two sentences |
| Proposed agent | Default roles and models for the author and verifier. The project owner chooses at launch (section 5.4) |
| Depends on | Work items that must merge first |
| Files | Paths created or modified |
| Serves | Feature identifiers from `docs/PRODUCT.md`, or `technical` |
| Evidence | A program-generated artefact and the command or check that produces it |
| Cleanup | Items to remove beyond standard cleanup |
| Steps | Numbered sequence |

1. Use one branch (`feat/lot/<identifier>`), one Git worktree and one PR for a coherent decision or deliverable. Check branches, worktrees and open PRs for conflicts. Use the branch to claim the work. Commit locally at useful checkpoints. Open the PR with the first substantive change, or earlier for coordination or handoff. Avoid a separate push just to mark work in progress. Use the [check selection rules](../testing.md#checks-on-every-change).
2. In the PR description, include the feature identifier or `technical`, defaults used, the evidence command and result, and the cleanup report.
3. Integrate changes from `main` when needed. Repeat checks affected by the integration. Verify GitHub CI on the current PR head, record any required approval and verify the resulting merge on `main`. Engine changes and changes to cases, references, usability tasks or thresholds under `validation/` require independent reviewer approval in the PR, recording role, model and reviewed commit. Measurement reports under `validation/reports/` are exempt. With one GitHub identity, approval is a documented practice (V6).
4. Update `docs/PRODUCT.md` in the relevant PR. Move the entry to `in progress` when the first associated work item opens and to `delivered` when evidence is available. Update the [progress tracker](etat.md) in the work item's PR.
5. Clean up at the end of each work item (section 6). For an abandoned item, close the PR and document why.
6. Demonstrate that each new check can fail by first running it against deliberately invalid input and observing a failure.

### 5.3. Evidence

- Use reproducible artefacts generated by programs as evidence.
- `docs/testing.md`, written in S0, defines the `smoke`, `rapide`, `standard`, `logiciel`, `usage`, `etendu`, and `campagne` profiles, their target durations, and their rules.
- Each profile's latest report lives at a fixed path under `validation/reports/` and is overwritten on every rerun. Preserve phase gate evidence separately under `validation/reports/gates/<phase>/` without rewriting it.
- Link every reported figure to its source report.
- Retain significant failures. Keep thresholds fixed when a case fails, and make any threshold change in a separate PR from the one that makes the case pass.

### 5.4. Roles and models

The table and each work item's proposed agent are defaults. The project owner chooses the agents and models, the sessions per phase or item, parallelism, orchestration, and phase sequencing at each launch. An agent can hold multiple roles subject to the four requirements below.

| Role | Responsibility | Default model |
|---|---|---|
| Coordinator | Maintain plans, apply defaults, check gates, and write closeouts | Fable |
| Science | Model sheets, numerical schemes, and derivations | Fable |
| Verification | References, thresholds, and cases prepared before and independently of the engine | Fable for design, Opus for writing |
| Independent reviewer | Look for counterexamples before each gate. Write the reference implementation and residual program. Approve engine and `validation/` merges | High effort, a different model from the author in a fresh session (V4) |
| Architecture | Contracts, boundaries, decisions, and technical trials | Fable for decisions, Opus for implementation |
| Development | Implement approved work items and refactor code | Opus |
| Execution | Run tests and validation, replay gates, triage failures and usability findings, and clean up | Sonnet |
| Product and interface | `docs/PRODUCT.md`, workflow, usability tasks, and mockups | Opus |
| Usability testers and readers unfamiliar with the project | Use the application or read `README.md` without project context | Two main models and a small model, each in a fresh session per pass |

1. The implementer does not set reference values, thresholds, or usability tasks.
2. The engine author works from published papers and never reads or copies third-party code. Third-party code may be executed.
3. Independent review comes from a different model in a fresh session. The reviewer writes the reference implementation and residual program from the paper independently of the model sheet.
4. Evidence comes from a program. Usability testers and readers unfamiliar with the project use an isolated session without access to the code, mockups, or `docs/PRODUCT.md`.

The owner revised V4 on 29 December 2026. A single provider is sufficient.
Use an independent agent with a fresh context and a different model. Supply the
revision, task, allowed evidence and evaluation criteria without the author's
conversation. Record the model, scope, reproduced checks, objections and
disposition. A reviewer can request missing inputs or a correction. Technical
reviewers may read the relevant sources and run isolated replays. The stricter
blind reader and tester rules above still apply. Earlier provider availability
notes describe the original runs. No provider retry or repeat review is due
solely because two models share a provider.

### 5.5. Defaults

When unsure, apply the documented default from [decisions](decisions.md), record it in the PR, and continue. Each plan lists its defaults.

- Resolve open questions (O) through trials or measurements and record them in an architecture decision of at most 30 lines, checked by the independent reviewer.
- For decisions reserved to the project owner (X), continue with the interim approach in [decisions](decisions.md).
- Agents may not create accounts, incur costs, or publish outside the repository.

### 5.6. Closeout and archiving

When the gate passes, the coordinator:

1. Completes the plan's Closeout with evidence paths, retained failures, threshold changes, protected merges, file length exceptions, defaults used, ideas left `under consideration`, the phase cleanup report, and questions for the project owner.
2. Updates `docs/PRODUCT.md` with delivered statuses and moves only features in the next phase's plan to `planned` (V11).
3. Moves the plan and any companion plans to `archive/` and updates incoming links in the same PR, including this directory, the product reference, and the documentation index.
4. Updates the table in section 4, the status table in section 1 of the guide, and the [progress tracker](etat.md) in the same PR. Finalises the next plan if it is an outline. When its entry conditions are satisfied, marks it `active` and records its start date in the header. Deadlines are calendar days from that date.
5. Reports closeout to the project owner in the session that launched the work. The Closeout is the phase report and requires no response.

A closeout with exceptions follows the same steps and lists missing items at the top.

## 6. Cleanup

Use `scripts/clean.sh <scope>`, delivered in S0. Without options it previews removals. With `--apply` it removes the listed items and prints a report.

| When | Scope | Items covered |
|---|---|---|
| At the end of each work item after merging or recording abandonment | `lot` | The Git worktree, local and remote branch, containers, processes, and temporary files associated with the item |
| At phase end before the gate | `phase` | Everything in `lot`, plus project Docker images, volumes, networks, and build cache, disposable phase prototypes, build caches for removed worktrees, build products over fourteen days old, unretained usability traces and reports, closed plans moved to the archive, repository GitHub caches and artefacts, and merged remote branches |
| Every active week | `phase` in preview mode | Preview leftovers from interrupted work. Apply safe removals and report the rest. Run at the start of each coordinator session to avoid depending on a timer |

- Label every resource created outside Git with the project label established in S0.
- The script is scoped to this repository's worktrees, project label, temporary root, and GitHub repository. Global purge commands are prohibited.
- Report worktrees with uncommitted changes or unpushed commits and leave them in place.
- Preserve evidence, including retained reports, references, cases, usability tasks, and gate traces.

Paste the script's report of removals, warnings, reasons, and reclaimed space into the PR or phase Closeout. A gate requires an empty preview or justification for every remaining item. Do not write dated cleanup files.

## 7. Project owner's role

- The project owner starts plan execution and chooses the agents and launch approach. Work proceeds independently afterwards. See section 5.4 and the [launch instructions](lancement.md).
- Before launch, the owner sets session permissions for the commands the plans need. Agents leave those permissions in place. If a command requires authorisation, report it and work on another item.
- Report every phase closeout or stop condition to the owner.
- The owner can change defaults, phase order, product catalogue rows, or mockups at any time. Apply the change from the next work item. Address merged work in a new item.
- The owner makes decisions that commit the company externally (X in [decisions](decisions.md)). Agents proceed with the interim approach.

## 8. What could change the order after the first demonstrator

The [Studio-last order](conventions.md#studio-last) applies immediately, including before the demonstrator.

Extend first where the verified engine can act as a reference. Deliver an alpha of established capabilities before opening a new numerical class. Keep research off the critical path.

| Event | Effect |
|---|---|
| Project owner direction or real user feedback they solicit | Reorder at the next phase. For example, move D4a ahead of D5 if demand for structures is confirmed |
| CPU meets CAP-1 and all example targets | Reduce D5 to its benchmark item and advance both D3 and D6 |
| D2 shows the uniform grid makes the demonstrator infeasible | Run a nested-block or unstructured mesh trial before D3 |
| D3 fails its benefit criterion | Retain the failure, leave 1D `under consideration`, and continue |
| GPU needed but unavailable | Record a D5 deferral after the CPU baseline and hardware probe. D3 and D6 can start. Retry D5 after D4a |
| Capacity blocks measurements with no observed miss | Follow the [two-day D5-1 decision](archive/d5.md#capacity-branch-of-d5-1). A reviewed deferral permits only the verified CPU scope. Keep CAP-1 open |

The coordinator reviews this table at each phase start and records the conclusion at the top of the plan being finalised.

## 9. Material outside the repository

The design archive contains prospecting material and stays on the reference machine outside the repository (V7). Its location is `conception/` next to the main clone, or `../conception/` from that clone's root. In a linked worktree, resolve this path from the common Git directory. Keep absolute machine paths out of the repository. Disposable prototypes live under the archive's `essais/<topic>/` and holdout usability tasks under `usage-reserve/`. Plan references to `conception/essais/` mean this location.

| When | Material read or written outside the repository on the reference machine |
|---|---|
| S0 | Product reference copied into `docs/PRODUCT.md` and repository rules transcribed |
| R0 | Disposable prototypes in `conception/essais/`, deleted at phase cleanup |
| Gates for phases delivering a screen (D2, D3, D6, D4a) | Holdout usability tasks, kept outside the repository until the gate to avoid tuning the interface to them. Add them to the repository after the gate and prepare new holdouts for the next gate |

Keep names of people, customers, and prospects out of the repository. Only openly licensed public data may enter the repository or be given to agents (X12).

Development secrets live in `.env` in the parent directory of the main clone beside the design archive, outside Git. This includes the GitHub API token supplied by the project owner through `GH_TOKEN`.

1. Load the file into the environment only when using it.
2. Keep its contents out of output, the repository, PRs, commit messages, logs, and reports.
3. Use it only for this repository. The personal token also grants access to other repositories, which agents leave untouched.
4. Keep `.env` files untracked. The root `.gitignore` excludes them and the `hygiene` job fails on tracked copies.

## 10. Performance priorities

| Measure early, without a blocking threshold | Keep possible through architecture | Defer until the solver is validated |
|---|---|---|
| Cell updates per second per core, starting with the R0 vertical slice | Flat arrays per variable | Manual vectorisation |
| Speedup from one to N threads | No allocations inside the time loop | GPU and distributed computing |
| Memory per cell and share of writes | One alias for the floating-point type | Adaptive or unstructured meshes |
| Interface opening time and responsiveness | Binary field transfer | Result tile pyramids |
| CI and build duration | Replaceable subprocess execution | Special allocators |

Record measurements by commit on the reference machine and read them as trends. Starting in D1, the runtime of physics checks in CI is the only blocking performance criterion.

## 11. Launching, tracking, and resuming

See the [launch instructions](lancement.md) and [progress tracker](etat.md).

1. Record work state in the plans, [progress tracker](etat.md), PRs, and evidence. Fresh sessions can resume independently.
2. A branch or open PR means in progress. A merged PR completes only the scope evidenced by that PR. Track outstanding qualification separately. A closed unmerged PR records deferral or abandonment with a reason. Without a branch or PR, an unstarted item is pending.
3. Resume a stalled draft PR from its branch and checked steps. Skip completed items.

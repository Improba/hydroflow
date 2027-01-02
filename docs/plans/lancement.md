# Launching and resuming work

> **Reference only.** The [current plan](README.md) replaces this document as working instructions.

> Status as of 30 December 2026. This is a practical guide. The plans define the work, its order, and the required evidence. The project owner chooses which agents to launch, which models to use, and how to sequence them. See the [roadmap](README.md) for phase order, the [conventions](conventions.md) for rules, and the [progress tracker](etat.md) for current status.

Start with the [feasibility and cost rules](conventions.md#feasibility-and-cost-before-implementation).
Check the last handoff and agree on the decision, budget and stop condition.
The role table is a list of options. Use one coordinator by default and
preserve independent verification when required.

## 1. Choices and requirements

| The project owner chooses at each launch | Required for reliable evidence |
|---|---|
| Number of agents and their models | The implementer does not set reference values, thresholds, or usability tasks |
| One agent per phase, workstream, or work item | An independent review uses a different model from the author in a fresh session |
| Which work runs concurrently | The engine author reads no third-party source code |
| How agents are launched and coordinated | Evidence is a reproducible artefact produced by a program |
| Whether to proceed directly to the next phase or stop after each phase | Every work item ends with cleanup and an update to the [progress tracker](etat.md) |

The roles and models in the plans and [conventions](conventions.md) are suggested defaults. They can be changed without editing the plans.

## 2. Before the first launch

These five prerequisites apply to every launch method. S0-5 checks them and records the result in the repository.

| Prerequisite | Purpose | If missing |
|---|---|---|
| GitHub API access for opening PRs, reading CI results, and merging | Each work item has a PR and merges when CI passes. Access comes from `GH_TOKEN` in the `.env` file in the parent directory of the clone, outside Git | Agents can push branches, but must report that they cannot open PRs or read CI |
| Fresh independent reviewer sessions | Review without the author’s context | Provide the permitted inputs to a new agent using another model |
| Docker available without confirmation | Third-party reference code, analysis tools missing from the machine, and the local scheduler | Defer dependent items and record the deviation in the closeout |
| Sessions that accept commands in the project directory without confirmation | Agents can proceed independently | Agents cannot proceed unattended |
| Reference machine powered on during long validation runs | It runs the long profiles | Resume validation at the next startup, one run at a time |

Keep development secrets in that `.env` file. Load it only when needed and keep its contents out of output, the repository, PRs, and logs. The token is personal and can access other repositories, so use it only for this repository.

## 3. Ways to launch

These approaches can be combined or changed from one phase to the next.

| Approach | What the project owner launches | When to use it |
|---|---|---|
| One coordinator per phase | One agent reads the phase plan, assigns work items to subagents, checks the gate, and writes the closeout | To run a full phase unattended |
| One agent per workstream | One agent each for science, data, technical trials, and product | For parallel R0 workstreams or closer oversight of one topic |
| One agent per work item | An agent for an item selected from the [progress tracker](etat.md) | For a sensitive item, a model trial, or direct control over sequencing |
| Orchestration | A tool that launches agents using a written scenario | For repetitive, well-scoped work, such as a series of trials |

In every case, agents have the guide, the phase plan, the [progress tracker](etat.md), and the PRs. Any launch method works with the existing plans.

## 4. Example launch instructions

For a whole phase:

```text
Lead phase <PHASE> in this repository. Proceed independently.
1. Read docs/plans/README.md, conventions.md, decisions.md, lancement.md, and then
   the phase plan. Read docs/plans/etat.md and inspect open PRs and Git worktrees.
2. Check the entry conditions. Report any that are missing.
3. Execute work items in plan order with the agents I specify or the proposed
   defaults. Parallelise only independent work within the resource budget.
4. When in doubt, use the default in decisions.md and record it. Leave reserved
   decisions to the project owner.
5. For each item, produce program-generated evidence, open a PR, clean up, and
   update etat.md.
6. At the end, check the gate, write the closeout, and clean up the phase. Finish
   with a ten-line report.
```

For one item, use “Complete work item `<LOT>` from `docs/plans/<phase>.md`. Read the guide, conventions, and [progress tracker](etat.md) first. Deliver the evidence and PR, clean up, and update the [progress tracker](etat.md).”

To continue across phases, add “When the gate passes, continue with the next phase in the guide, up to and including `<PHASE>`.” By default, the agent stops after the closeout.

## 5. Work that can run concurrently

Dependencies determine which items can overlap.

| Phase | Can run concurrently | Runs in sequence |
|---|---|---|
| S0 | Top-level files and the cleanup script | Machine and access inventory, bootstrap, checks, then remaining work |
| R0, wave 1 | Vertical slice, science, data access, tooling trials, and initial mockups | Work items within each workstream |
| R0, wave 2 | Validation corpus and thresholds, rendering trial, candidate sites, and detailed mockups | Synthesis, then gate |
| D0 to D2 | Ten D2 items merged. Keep D2-11 on hold | [Resume Studio last](conventions.md#studio-last) |
| D5 onward | Q12 alongside D5. D3 and D6 non-UI work after D5 or reviewed deferral | D6 technical review, D4a scientific review, D4b, final Studio integration |
| C1 | Entire phase alongside D2 | Starts after D1 closes |

The reference machine supports one long validation run at a time and limits how many agents can run simultaneously. Each agent works in its own Git worktree.

## 6. When an agent stops

| Situation | Action |
|---|---|
| The work is complete | Deliver the report. For a phase, use the plan's Closeout section |
| A mandatory case still fails after two time-boxed correction attempts | Stop dependent work, continue independent work, and report it. Keep thresholds fixed |
| A prerequisite from section 2 is missing | Continue independent work and record and report the deviation |
| A decision belongs to the project owner | Use the interim default in [decisions.md](decisions.md) |
| The session is interrupted | Resume as described in section 8 |

When unsure, apply the documented default, record it, and proceed.

## 7. Reporting to the project owner

- At the end of each phase, provide the plan's Closeout section with evidence, retained failures, threshold changes, defaults used, ideas left `under consideration`, and questions.
- When work stops, briefly report what is blocked and what continues.
- Keep item-by-item progress available in the [progress tracker](etat.md) and PRs.

The project owner can change a default, phase order, product catalogue entry, mockup, or choice of agents at any time. Changes take effect with the next work item. Address any merged work in a new item.

## 8. Resuming after an interruption

1. Start a fresh agent with the same instructions.
2. It reads the [progress tracker](etat.md), open PRs, and Git worktree list.
3. Skip completed items. For an item in progress, resume from its branch if it exists and the PR is in good standing. Otherwise, clean up the remains and restart the item.
4. Record the resumption in the [progress tracker](etat.md) and continue.

## 9. Maintaining the progress tracker

The [progress tracker](etat.md) has one line per work item in an open phase, with its status, PR, and evidence. Update it in each item's PR. At phase closeout, move those lines into the archived plan's Closeout section and add the next phase's items.

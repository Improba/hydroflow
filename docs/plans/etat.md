# Progress tracker

> **Reference only.** The [current plan](README.md) replaces this document as working instructions.

Read this first when [resuming work](lancement.md). Update each row in the corresponding PR.
Under [section 11 of the conventions](conventions.md), the states are `pending` before a
branch or PR exists, `in progress` for a branch or open PR, `complete` after merge and
`deferred` when a PR is closed with a reason. State explicitly if the work was abandoned.

## Handoff on 30 December 2026

Autonomous development is paused after consolidation. Keep Studio last.
On 2 January 2027 the owner lifted this rule for creating a study through to reading its results. See the [current plan](README.md).
When work resumes, start with the [feasibility review](adaptive-physics.md#feasibility-review-before-the-next-trial)
under [T11](decisions.md). Preserve previous measurements and failed
thresholds. No new campaign or production change is scheduled.

## Current phases

The owner moved all remaining Studio work to the end on 30 December
2026. [D5 closed with exceptions](archive/d5.md#13-closeout) on the same
date. [D3](d3.md) and [D6](d6.md) start independently on their non-UI scopes. See [the order decision](decisions.md#1-decisions-in-force-t).
[D2](d2.md) is on hold after ten merged items. Resume the draft,
including fresh usage evidence and the full gate, only after the
non-Studio work. The first demonstrator remains unqualified.

The [D1 closeout](archive/d1.md#13-closeout) records the missing transient comparison,
the failed M01 comparison and the [adaptive physics review](archive/d1.md#adaptive-physics).
Use the 2D reference for the fictional exercise. The complete gorge comparison missed 60 s on both targets.
On final integration, start Studio in Plan with optional Relief. Screen changes never select equations.
Verify both run fingerprints against the external fixture before scoring usability.
[C1 closed](archive/c1.md#13-closeout) on 30 December 2026 with local Slurm evidence.
No site cluster trial has been run. Rebuild the labelled scheduler image before the next offline software run.

See [D1 work items](archive/d1.md#work-item-history), [D0](archive/d0.md#13-closeout),
[R0](archive/r0.md#13-closeout) and [S0](archive/s0.md#12-closeout).

## Scaling

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| D5 entry | Record Studio deferral, review the plan and verify the reference GPU | D1, C1, D2-10 | complete | [#86](https://github.com/Improba/hydroflow/pull/86), device access only |
| D5-1 | [CPU baseline, capacity and branch decision](../../validation/reports/gates/d5/cpu-results.md) | D5 entry | complete | [#87](https://github.com/Improba/hydroflow/pull/87), full branch. Valley and CAP-1 open |
| D5 capacity | [Supplied valley and archive limits](../../validation/reports/gates/d5/valley-protocol.md) | D5-1 | complete | [#94](https://github.com/Improba/hydroflow/pull/94), [limits alone rejected](../../validation/reports/gates/d5/valley.md). Preserve production caps |
| D5-2 | [Freeze CPU comparisons and negative controls](../../validation/reports/gates/d5/agreement.md) | D5-1 full branch | complete | [#90](https://github.com/Improba/hydroflow/pull/90), no device trial yet |
| D5-3 | [Bounded GPU trial](../../validation/reports/gates/d5/trial-protocol.md) and architecture decision | D5-2 | complete | [#91](https://github.com/Improba/hydroflow/pull/91), [CUDA candidate only](../../validation/reports/gates/d5/transport.md) |
| D5-4 | [Reversible opt-in backend](../../validation/reports/gates/d5/resident-protocol.md) | D5-3 and Q12 disposition | complete | [#93](https://github.com/Improba/hydroflow/pull/93), [direct CUDA results](../../validation/reports/gates/d5/driver.md), CLI and API pending |
| D5-5 | [CLI and API execution target](../../validation/reports/gates/d5/execution-protocol.md) | D5-4 | complete | [#95](https://github.com/Improba/hydroflow/pull/95), [agreement and slowdown](../../validation/reports/gates/d5/execution.md) |
| D5 observation | [Lossless transfer trial](../../validation/reports/gates/d5/observation-protocol.md) | D5-5 product slowdown | complete | [#97](https://github.com/Improba/hydroflow/pull/97), [CPU wins both product pairs](../../validation/reports/gates/d5/observation.md) |
| D5-6 | Conditional distributed trial | Single-node exhaustion | deferred | No qualifying case at the [capacity review](archive/d5.md#13-closeout) |

## D3 and D6 technical work

[D3](d3.md) and [D6](d6.md) proceed independently after the D5 review.
A one-way horizontal replay cannot qualify an adaptive vertical closure.
Defer Studio changes, new screen trials and the alpha gate under T10.

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| D3-0 | Freeze and test a fixed fourfold horizontal zoom | D5 review | complete | [#99](https://github.com/Improba/hydroflow/pull/99), [cost target missed](../architecture/adr/fixed-zoom.md) |
| D3-1 | Specify one reach and a frontal interface | D3-0 decision | pending | |
| D3-2 | Freeze independent cases, admissibility and benefit tests | D3-1 | pending | |
| D3-3 | Check shared flux and unchanged D1 results | D3-2 | pending | |
| D3-4 | Implement and check a single reach | D3-3 | pending | |
| D3-5 | Transfer a one-way history with volume and return checks | D3-4 | pending | |
| D3-6 | Connect study contracts, service tools and trace provenance | D3-5 | pending | |
| D3-7 | Review technical evidence and compare full costs | D3-6 | pending | |
| D6-2a | Stage the Linux service and prepare installer trials | D5 review | complete | [#102](https://github.com/Improba/hydroflow/pull/102), [partial evidence](../../validation/reports/gates/d6/packaging.md) |
| D6-2 | Qualify native package trials and verify repeat builds | D6-2a | pending | Linux AppImage and Windows NSIS remain open |
| D6-4 | Produce a study summary with traceable sources | D6 technical entry | complete | [#100](https://github.com/Improba/hydroflow/pull/100), [CLI and MCP](../../validation/reports/gates/d6/summary.md). Studio pending |
| D6-5 | Record study-scoped agent activity | D6 technical entry | complete | [#101](https://github.com/Improba/hydroflow/pull/101), [local MCP activity](../../validation/reports/gates/d6/activity.md). Studio pending |
| D6-6 | Rehearse release builds and review Q12 by output | D6-2, D6-4, D6-5 | pending | |
| D6-1 | Freeze desktop usage missions before screen work | Final Studio integration | pending | |
| D6-3 | Integrate desktop and replay common studies | D6-1, D6 technical work | pending | |
| D6-7 | Check the exact alpha revision | D6-3 and applicable final gates | pending | |

## Unified physics research

[Q12 research](adaptive-physics.md) has no qualifying shared-state result at the D5 handoff. F-ADP-001 remains under consideration.
D2 stays on D1. [U4 rejected the fixed patch](../science/patch-trial.md#decision-on-30-december-2026).
Keep the reversible D1 backend. The fixed mixed response passed both probes but missed the cost target. After D5, D3 and D6 have separate
scopes. D4a follows the D6 technical review. See [the dependency rules](conventions.md).

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| U1 | Plan the adaptive hierarchy and test what a depth average loses | D1 | complete | [#71](https://github.com/Improba/hydroflow/pull/71) |
| U1a | Reassess the critical path before specialising the GPU | U1 | complete | [#72](https://github.com/Improba/hydroflow/pull/72) |
| U2 | Specify closures and freeze decision tests | U1a | complete | [#73](https://github.com/Improba/hydroflow/pull/73) |
| U3 | Compare vertical modes and cost before GPU specialisation | U2 | complete | [#74](https://github.com/Improba/hydroflow/pull/74) |
| U4 | Run a shared-state fixed patch and returning wave before D5-4 | U3 | complete | [#75](https://github.com/Improba/hydroflow/pull/75), hypothesis rejected |
| Q12-D | [Diagnose uniform dispersion](adaptive-physics.md#uniform-diagnostic) without reopening U4 | U4 | complete | [#76](https://github.com/Improba/hydroflow/pull/76) |
| Q12-B | [Bound uniform wave errors](adaptive-physics.md#uniform-wave-bounds) | Q12-D | complete | [#77](https://github.com/Improba/hydroflow/pull/77) |
| Q12-C | [Prospective uniform packet](adaptive-physics.md#uniform-packet-challenge) | Q12-D | complete | [#78](https://github.com/Improba/hydroflow/pull/78) |
| Q12-J | [Reflection at a sharp change of order](adaptive-physics.md#sharp-junction) | Q12-B | complete | [#79](https://github.com/Improba/hydroflow/pull/79) |
| Q12-H | [Test the higher wavenumber band](adaptive-physics.md#higher-wavenumber-packet) | Q12-C, Q12-J | complete | [#80](https://github.com/Improba/hydroflow/pull/80) |
| Q12-P | [Propagation across a finite enriched region](adaptive-physics.md#finite-region-with-two-transitions) | Q12-H | complete | [#81](https://github.com/Improba/hydroflow/pull/81), both placements rejected |
| Q12-L | [Diagnose cumulative phase on return](adaptive-physics.md#propagation-along-the-return-path) | Q12-P | complete | [#82](https://github.com/Improba/hydroflow/pull/82) |
| Q12-R | [Test one reduced vertical space](adaptive-physics.md#reduced-vertical-space) | Q12-L | complete | [#83](https://github.com/Improba/hydroflow/pull/83) |
| Q12-T | [Measure uniform cost](adaptive-physics.md#uniform-cost-at-matched-requirements) | Q12-R | complete | [#84](https://github.com/Improba/hydroflow/pull/84), savings on two packets only |
| Q12-F | [Check laboratory load eligibility](adaptive-physics.md#laboratory-load-eligibility) | Q12-T | complete | [#85](https://github.com/Improba/hydroflow/pull/85), no eligible score |
| Q12-S | [Test distinct vertical accuracy needs](adaptive-physics.md#spatial-need) on one launch | Q12-T | complete | [#88](https://github.com/Improba/hydroflow/pull/88), cost test warranted |
| Q12-E | [Measure the cost of the far request](adaptive-physics.md#cost-of-the-far-request) | Q12-S | complete | [#89](https://github.com/Improba/hydroflow/pull/89), uniform saving on the far request only |
| Q12-M | [Screen an energy bound at one fixed transition](../science/transition-bound.md) | Q12-E | complete | [#92](https://github.com/Improba/hydroflow/pull/92), [bound too loose](../science/transition-results.md) |
| Q12-N | [Direct fixed mixed response](../science/mixed-response.md) | Q12-M | complete | [#96](https://github.com/Improba/hydroflow/pull/96), [signals pass, cost fails](../science/mixed-results.md) |
| Q12 | Can the signed first moment identify phase on curved currents? | U1 | complete | [#103](https://github.com/Improba/hydroflow/pull/103), [phase ambiguity](../science/curved-shear.md) |
| U5 | Test output estimates and refusals for the D6 review | U4 | deferred | No qualifying shared-state result in [U4](../science/patch-trial.md) |

## D2

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| D2-1 | `usage` profile runner | D1, alongside all items | complete | [#50](https://github.com/Improba/hydroflow/pull/50) |
| D2-2 | Terrain import from file, provenance, and quality | D1 | complete | [#52](https://github.com/Improba/hydroflow/pull/52) |
| D2-3 | Public terrain data, caching, and bed assumptions | D2-2 | complete | [#58](https://github.com/Improba/hydroflow/pull/58) |
| D2-4 | Domain, probes, variants, estimates, and exports outside the UI | D2-2 | complete | [#59](https://github.com/Improba/hydroflow/pull/59) |
| D2-5 | Studio foundations and local service | D1, alongside D2-2 | complete | [#54](https://github.com/Improba/hydroflow/pull/54) |
| D2-6 | Preparing and launching a run in the Studio | D2-3, D2-4, D2-5 | complete | [#60](https://github.com/Improba/hydroflow/pull/60) |
| D2-7 | Reading results | D2-4, D2-5, alongside D2-6 | complete | [#62](https://github.com/Improba/hydroflow/pull/62) |
| D2-8 | Comparing and exporting in the Studio | D2-4, D2-7 | complete | [#64](https://github.com/Improba/hydroflow/pull/64) |
| D2-9 | Bounded MCP responses and execution plan | D2-4, D2-6 | complete | [#63](https://github.com/Improba/hydroflow/pull/63) |
| D2-10 | Examples, replay, and offline operation | D2-6 to D2-8 | complete | [#66](https://github.com/Improba/hydroflow/pull/66) |
| D2-11 | Usability runs, fixes, and guides | D2-1, D2-10 | in progress | [#69](https://github.com/Improba/hydroflow/pull/69), parked until final integration |

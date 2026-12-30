# Progress tracker

Read this first when [resuming work](lancement.md). Update each row in the corresponding PR.
Under [section 11 of the conventions](conventions.md), the states are `pending` before a
branch or PR exists, `in progress` for a draft or open PR, `complete` after merge and
`deferred` when a PR is closed with a reason. State explicitly if the work was abandoned.

## Current phases

[D2](d2.md) and [C1](c1.md) entered on 30 December 2026.
Caps expire on 27 and 6 January 2027 respectively.
The [D1 closeout](archive/d1.md#13-closeout) records the missing transient comparison,
the failed M01 comparison and the [adaptive physics review](archive/d1.md#adaptive-physics).
Use the 2D reference for the fictional exercise. Measure the gorge before committing to its runtime.
Start Studio in Plan with optional Relief. Screen changes never select equations.
Verify both run fingerprints against the external fixture before scoring usability.
C1 uses local Slurm. No cluster access has been requested.
The C1 gate is in progress on the integrated revision `6e57741`.

See [D1 work items](archive/d1.md#work-item-history), [D0](archive/d0.md#13-closeout),
[R0](archive/r0.md#13-closeout) and [S0](archive/s0.md#12-closeout).

## D2

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| D2-1 | `usage` profile runner | D1, alongside all items | complete | [#50](https://github.com/Improba/hydroflow/pull/50) |
| D2-2 | Terrain import from file, provenance, and quality | D1 | complete | [#52](https://github.com/Improba/hydroflow/pull/52) |
| D2-3 | Public terrain data, caching, and bed assumptions | D2-2 | pending | |
| D2-4 | Domain, probes, variants, estimates, and exports outside the UI | D2-2 | pending | |
| D2-5 | Studio foundations and local service | D1, alongside D2-2 | complete | [#54](https://github.com/Improba/hydroflow/pull/54) |
| D2-6 | Preparing and launching a run in the Studio | D2-3, D2-4, D2-5 | pending | |
| D2-7 | Reading results | D2-4, D2-5, alongside D2-6 | pending | |
| D2-8 | Comparing and exporting in the Studio | D2-4, D2-7 | pending | |
| D2-9 | Bounded MCP responses and execution plan | D2-4, D2-6 | pending | |
| D2-10 | Examples, replay, and offline operation | D2-6 to D2-8 | pending | |
| D2-11 | Usability runs, fixes, and guides | D2-1, D2-10 | pending | |

## C1

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| C1-1 | Local campaign contract and execution | Section 3 | complete | [#51](https://github.com/Improba/hydroflow/pull/51) |
| C1-2 | Deterministic Slurm batch generation | C1-1 | complete | [#55](https://github.com/Improba/hydroflow/pull/55) |
| C1-3 | Containerised Slurm on the reference machine | Section 3. Can overlap C1-1 | complete | [#53](https://github.com/Improba/hydroflow/pull/53) · [Probe](../../validation/reports/gates/c1/scheduler/README.md) |
| C1-4 | Submit, monitor, cancel, collect and replay | C1-2 and C1-3 | complete | [#57](https://github.com/Improba/hydroflow/pull/57) |
| C1-5 | Local API, MCP and campaign guide | C1-1 for adapters. Final guide examples require C1-4 evidence | complete | [#56](https://github.com/Improba/hydroflow/pull/56) |

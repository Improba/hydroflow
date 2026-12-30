# Progress tracker

Read this first when [resuming work](lancement.md). Update each row in the corresponding PR.
Under [section 11 of the conventions](conventions.md), the states are `pending` before a
branch or PR exists, `in progress` for a draft or open PR, `complete` after merge and
`deferred` when a PR is closed with a reason. State explicitly if the work was abandoned.

## Current phase

[D1](d1.md) entered on 29 December 2026. [Runner evidence](../../validation/reports/gates/d1/runner/README.md) is archived.
The [wet-bed checks](../../validation/reports/gates/d1/wet-bed/README.md) cover six cases.
The [shoreline checks](../../validation/reports/gates/d1/shoreline/README.md) extend coverage to dry fronts and oscillating basins.
The [friction checks](../../validation/reports/gates/d1/friction/README.md) cover the water column and all 200 random beds.
The [open and periodic boundary checks](../../validation/reports/gates/d1/boundaries/README.md)
cover all 19 smoke cases. The [restart checks](../../validation/reports/gates/d1/restart/README.md)
compare resumed fields, diagnostics and the archived A03 drift.
The [CPU worker checks](../../validation/reports/gates/d1/threads/README.md) cover bitwise replay and measured throughput.
The [interface checks](../../validation/reports/gates/d1/interfaces/README.md) cover hydraulic execution, discovery and mixed archives.
The [extended checks](../../validation/reports/gates/d1/evidence/README.md)
include the eight steady Córdoba experiments and regression archives.
[Transient evidence](../../validation/reports/gates/d1/evidence/scope.md)
remains insufficient for F-2D-008. The [prepared valley](../../validation/reports/gates/d1/evidence/site.md)
exceeded the provisional run budget. D2 must measure the smaller gorge option.
The [second-order trial](../../validation/reports/gates/d1/order/README.md) missed both wave timing criteria.
The reference solver and all previously registered case definitions remain fixed.
At D1 closeout, revisit [adaptive accuracy](../science/precision-adaptable.md)
under Q12 using the paired D1-9 outputs. Keep the 2D reference separate
from display choices and record which vertical effects remain unverified.
The [D0 closeout](archive/d0.md#13-closeout)
records software evidence and [work item history](archive/d0.md#work-item-history).
See also [R0](archive/r0.md#13-closeout) and [S0](archive/s0.md#12-closeout).

## D1 hydraulic verification

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| D1-1 | Connect the existing runner, add the stub control and start measurements | D0 and section 3 entry conditions | complete | [#37](https://github.com/Improba/hydroflow/pull/37) |
| D1-2 | Implement the wet-bed single-threaded kernel and study schema | D1-1 | complete | [#39](https://github.com/Improba/hydroflow/pull/39) |
| D1-3 | Add dry-front handling, positivity checks and sensitivity evidence | D1-2 | complete | [#40](https://github.com/Improba/hydroflow/pull/40) |
| D1-4 | Add closed-form Manning friction and zonal input | D1-3 | complete | [#41](https://github.com/Improba/hydroflow/pull/41) |
| D1-5 | Add boundary regimes, time series and periodic verification | D1-4 | complete | [#42](https://github.com/Improba/hydroflow/pull/42) |
| D1-6 | Add checkpoint/restart, runtime limit and diagnostics | D1-5 | complete | [#43](https://github.com/Improba/hydroflow/pull/43) |
| D1-7 | Parallelise and verify bitwise identity across core counts | D1-6 | complete | [#44](https://github.com/Improba/hydroflow/pull/44) |
| D1-8 | Connect the CLI, API and MCP to the shared model | D1-6, with final core-count integration after D1-7 | complete | [#45](https://github.com/Improba/hydroflow/pull/45) |
| D1-9 | Run full evidence profiles, establish baselines and measure the prepared site | D1-7, D1-8 | complete | [#46](https://github.com/Improba/hydroflow/pull/46) |
| D1-10 | Run the time-boxed second-order trial | D1-9 | complete | [#47](https://github.com/Improba/hydroflow/pull/47) |
| D1-11 | Implement and verify optional second order | Favourable D1-10 result, F-2D-004 `planned` and an agreed cap | pending | Closed under [O8](../architecture/adr/0014-second-order.md). No separate cap agreed |

## Later phases

The coordinator adds the work items for each phase when refining its plan at entry.

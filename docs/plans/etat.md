# Progress tracker

Read this first when [resuming work](lancement.md). Update each row in the corresponding PR.
Under [section 11 of the conventions](conventions.md), the states are `pending` before a
branch or PR exists, `in progress` for a draft or open PR, `complete` after merge and
`deferred` when a PR is closed with a reason. State explicitly if the work was abandoned.

## Current phase

[D0 foundations](d0.md) entered on 29 December 2026. The synthetic engine and run archive are available. Shared operations are available. The CLI, HTTP service and MCP tools are available. The browser list is available. The final installation and replay checks are in progress.
See the archived closeouts for [S0](archive/s0.md#12-closeout) and
[R0](archive/r0.md#13-closeout), including the [R0 work item history](archive/r0.md#work-item-history).

## D0 foundations

| ID | Work item | Depends on | Status | PR or branch |
|---|---|---|---|---|
| D0-1 | Workspace, domain model, and `rust` job | [R0 gate](archive/r0.md#13-closeout) | complete | [25](https://github.com/Improba/hydroflow/pull/25) |
| D0-2 | Study file and manifest contracts | D0-1 | complete | [26](https://github.com/Improba/hydroflow/pull/26) |
| D0-3 | Stub engine | D0-2 | complete | [27](https://github.com/Improba/hydroflow/pull/27) |
| D0-4 | Run directory storage | D0-2 | complete | [28](https://github.com/Improba/hydroflow/pull/28) |
| D0-5 | Use cases and subprocess execution | D0-3, D0-4 | complete | [29](https://github.com/Improba/hydroflow/pull/29) |
| D0-6 | Command line | D0-5 | complete | [30](https://github.com/Improba/hydroflow/pull/30) |
| D0-7 | Server and API | D0-5 | complete | [31](https://github.com/Improba/hydroflow/pull/31) |
| D0-8 | Local MCP | D0-5 and D0-7 for HTTP integration | complete | [32](https://github.com/Improba/hydroflow/pull/32) |
| D0-9 | Minimal frontend and `front` job | D0-7 | complete | [33](https://github.com/Improba/hydroflow/pull/33) |
| D0-10 | `logiciel` profile, parity, and first installation | D0-6 to D0-9 | in progress | `feat/lot/logiciel` |

## Later phases

The coordinator adds the work items for each phase when refining its plan at entry.

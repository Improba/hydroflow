# CPU capacity and timing protocol

The [D5 decision](../../../../docs/plans/archive/d5.md#measurement-rules) requires a
supported replay and an honest inventory of limits. Use the reference Intel
Core Ultra 7 155H on Linux, logical CPUs 0 to 21, at niceness 10. Run only
one long validation or timing process. No GPU or network is needed for the
measurements. Keep preparation, CLI wall time, integration and output costs
distinct. Record the toolchain and exact commit before timing.

## First refusal

Use an unmodified production release binary. Check the registered terrain
catalogue on the pinned valley footprint. Separately test a supplied study
on the same dimensions, with synthetic flat terrain. The second probe
isolates the application from the catalogue. It does not simulate the valley.
Test both the 240,000-cell study limit and the 24,000,000 cell-interval
limit at the boundary and immediately above it. A validation-only success
at the output limit cannot establish storage feasibility. Verify both
saved frames of the one-second lake control. Record the first rejection,
exit status and absence of an archive for every invalid request.

Account for the one-million-cell CPU case as a launch check and the
ten-million and hundred-million cases by explicit size bounds where the
same limit applies. A hypothetical 900 s cadence for a 24 h event gives
97 frames including the initial state. It is an illustration of storage
pressure. Do not assign predicted wall times to refused sizes, infer
hardware exhaustion or change safety limits in this work item.

## Four delivered inputs

Use the [bridge](../../../../data/examples/bridge/study.json) with each supplied
inflow and the [gorge](../../../../data/examples/reyran/README.md) with both
roughness values. Keep the terrain, boundary treatment, initial conditions,
duration, diagnostics and archive cadence fixed. Verify the canonical
resolved-study digests against [the D2 replays](../d2/examples/README.md).
The only allowed study difference in the scaling series is the requested
worker count. Preserve both input and binary digests in the freeze record.

1. From a clean local clone create separate locked release builds with
   default options and with `hydroflow-app/measure-output`. Use the same
   Rust toolchain, portable target and build options. Prepare the registered
   terrain offline and record preparation and verification time separately.
   Preserve the protocol digest externally before the first timed replay.
2. Run one ordinary CLI control per request at its delivered worker count,
   one for bridge, 22 for gorge. Then run each request with the instrumented
   worker in order 1, 22, 22, 1. Retain every observation, including misses
   and timeouts. Allow up to 3,600 wall seconds per invocation. No concurrent
   builds, browser replays or other scheduled measurements during timing.
3. Require the exact requested counts, complete status, full simulated
   duration, diagnostics, warnings, and D2 field inventory and digests.
   A mismatch or interrupted run stops the series. Investigate separately
   and preserve any partial record. Instrumentation must retain field parity.
4. Report both observations at each count and their median. Show the
   default CLI wall times separately and disclose instrumented overhead.
   Compute nominal updates from grid cells times accepted time steps.
   Divide by integration time and worker count for nominal throughput
   per worker. Parallel dry-face skipping differs from the serial path,
   so this ratio combines parallelism with changes in work performed.
   The 22 logical CPUs share physical cores. The ratio per worker cannot
   be interpreted as independent physical-core throughput.
5. Report maximum worker RSS divided by grid size, without inferring
   marginal allocation cost. Report observer and write times separately
   and keep the CLI wall denominator explicit. Retain unassigned overhead
   and the local-machine limitations. Do not claim a controlled thermal state.

## Decision

Compare the uninstrumented full archive wall times against the
[site budgets](../../../../docs/data/sites.md). Treat the bridge as a control.
For the 5 m gorge, use 60 seconds per variant. A miss remains a miss if
another replay is faster. Distinguish application refusal from the separate
[direct valley trial](../d1/evidence/site.md) and its 180 s budget.
Report the earlier interface observations only as historical evidence.
First display, the end-to-end human workflow and all Studio tests remain
on hold under T10.

Require positive evidence on every CAP-1 and example target for the
measurements-only branch. Retain a measured miss on a supported case
as a reason to run the full branch, subject to verified device access.
A blocked request alone cannot select distributed execution. The
[capacity rule](../../../../docs/plans/archive/d5.md#capacity-branch-of-d5-1)
governs inconclusive results. Never infer pressure-model speed from D1.

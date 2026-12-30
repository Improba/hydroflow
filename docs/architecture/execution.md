# Local execution

The [application crate](../../crates/hydroflow-app/src/lib.rs) supplies the
same synchronous operations to each host. The public adapters support
[hydraulic execution and restart](../contracts/resume.md) and the
[synthetic dummy model](dummy.md). Lists distinguish the two models.
The [evidence module](../../crates/hydroflow-app/src/evidence.rs)
embeds the same source documents for all three entry points.

## Inputs and comparison

`validate_study` checks JSON object keys before typed deserialization.
Decoding the original bytes preserves integer syntax and float round trips.
Validation also checks the grid, output schedule, units and model limits.
The returned error identifies a correction. Callers must never pass study
bytes through a generic JSON object before these checks.

Comparison uses verified frames of variables with matching quantities,
units and sampling. The grid, coordinate systems, UTC start and stored
time axes must match. Diagnostics include paired sample count, maximum
absolute difference, mean absolute difference and signed bias (right
minus left). The comparison reads one pair of frames at a time. It
rejects incompatible runs and differences that cannot be represented.

## Starting and following a run

Use a dedicated local directory that only trusted users can write.
The host fixes the root and the executable. `Application::local` resolves
`hydroflow-runner` alongside the host binary. Build both from the same
Git checkout and compiler. For a source export, pass the verified
40-character lowercase revision in `HYDROFLOW_BUILD_COMMIT` at build time.
The revision identifies the checkout, so use clean builds for evidence.

1. The host validates the study, acquires the launch lock and computes
   the digest of the resolved study. A fresh request gets a new ID.
   Reuse returns an identical queued, running or completed study for the
   same engine provenance. A continuation always receives a new ID and
   cannot satisfy a fresh study's reuse request. Failed or stopped runs
   do not prevent a retry.
2. The host writes a queued record under `.active/<id>/` and starts a
   supervisor thread. It returns the ID without waiting for completion.
   The supervisor starts the worker with only the run root and ID as
   arguments and clears its inherited environment.
3. The worker verifies the study hash and build identity, installs stop
   handlers and publishes the running state. It writes complete lines to
   the live event log and records the same progress and warnings in the
   [archive](../contracts/run-directory.md). Diagnostics go to `series.csv`.
4. The worker publishes the terminal directory. The supervisor reaps its
   own child and retires the transient files. `wait` bounds the caller's
   wait without cancelling the study. The final archive takes precedence
   in inspection and discovery.

The manifest records operating system, CPU architecture, CPU model where
available, toolchain, revision, allocated threads and stored field bytes.
It omits variable wall-clock measurements from deterministic artefacts.
Run timestamps measure elapsed time. The only permitted differences
when replaying identical studies in the same environment are the ID and
timestamps.

## Stops and unexpected exits

The D0 process path targets Linux. A queued cancellation skips execution.
For an active run the supervisor uses SIGUSR1 to cancel and SIGTERM to
interrupt. SIGINT also requests interruption. Stop markers allow another
local host to request a stop. The supervisor only signals its own unreaped
child. The PID file is for observation. The engine observes stops between
steps. A completed final step wins a race against a late request. Always
inspect the terminal state after requesting a stop.

A launch failure creates a failed record. On premature exit the supervisor
preserves the complete progress lines and records failure or interruption.
Incomplete staged fields are never promoted to verified results. An
unrecoverable storage error can prevent publication. The host and worker
hold shared locks while active. Inspection can recover a lost run only
after both locks are released. It keeps the old records under
`.active/.recovered-<id>` for diagnosis. This design assumes local
filesystem locking and atomic renames.

## Checks

`cargo test --frozen --profile ci -p hydroflow-app` covers input errors,
recovery, independent replay, comparison, signal delivery and process
cleanup. The [lifecycle tests](../../crates/hydroflow-app/tests/lifecycle.rs)
copy the resolved study to another directory and rerun after removing
the original inputs. See [D0 software parity](../../validation/reports/gates/d0/logiciel.md)
and [hydraulic restart checks](../../validation/reports/gates/d1/restart/README.md).
The [software profile](../testing.md#software-verification) compares hydraulic runs across all three entry points.

## Throughput trial for the fictional gorge

Measure the full 1,800 s exercise, including diagnostics and archive publication,
on the reference machine. Keep the 5 m grid, all cells, initial water, boundary
segments, binary64 operations, step limits and output schedule fixed. Retain the
60 s target per variant even on failure. Record host activity and requested
worker count. Separate exploratory samples under load from the final timing.

Compare any shortcut against the unmodified solver. Require identical field
bytes, physical step counts, balance and diagnostic values. Exercise a moving
wet front, isolated wet cells, near-dry layers, periodic and open boundaries,
interruptions and replay. Keep the existing serial calculation available as
a reference. Do not trade hydraulic accuracy for a faster demonstration.

The [CPU trial](../../validation/reports/gates/d2/throughput/README.md)
checks the dry-cell shortcut, worker diagnostics and exact archive replay.
The retained version exceeded the single-variant timing target.

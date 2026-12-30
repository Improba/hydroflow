# Restoring a hydraulic calculation

[Execution contract](../../../../../docs/contracts/resume.md) ·
[Diagnostics](../../../../../docs/contracts/diagnostics.md) ·
[Agent-led test output](proof.log)

## Interruption and field identity

Two Linux replays of a wet bed with a variable inflow sent a real
`SIGTERM` to the dedicated worker after the first scheduled output.
The interruptions landed on updates 66 and 64 of a 998-update run.
The two completed continuations matched their uninterrupted controls
on all 17 frames, 55 field artefacts, 287 diagnostic samples, diagnostic
maps and terminal summaries. The checks include the prefix already
written at interruption. The interrupted archives stay unchanged.
A run ID and the interruption time affect the checkpoint digest.

A separate 1 ms runtime test interrupted after the first update and
made further progress on the next invocation. The limit is cooperative.
The worker must finish the current step and publish the archive. The
clock and global update cap follow the original trajectory. The next
invocation gets a fresh wall-clock allowance.

The engine tests resume at every accepted step of a short channel
case and compare the binary64 clock, fields and cumulative balances.
They also cover a signal knot one representable time before an output,
stationary dry cells and exhausted step budgets. The application tests
reject changed bytes and mismatched provenance, retain a rejected inlet
diagnostic, account for backflow and distinguish cancellation from
interruption. A mixed archive test checks that the current synthetic
adapters cannot mislabel hydraulic runs.

## Closed basin

The exported [A03 input](../../../../cases/a03-conservation-volume/case.toml)
matches the serialized study digest in the independently scored
[boundary profile](../boundaries/smoke.json). The diagnostic observer
ran through all 500 accepted steps without scheduled output stops.
The initial and final volumes were 1,259.2 m³. The largest observed
absolute residual and minimum depth were both zero in this execution.
This one closed basin exercises neither open-boundary forcing nor
a universal roundoff bound.

## Reproduce

From a clean checkout use an empty `.work` directory. The log shows
the test output with compiler progress omitted. Each test invocation
used `--frozen --profile ci` in addition to the arguments shown there.
The export creates its file exclusively. Preserve any previous input
before replaying.

```sh
mkdir -p .work
cargo test --frozen --profile ci -p xtask --bin xtask export_water_column_for_diagnostics -- --ignored --nocapture
sha256sum .work/a03.json
cargo test --frozen --profile ci -p hydroflow-app --lib a03_diagnostics -- --ignored --nocapture
cargo test --frozen --profile ci -p hydroflow-engine --test restart
cargo test --frozen --profile ci -p hydroflow-app --test restart -- --test-threads=1 --nocapture
```

An abrupt kill can leave no checkpoint. Cross-machine identity,
different output schedules and different thread counts are outside
this replay. The full public resume workflow is still pending.

## Scientific replay

The clean executable sources at `c7934f6f23ecfea6a238977b2f0c5b9bfbe3cd05`
passed 19 [smoke](smoke.json), 23 [rapid](rapide.json) and 26
[standard](standard.json) cases. The standard run skipped L08 pending
thread support and excluded two drafts. The 26 results matched every
metric, study hash, trajectory hash and boundary balance of the
[previous standard](../boundaries/transpose/standard.json).
The wrapper, direct CLI verification and negative control in the
[local measurement log](../../../measurements.jsonl) retain their
[wrapper report](smoke-1.json), [direct report](xtask-1.json) and
[negative evidence](control-1.json). The worker throughput in the log
uses a synthetic workload.

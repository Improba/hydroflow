# Boundary replay after the first hosted timeout

The [first hosted check](https://github.com/Improba/hydroflow/actions/runs/52632766914/job/162875007719)
hit the 30 s smoke limit. The corpus step took 28.33 s. The first corpus
message within smoke appeared 7.31 s after starting that step. This run
had not completed the scientific checks at timeout. Keep the
[earlier measurements](../README.md) for comparison.

Cargo now keeps the same workspace feature set when building the corpus
and smoke binaries. The validation script continues to verify the source
digest. The CLI batches each trace record into a reusable buffer before
writing. The number of records and the byte layout stay unchanged.

## Guard for repeated budgets

On a repeated grid the engine can also share an update when all inputs
to the budget are identical. It compares all four flux components on
both transverse walls and on the interior face, including sign bits.
When any differs it expands the face arrays and checks the budget for
every cell separately. The [tests](../../../../../../crates/hydroflow-engine/src/solver2d/tests/repeat.rs)
inject an excess outflow on one wall at a time and check the failing
cell. Every open face still contributes individually to the gross volumes.

## Retained timing constraints

Both local stress runs pinned the complete check to logical CPUs 1 and
2 on one physical core. The timer included the negative controls. They
are additional contention checks, distinct from the hosted CI gate.

| Build | Elapsed | Evidence |
|---|---:|---|
| Before shared updates | 35.93 s | [Log](sibling.log), [report](sibling.json), [controls](sibling-control.json) |
| With guarded shared updates | 30.41 s | [Log](smt.log), [report](smt.json), [controls](smt-control.json) |

Neither stressed run satisfies 30 s under this CPU restriction. Two
intermediate local attempts overlapped engine file edits. The harness
correctly rejected differing source digests between the normal and
negative-control phases. The clean runs above supersede them.

## Replay of the optimized build

[Smoke](smoke.json) passes all 19 cases. [Rapid](rapide.json) passes 23,
[standard](standard.json) 26. The single L08 skip and two draft exclusions
in standard remain unchanged. At clean revision
`49ae379f67e4e1a43b9896f8197c0b3c88109e0b` all 26 passing standard cases
retain their metrics, study hashes, complete trajectory digests and
boundary balances. The rapid comparison also agrees with
[the original full-grid runs](../before.json).

With the normal host CPU allocation the single warm sample took 13.22 s
for the [wrapper](smoke-1.json), 13.39 s for the [direct run](xtask-1.json)
and 0.70 s for the [synthetic control](control-1.json). The [measurement log](../../../../measurements.jsonl)
distinguishes these samples from the synthetic worker throughput.
The hosted Rust job remains the authority for the 30 s limit.

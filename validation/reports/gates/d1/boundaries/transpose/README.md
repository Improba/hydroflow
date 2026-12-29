# Boundary replay after the second hosted timeout

The [second hosted check](https://github.com/Improba/hydroflow/actions/runs/52635412068/job/162883834247)
reached the 30 s smoke limit again. The corpus step ran in 219 ms.
Within smoke the first corpus check reported after 0.25 s. Removing the
redundant build solved only the startup issue. See the [earlier replay](../replay/README.md).

## What changed

- For a bitwise repeated state and bed between two reflecting walls,
  test the transverse discharge on every representative at every step.
  Only positive zero everywhere qualifies. The reflected low wall, interior
  and high wall then give the same four HLLC components, down to the
  sign of zero. The [derivation](../../../../../../crates/hydroflow-engine/src/solver2d/sweep.rs)
  and [direct comparisons](../../../../../../crates/hydroflow-engine/src/solver2d/tests/repeat.rs)
  cover the fast path. Other states still require separate wall evaluations.
- Schedule longer strips first without changing pair placement or
  report order. Show each case time in the CI log.
- Compile the application at optimization level 3 in CI. The observer
  and the generic time loop instantiated for it reside there.
  Keep all thresholds, steps, orientations, records and controls.

## Agent-led timing and verification

The elapsed time covers `python3 -B scripts/check_smoke.py` after a CI
build, with `taskset -c 1,2` restricting all work to two logical CPUs
on a single physical core. The two RAM trials used `TMPDIR=/dev/shm`.
The final configuration uses the normal temporary directory.
These are single observations. Hosted CI enforces the 30 s budget.

| Revision | Scratch | Elapsed | Evidence |
|---|---|---:|---|
| c0cd070 | Normal | 28.71 s | [Log](equiv.log), [report](equiv.json), [controls](equiv-control.json) |
| c0cd070 | RAM | 26.57 s | [Log](ram.log), [report](ram.json), [controls](ram-control.json) |
| 7fc46f5 | RAM | 12.06 s | [Log](optimized.log), [report](optimized.json), [controls](optimized-control.json) |
| 7fc46f5 | Normal | 13.06 s | [Log](host.log), [report](host.json), [controls](host-control.json) |

All four runs passed 19 cases and rejected 19 synthetic faults.
Each retained the metrics, input hashes, trajectory digests and
boundary balances of the [initial smoke run](../first.json).

The archived logs omit compiler progress lines containing local paths.
The timings start after the untimed build.

## Profile replay

At clean revision `7fc46f5863bf3f0267d08767984a2cbca636defb`, the release
[smoke](smoke.json), [rapid](rapide.json) and [standard](standard.json)
runs passed 19, 23 and 26 cases respectively. The standard run skipped
the worker-count check and excluded two drafts. Comparing the complete
set of 26 passing cases against the [previous standard](../replay/standard.json)
found no difference in any metric or run field apart from elapsed
execution and verification durations. This includes all 200 random beds.

With normal CPU affinity the warm wrapper took 5.52 s ([report](smoke-1.json)),
the direct run 5.62 s ([report](xtask-1.json)) and the synthetic negative
control 0.70 s ([report](control-1.json)). See the
[measurement log](../../../../measurements.jsonl) for the corresponding
synthetic worker throughput sample.

## Hosted scratch location

The [third hosted check](https://github.com/Improba/hydroflow/actions/runs/52637886409/job/162892040120)
used two workers. The hydraulic jump alone took 23.64 s, and the full
check reached its 30 s limit. The earlier host measurements do not
explain the difference between machines.

Keep the records in a private temporary directory. On GitHub prefer
`/dev/shm` if it has 1 GiB per worker plus 128 MiB free, with the
ordinary temporary area as fallback. The files are still flushed, synced,
read, hashed and verified in full. Retain reports on disk. Print child
user and system CPU time and separate CLI time including writes from
verification time. Paired checks can share a trajectory, so times
in the log are not additive.

In a local run of the hosted path at `6b3df2e`, the same two logical
CPUs took 13.69 s including the controls. All 19 results match
the initial smoke run. See the [log](scratch.log), [report](scratch.json)
and [controls](scratch-control.json). The change concerns the smoke
wrapper alone. The solver and verifier are unchanged.

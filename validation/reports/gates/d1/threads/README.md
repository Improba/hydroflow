# CPU worker identity and scaling

Agent-led verification on Linux at `1e54e90be6cd9dcf87db8dc8ec4bf1b88f5b4bc7`.
The engine author worked separately from the verifier and the timing agent.
Use the [determinism rules](../../../../../docs/architecture/adr/determinism.md)
to interpret same-machine agreement. The equations and frozen inputs are unchanged.

## Moving shore

The [rapid profile](rapide.json) runs the frozen L08 replay of the A11 basin
with 1, 2 and 8 requested workers. Each pool reports its requested size.
All three trajectories take 385 accepted steps. The verification program
compares the final interleaved binary64 values directly against one worker,
including signed zeros. It also checks the digest of the complete trace.
There are zero mismatches. The report retains the study digest, the case
and initializer digests, the trace and the final-state digest for each run.

## Reversing one reduction

The closed basin has no open boundary. Its time step depends on maxima.
Reversing the open-face sum cannot affect the depth in this test. The
[order probe](reversed.json) instead uses three consecutive blocks with
westward outflows 1, 2^-53 and 2^-53 in cubic metres per second. It first
checks that the two sums differ at a fixed step of 1/16 second. It then
compares one and eight workers and repeats with a private build that
combines blocks in reverse order. The physical traces must still match.

The outflow changes from 0.0625 to 0.06250000000000001 cubic metres. The
same identity function used in L08 accepts the unmodified pair and rejects
the altered ledger, separately from the frozen field metric. An earlier
version used a separate comparator. The independent reviewer rejected
that proof. Only the subsequent shared-comparator run is evidence here.

## Throughput on a dense wet grid

The [raw timing samples](scaling.json) cover 192 steps on 384 by 384 cells,
with three fresh processes per worker count in rotating order. All twelve
final states match byte for byte. The workstation offered 22 logical CPUs.
The median covers integration between the first and last observations.
It excludes startup, the terminal copy, hashing and file output.

| Workers | Seconds | Million cell updates/s | Speedup |
|---|---:|---:|---:|
| 1 | 3.824 | 7.40 | 1.00 |
| 2 | 1.879 | 15.07 | 2.04 |
| 8 | 0.557 | 50.80 | 6.86 |
| 22 | 0.437 | 64.85 | 8.76 |

The peak RSS includes process setup and output buffers. Actual performance
depends on CPU affinity, load, grid shape and output cadence. A smaller
or repeated grid can favour a single worker. These numbers do not predict
Reyran timings, cross-platform identity or GPU agreement.

## Replay

Run from the clean revision above after preparing the
[basin inputs](../basins/README.md) and caching locked dependencies.
The rapid profile writes the reversal record to stdout before the report.

```sh
cargo build --frozen --release -p hydroflow-app --example measure_threads
python3 -B scripts/measure_threads.py --target-dir target
scripts/validate.sh smoke
scripts/validate.sh rapide
scripts/validate.sh standard
```

The [measurement log](../../../measurements.jsonl) separates the hydraulic
benchmark from the synthetic runner timing. The latter includes a
[wrapper run](smoke-1.json), [direct run](xtask-1.json) and
[negative control](control-1.json).

The [smoke](smoke.json), [rapid](rapide.json) and [standard](standard.json)
profiles passed 19, 24 and 27 cases. Two drafts remain uncounted. All
26 previously passing cases agree with the [restart run](../restart/standard.json)
in every metric and run record after removing CLI and trace timings.
The small identity test adds one case. Passing these checks establishes
neither general model accuracy nor the reliability of a future adaptive
error estimate.

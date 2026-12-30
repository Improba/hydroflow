# Lossless transfers for the every-step observer

The [trial](observation-protocol.md) keeps the CPU default and the
binary64 CUDA calculations. The product still records every accepted
step for diagnostics, even between saved frames. CPU and CUDA agreement
remains subject to the [frozen limits](agreement.md).

## What moves across the bus

Each CUDA warp selects rows with any nonzero bit in depth or either
discharge. A single atomic reservation per participating warp supplies
a compact range. The row carries its original index. Indices let the
host restore the full array regardless of warp order. A bit test preserves
negative zero, tiny values and invalid values. The host clears previously
active cells before reconstruction. No tolerance defines emptiness.

The host resets the counter with the perimeter upload. The kernel
increments it. The summary download returns the count before the host
reads the selected rows. Each direction adds 32 bytes per launch.
These uploads and summaries use pinned memory. Field transfers reuse
the session's ordinary host row vector. Device storage rises by 32 bytes per cell
plus 32 bytes for the count. The dense path remains available to tests.
Initial and restored states can require a full read. When only the dry
clock advances, the previously observed state is still valid.

The [fully wet test](observation-wet.json) shows the tradeoff. Four
alternating pairs on a 137 by 71 grid took 23.26 to 24.16 ms dense and
25.98 to 26.68 ms compact for 100 steps, excluding setup. The median
paired penalty was 10.6%. The two paths downloaded the same number of
field bytes. Device buffers rose from 1,085,940 to 1,397,236 bytes.
This small test does not predict the cost for every wet grid.

## Complete product runs

The [first replay](observation-screen.json) at `b29a4bb` took 67.796 s.
It reproduced the dense CUDA archive comparison and beat 110.018 s,
the faster timed run in the [original experiment](execution.md).
This was the condition to rerun the comparison, not a CPU comparison.

All [six CLI studies](observation-gorge.json) passed the previously
fixed numerical limits. Each took 30,383 steps and saved 31 frames.
The maximum CUDA depth difference from the CPU reference was about
1.88 micrometres against a 1 mm limit. All three [CUDA archive comparisons](observation-equivalence.json)
reproduced the dense run's artefact hashes, diagnostics, warnings and
selected metadata. This comparison excludes run IDs and build revision.
A deliberately altered metadata record was detected.

| Run | First target | Six-worker CPU (s) | CUDA (s) | CPU / CUDA |
|---|---|---:|---:|---:|
| Qualification | CPU | 69.156 | 72.550 | excluded |
| First pair | CPU | 73.985 | 76.360 | 0.969 |
| Second pair | CUDA | 76.503 | 86.078 | 0.889 |

The compact path was faster than the archived dense CUDA times in both
orders. These are separate campaigns. The paired comparison with CPU
is decisive for the product recommendation. **CPU won both pairs** and
neither target met 60 s. Keep CPU as the default. Do not extrapolate to
whole-valley capacity, CAP-1, another device or another physics model.

The [20 execution controls](observation-controls.json) include CLI and
HTTP selection, request refusals and unavailable devices. In a separate
[180 s interruption test](observation-restart.json), SIGINT stopped
the CUDA run at 60.705 s of simulated time. After resuming, all 16 field
artefacts, maxima, series and diagnostics matched uninterrupted execution.
An unavailable device and a different build both prevented resumption.

## Numerical scope

The [17-case matrix](observation-matrix.json) ran from a clean clone
on the reference laptop. The [CPU replay](observation-cpu.json) and
[CUDA outputs](observation-gpu.json) passed all six standard cases
and all seventeen extended cases. The 34 qualification field digests
and complete case metadata matched the corresponding targets in the
[dense campaign](driver.json), including the explicit basin schedules.
Each timed field digest matched its qualification run. Identity here
is across implementations on the same target. Cross-target comparisons
use the original norms and limits.

| First target | Six-worker CPU wall (s) | CUDA wall (s) | CPU / CUDA |
|---|---:|---:|---:|
| CPU | 53.466 | 22.489 | 2.377 |
| CUDA | 55.248 | 20.588 | 2.684 |
| CPU | 50.324 | 22.315 | 2.255 |

These three additional pairs measure the gorge solver and sampled field
output. Median speedup was 2.377×. The qualification run downloaded
51,312,544 bytes of field data and 5,186,985,760 bytes of summaries
including counters. Those byte counts exclude product observers between
output times. This comparison omits process startup, the complete
diagnostics, checkpointing and final archive publication.

All 16 native checks passed, including dense comparison with moving
boundaries, signed zero, very shallow water, a partial block, retreat
and an empty payload. The comparison detected a deliberate field change.
An early dry-grid check caught four full reads instead of one.
The final session reuses the already observed state in that case. The
clock and callback checks remain active.

## Reproduction

Use the [original execution protocol](execution-protocol.md) at
`1c5d7f64a9817d02b3e9a84aebd9576425b21145`. Supply a separate empty
output directory for every trial. Keep the dense product qualification
from `cda8b0a`. After the six product runs, compare their CUDA records
against the preserved archive with the [comparison driver](../../../../scripts/software/observation_trial.py).

```sh
python3 -IB scripts/software/observation_trial.py compare \
  --dense "$DENSE/qualification-cuda" --product-run "$PRODUCT" --output "$FRESH"
```

Run the [native checks](../../../../accelerators/cuda/tests/observation.rs)
with the driver and compiler settings in the [guide](../../../../docs/guides/cuda.md).
The fully wet microbenchmark is an ignored test. Run it separately with
`--ignored --nocapture --test-threads=1`. Follow the [driver instructions](driver.md#controls)
for the 17 cases. Retain the local raw logs and per-case summaries.
Published results omit local paths and the device identifier.

## Release checks on the measured source

The [clean-checkout record](observation-checks.json) identifies the
reference host, build and report digests. The CPU checks passed all
19 smoke, 24 rapid and 29 ready standard cases. Two drafts remain outside
the standard count. The [13 comparison controls](oracle-controls.json)
reproduced the exact earlier receipt, including expected rejections.
All 23 oracle tests passed. The [software profile](../../logiciel.md)
took 857.930 s including the local scheduler and native execution checks.
This optional local validation remains outside GitHub CI.

# CPU baseline and D5 branch decision

**Take the full branch.** The current CLI passes the one-minute gorge
target on both variants. The earlier [supported CLI replays](../d2/examples/README.md#results)
missed it on both. The [rule fixed before timing](cpu-protocol.md#decision)
retains a measured miss even when a faster replay exists. The native
[device check](README.md) passed. Under [V11](../../../../docs/plans/decisions.md#2-current-defaults-v)
plan F-EXE-009 on CLI and API. Start with the D5-2 CPU comparisons.
No GPU speedup has been demonstrated.

## What was measured

Both generations used the same resolved studies, requested workers,
D1 engine source, saved fields and diagnostics. The [20-run record](cpu-timing.json)
identifies the release binaries, timestamps, case inputs, reference
digests, archive IDs, work and stage times. Every run passed parity.
The two revisions and execution environments differ. The earlier
workflow used a local container. The present run used a clean local
clone on Linux. These data do not isolate the cause of the variation
or establish a regression. The current CLI results alone would not
justify acceleration on the gorge.

| Plain CLI through archive publication | Workers | Prior d28d8d9 (s) | Current 24a2809 (s) |
|---|---:|---:|---:|
| Bridge | 1 | 0.923 | 0.645 |
| Reduced inflow | 1 | 0.894 | 0.621 |
| Gorge | 22 | 69.750 | 44.807 |
| Higher friction | 22 | 73.234 | 46.653 |

On the Core Ultra 7 155H the measured builds used logical CPUs 0 to 21,
niceness 10 and rustc 1.93.1. The released input generator rebuilt six
studies from the local cache in 3.20 s. Separate input verification took
0.76 s. Both are excluded from CLI times. The control builds took 35.40 s
and 36.97 s respectively for ordinary and instrumented release binaries.
These are build durations, with dependencies available offline. No
filesystem cache flush or controlled temperature was assumed.

## Scaling at unchanged field output

Times below are medians of both instrumented observations at each count,
in seconds. The record contains each pair, the setup, teardown, final
diagnostics, preparation, other worker time and wall through worker exit.
Updates are nominal million cell-steps per second per logical worker in
the solver. Memory is the median worker high-water mark divided by cells.

| Study | Workers | CLI | Solver | Observer | Archive | Archive / CLI | Updates | Bytes/cell |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Bridge | 1 | 0.639 | 0.126 | 0.016 | 0.480 | 75.0% | 8.87 | 3733 |
| Bridge | 22 | 0.667 | 0.104 | 0.032 | 0.510 | 76.5% | 0.49 | 5289 |
| Reduced inflow | 1 | 0.638 | 0.119 | 0.016 | 0.482 | 75.7% | 8.88 | 3763 |
| Reduced inflow | 22 | 0.654 | 0.090 | 0.028 | 0.513 | 78.4% | 0.53 | 5063 |
| Gorge | 1 | 427.046 | 378.513 | 44.994 | 3.137 | 0.73% | 19.27 | 405 |
| Gorge | 22 | 45.275 | 31.805 | 8.987 | 4.073 | 9.00% | 10.44 | 427 |
| Higher friction | 1 | 411.903 | 365.189 | 43.220 | 3.107 | 0.75% | 19.69 | 410 |
| Higher friction | 22 | 43.771 | 30.713 | 8.644 | 4.006 | 9.15% | 10.66 | 427 |

The paired median CLI speedups are 0.96, 0.98, 9.45 and 9.42 respectively.
For the solver alone they are 1.22, 1.32, 11.92 and 11.91. Parallel
[skipping of dry faces](../d2/throughput/README.md) changes the work
performed, and logical workers share physical cores. The small studies
spend most of their time writing. Archive time includes packing,
compression, metadata and checks, including streamed output excluded
from the observer column. CPU execution has no device transfers.
Peak worker RSS reached 102,518,784 bytes. The bytes per cell include
fixed costs and cannot predict the cost of adding cells.

At delivered counts the instrumented median CLI times were 0.99, 1.03,
1.01 and 0.94 times the corresponding single plain controls. This spread
includes ordinary run variation. It cannot isolate instrumentation overhead.

## Still open

The [capacity checks](cpu-capacity.md) rule out claiming the 180 s valley
target or the million-cell CPU target. The ten-million-cell GPU target
and the hundred-million-cell overnight target have no runtime evidence.
No real case has established single-node exhaustion. Keep F-EXE-010
under consideration. Review the separate capacity trial before raising
any limit. Retain the earlier [display evidence](../d2/examples/README.md)
as historical only. New first-display and ten-minute workflow checks,
including the final demonstrator, stay with Studio at final integration.

## Reproduction

Use a clean local clone at `24a280903cb43a5c5cac2b0430abc37be46274c9`.
Use the [registered cache](../../../../data/examples/reyran/README.md),
set `CACHE` to its absolute path and use a new output directory.
Preserve the protocol digest separately before launch. The fixed series
ran with no other scheduled local measurement or compilation.

```sh
mkdir -p .work
nice -n 12 cargo build -j 4 --offline --locked --release -p hydroflow-cli -p hydroflow-app
nice -n 12 cargo build -j 4 --offline --locked --release -p hydroflow-cli -p hydroflow-app \
  --features hydroflow-app/measure-output --target-dir .work/scaling-build
nice -n 10 python3 -B data/examples/reyran/prepare.py target/release/hydroflow "$CACHE" .work/reyran
nice -n 10 python3 -B data/examples/reyran/check_inputs.py .work/reyran
nice -n 10 taskset -c 0-21 python3 -B scripts/measure_examples.py prepare \
  --plain-bin-dir target/release --measured-bin-dir .work/scaling-build/release \
  --prepared-reyran .work/reyran --output .work/measure --threads 22 --timeout-seconds 3600
sha256sum .work/measure/protocol.json
nice -n 10 taskset -c 0-21 python3 -B scripts/measure_examples.py run --output .work/measure
```

From the reporting revision, set `RUN` to the absolute measurement
directory and `FREEZE` to the SHA-256 recorded before that run.
The [checker](../../../../scripts/research/check_scaling.py) independently
verifies the record against the D2 digests and derives both pairs and
medians. Output from a new launch has different identifiers and timings.

```sh
python3 -B scripts/research/check_scaling.py "$RUN/protocol.json" "$RUN/report.json" \
  --expected-protocol-sha256 "$FREEZE" | python3 -m json.tool --indent 2
```

The [per-commit log](../../measurements.jsonl) pins the published report,
setup, metrics and the separate smoke check on the same plain binary.
Raw traces, machine-local paths and the exact protocol remain outside Git.

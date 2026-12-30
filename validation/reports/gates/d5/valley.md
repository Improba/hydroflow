# Capacity of the supplied Reyran valley

**Keep the product safeguards.** Changing only the two hydraulic limits
allowed a fully wet study to start and then fail when publishing its
maxima. The [machine report](valley-capacity.json) retains the failure
and the [preregistered checks](valley-protocol.md). No product limit,
CPU algorithm, terrain coverage or scientific criterion changed.

## What failed

The production CLI rejected the supplied 600 by 1,600 coastal study
at 240,000 cells. The candidate admitted up to 960,000 cells and
57,600,000 cell-intervals. It rejected an extra row and, separately,
one extra interval on the target grid. Neither refusal created a store.
Both builds produced identical fields and diagnostics on the smaller
supported control.

The flat lake completed all 61 frames. Its three fields represented
1,405,440,000 bytes before compression and just 1,600,762 bytes in
gzip chunks. Its final maxima took 7,680,058 bytes. A one-second
fully wet case with alternating bed elevations and initial eastward
flow failed on the same grid. The worker reported that
`diagnostics/maxima.json` exceeded 33,554,432 bytes. The CLI reported
a worker exit before publication. Its generic warning alone would not
identify this cause. The failed run lacks normal completion timings.

The [two maxima arrays](../../../../crates/hydroflow-app/src/worker/diagnostics.rs)
contain 1,920,000 JSON numbers. The [32 MiB cap](../../../../crates/hydroflow-store/src/payloads.rs)
allows less than 17.48 bytes per entry, including separators. Size depends
on the values. A successful sparse flood cannot establish a safe limit
for a fully wet grid. Lowering the output frequency does not reduce
the number of entries in these maps.

## Supplied coastal study

The [converter](../../../../scripts/research/coastal_input.py) checks all
five [R0 file hashes](../r0/reyran-vallee-mer.json). It reverses rows
from south-first to north-first, preserves east and north signs and
widens the binary32 samples exactly to binary64. The study is a fictional
release on present-day IGN LiDAR HD terrain under Open Licence 2.0,
with an assumed coastal bed. See the [D1 site assumptions](../d1/evidence/site.md).
The supplied input leaves the [registered terrain refusal](cpu-capacity.md)
in place. It does not establish a new data source.

The one-hour request took 24,440,916 bytes of compact JSON. This exceeds
the generic [HTTP body budget](../../../../crates/hydroflow-server/src/lib.rs).
The CLI and worker read local files. A separate verification trace
has its own limits. These trials say nothing about large HTTP requests.

The one-minute trajectories at one and six workers matched on every saved
field byte, every maxima byte and all summary diagnostics. Both used 790
accepted updates. The worker count also changes dry-face processing, so
a single timing pair cannot isolate the effect of core count.

Both full one-hour runs completed 35,247 steps with 61 saved states.
The two runs matched on fields, maxima and summary diagnostics. Both
missed the 180 s budget on the experimental path.

| Six workers, seconds | First | Second |
|---|---:|---:|
| Solver | 149.732 | 156.571 |
| Observations excluding streamed output | 43.746 | 45.788 |
| Archive including streamed output | 19.270 | 19.756 |
| CLI through publication | 214.111 | 223.506 |

The stage rows omit setup, teardown and other overhead. The CLI
measurement uses the instrumented release build. It excludes preparing
the study and independently inspecting the completed archive. The two
archives each occupied 235,972,465 bytes, including 163,080,320 bytes
of compressed field chunks, 59,002,001 bytes for the resolved study
and 13,811,822 bytes for peak maps. Worker peak RSS reached
358,543,360 bytes. The other roughness, first display and total workflow
were outside this experiment. No supported whole-valley timing follows.

## Before changing admission

A future change must budget peak maps and checkpoint size together with
the initial study, workspace and output schedule. The [checkpoint encoder](../../../../crates/hydroflow-app/src/worker/checkpoint.rs)
writes three state arrays, history including three more grid arrays, and
the accepted times. The 128 MiB checkpoint cap and space for both parent
and resumed archives need their own interruption and replay checks.
Check bytes before allocating the full input, preserve the old supported
range, reject oversized requests early and exercise dense diagnostics.
Neither the earlier rejection nor the observed archive failure establishes
single-node exhaustion. Keep distributed execution under consideration.

## Reproduce

Use the clean measurement revision `bac128bac21fc4974a65c8da6c4c3cbe5bd656a5`
on Linux. Set `REFERENCE` to the directory of the five verified files.
Use cached locked dependencies, Git configured for local commits, a fresh
scratch directory and no other long run. The [driver](../../../../scripts/research/valley_capacity.py)
creates two detached local copies of `6242568`. The second gets an
unpublished local commit changing only the two validator constants.
The report includes both tree IDs, executable and source hashes and
the pre-run protocol digest. Local commit identities and times vary.

```sh
mkdir -p .work
taskset -c 0,1,3,6,8,10 nice -n 10 python3 -IB scripts/research/valley_capacity.py \
  --pin "$(git rev-parse HEAD)" --prepare-from "$REFERENCE" --output .work/valley
freeze=$(sha256sum .work/valley/protocol.json | cut -d' ' -f1)
taskset -c 0,1,3,6,8,10 nice -n 10 python3 -IB scripts/research/valley_capacity.py \
  --pin "$(git rev-parse HEAD)" --run-frozen "$freeze" --output .work/valley
```

The top-level `complete` flag describes collection. Read every attempt
and `limits_alone_sufficient` for the verdict. The Linux child high-water
mark and the worker's own peak RSS are separate observations. Neither
is the total concurrent allocation. Sizes count file contents rather
than allocated blocks or peak temporary storage. The agents retained
the raw inputs, logs and frozen protocol outside Git.

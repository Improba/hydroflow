# Q7 fixed horizontal zoom trial

**Neither placement met the cost requirement.** Both improved downstream
depth accuracy over the coarse run. Only the uniform fine grid qualified
as a baseline. The [paired medians](decision.json) were 1.0265 at 128 m
and 0.9262 at 160 m against a maximum of 0.80. Keep the uniform CPU path.
This [protocol](protocol.md) covers a single outgoing synthetic pulse,
two fixed cuts and a fourfold horizontal refinement on each axis.

## Results

The [scores](accuracy.json) compare [published samples](series.json)
directly with the [analytical solution](reference.json). E is the mean
normalised depth history error at the three downstream gauges. The
[timing records](requests.json) include preparation through publication.
Each ratio pairs timings from the same block.

| Request | E | Accuracy | Median seconds | Paired median vs F | Ratio MAD | Steps by solve | Peak sampled RSS, MiB |
|---|---:|---|---:|---:|---:|---|---:|
| C, uniform 1 m | 0.11225 | Fail | 0.4881 | | | 504 | 46.5 |
| F, uniform 0.25 m | 0.03091 | Pass | 2.5766 | | | 1908 | 147.8 |
| A, cut at 128 m | 0.05026 | Pass | 2.6508 | 1.0265 | 0.0109 | 504 + 2304 | 135.5 |
| B, cut at 160 m | 0.06328 | Pass | 2.3935 | 0.9262 | 0.0344 | 504 + 2253 | 113.5 |

C exceeded the 10% limit for depth, stage and discharge histories at
288 and 352 m and for all three peaks at 352 m. Both zooms cleared the
required improvement in E. A was slower than F in every pair. B was
faster in every pair, with a median saving of 7.38%. Both met the scatter
limit. These costs include trace I/O and extraction on the tested CPU.
They give no timing guarantee for other hardware or physical studies.

## Checks and adverse results

* The [storage and transfer audit](ledger.json) records extrema, margins,
  step counts and the six component histories by digest. Maximum absolute
  composite storage residuals were 3.64e-12 m³ for A and 1.82e-12 m³ for B.
  Costs include both complete solves. Only the receiver supplies storage
  for the overlap.
* [Adverse runs](adverse.json) include per-row reflected arrivals,
  failed D1 inlet states and first offending faces. The local wall runs
  stopped at 31.097 and 18.609 s. Their affected durations and volumes
  are lower bounds. Both discharge-only runs were ineligible from launch.
  Maximum stage discrepancies against uniform fine were 0.01426 and
  0.01160 m, respectively.
* [History mutations](mutations.json) were detected at both cuts,
  including the one-second rotation with unchanged total volume.
  [Synthetic controls](synthetic.json) include the hidden subcritical
  face, incoming shock, changed momentum, missing costs, mixed numerical
  publications and bad comparator tests.

## Offline verification

Run from the root of this evidence revision with Python 3.12. The
[reader](../../../../../scripts/research/zoom_report.py) checks the
[archive hashes](checksums.json), regenerates the analytical comparison,
checks the timed publication identities and cost decision, and rebuilds
the interval and cumulative ledger digests without a solver or NumPy.

```sh
python3 -B scripts/research/zoom_report.py
python3 -B scripts/research/zoom_report.py --ledger A
python3 -B scripts/research/zoom_report.py --ledger B
```

[Transfer A](transfer-a.json) and [transfer B](transfer-b.json) retain
one row per donor interval. Columns are end time, actual dt, common
depth and mass flux per width, donor velocity and applied normal flux,
receiver velocity and applied normal flux, then the list of actual
receiver step durations. The trace checks establish exact repetitions
across the width, zero tangent and zero source. The expanded JSON lines
give end time, width and records of component, removal, admission,
signed interval difference and cumulative difference in SI. For each
width, repeat the same record at all aligned offsets across the channel.
Each digest covers little-endian binary64 tuples of end time and the
four values, in the component order emitted, across all receiver steps.

## Measurement provenance

[Source and environment](provenance.json) pin the approved protocol,
D1 source, disposable instrumentation, binaries, lock, input generator
and raw JSON by SHA-256. Run identifiers in the retained records are
SHA-256 digests of the original identifiers. Each timed request has a
fresh store. The separate warm-ups and timed rows retain monotonic
nanosecond clocks, byte counts, steps, identities and process-tree RSS
samples at approximately 5 ms intervals. RSS is the largest observed
sum across processes and can count shared pages more than once.
The observer used CPU 0 and each measured worker used CPU 10.

The commands below record the original measurement on 30 December 2026,
with `python3` denoting the pinned environment. The clean trial revision
was `e52b341233cdcc870b9ac63ed0bb785338e38576`. The two-day guard
prevents a new trial after the deadline. The offline checks above have
no such dependency.

```sh
export CARGO_BUILD_JOBS=6 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
nice -n 10 taskset -c 0,1,3,6,8,10 python3 -B scripts/research/measure_nesting.py zoom --label audit --stage build
nice -n 10 taskset -c 0,1,3,6,8,10 python3 -B scripts/research/measure_nesting.py zoom --label audit --stage trial
```

After measurement, `python3 -B scripts/research/zoom_report.py --collect audit`
read the original scratch directory. It checked the source and build
pins, stock D1 equivalence, all published artefact and trace digests,
warm-up equality and timing receipts before packing these records.
The retained summaries allow replay of the scoring and ledger checks.
Rechecking all native field bytes requires the original scratch archives.

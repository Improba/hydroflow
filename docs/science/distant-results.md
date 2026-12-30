# The distant request costs less in a uniform calculation

The one-coefficient calculation took **28% less time than the cubic**
for a request that both satisfy at the far probe. It still fails the
near probe. The cheapest measured uniform option meeting **both**
requests was the cubic. No experiment here switched models in space.

## Agreement and accuracy

The [numerical qualification](../../validation/reports/research/distant-qualification.json)
reproduced the [analytical pattern](spacing-results.md) on the single
[preregistered grid](distant-cost.md). The largest discrepancy between
the physical-space solver and the independent discrete solution over all
saved cells was below 2e-13 in single-band units, against a 1e-10 limit.
This checks the numerical implementation. The continuous Airy solution
remains the accuracy target.

| Uniform space | Near elevation error | Near pressure error | Far elevation error | Far pressure error | Meets both requests |
|---|---:|---:|---:|---:|---|
| One | 1.536 | 1.497 | 0.02176 | 0.01558 | No |
| Reduced | 0.0792 | 0.0723 | 0.00131 | 0.00104 | Yes |
| Cubic | 0.0714 | 0.0639 | 0.00119 | 0.00093 | Yes |
| Quintic | 0.0622 | 0.0564 | 0.00112 | 0.00092 | Yes |

The table shows relative L2 errors for right-going elevation and raw
bed pressure. Eligibility uses all seven gates. At the near probe the
quintic elevation error is much larger than in analytical propagation.
The fully discrete experiment includes horizontal, time and observation
errors. This single grid cannot separate their contributions.

## Paired timings

The [24 receipts in the timing summary](../../validation/reports/research/distant-cost.json)
cover one warm-up per space followed by five rotating rounds. Medians
exclude warm-ups. Ratios compare elapsed times within each round.

| Space | Median wall time (ms) | Median one / comparator | One faster |
|---|---:|---:|---:|
| One | 505.150 | | |
| Reduced | 711.493 | 0.7144 | 5/5 |
| Cubic | 699.977 | 0.7207 | 5/5 |
| Quintic | 1000.254 | 0.5147 | 5/5 |

All comparators meet the far request. All three comparisons passed the
0.90 paired ratio and four-win rule. Each run wrote 352,532,488 bytes,
with exactly the work counts and field digest of its verified untimed
trajectory. The clock includes startup, computation and page-cache
writes on logical CPU 1 of the reference laptop. It excludes external
verification and durable storage. No invocation spent over half its
wall time outside child CPU execution. This check cannot exclude every
scheduling, thermal or storage effect. No other local campaign or build
was scheduled during the run.

This saving applies to an entire uniform periodic run for the distant
request. Multiplying it by a proposed coarse region's length would
ignore the global pressure solve, propagation across the region, matching
errors and transition cost. [U4 remains rejected](patch-trial.md#decision-on-30-december-2026).
U5 stays deferred. There is no new production capability.

## Reproduce

Run the [untimed qualification](distant-cost.md#reproduce-the-untimed-comparison)
at `07d4cfd`. Obtain independent review and keep its executable, face
diagnostics and traces. The [timing driver](../../scripts/research/time_distant.py)
at `fb3ca60` checks the reviewed qualification against the exact tracked
record. A new qualification has a different start time and may have
different hashes. In that case retain it separately, validate it and
pin the new reviewed record in a clean revision before timing.

From the timing revision, with the archived qualification at
`.work/qualification`, set `QUALIFIED` to its reviewed SHA-256. Use the
same environment as for qualification. The original freeze used the
work item start plus 48 hours as the explicit UTC deadline. For a new
experiment set `DEADLINE` before starting the trial.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 LC_ALL=C
driver=scripts/research/time_distant.py
python3 -I -B "$driver" --self-check
set -- --pin "$(git rev-parse HEAD)" --qualification .work/qualification \
  --qualification-sha256 "$QUALIFIED" --deadline "$DEADLINE" --archive .work/cost
python3 -I -B "$driver" "$@" --prepare
```

Preserve the printed digest externally as `FREEZE`. After independent
review, run the single batch with the same arguments.

```sh
python3 -I -B "$driver" "$@" --run --freeze-sha256 "$FREEZE"
```

From the reporting revision, reproduce the portable record with
`python3 -I -B scripts/research/distant_report.py .work/cost --freeze-sha256 "$FREEZE"`.
The complete machine-local freeze, receipts and warm traces stay outside Git.

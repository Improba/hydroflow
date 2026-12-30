# One interface exhausts the energy bound

The [specified sufficient bound](transition-bound.md) cannot certify the
joint request. The [controlled-rounding screen](../../validation/reports/research/transition-bound.json)
stopped at step 4,803, or 150.09375 s. A contribution from just one face
already exceeded the available near-probe elevation margin.

| Quantity at the 100 m probe | Value rounded for display |
|---|---:|
| Airy right-going history norm | 0.007936864 m |
| Cubic history error norm | 0.000566779 m |
| Remaining margin at the 0.35 gate | 0.002211123 m |
| Lower bound from that face and 592 remaining saves | 0.002211866 m |

The lower endpoint of the contribution exceeds the upper endpoint of
the margin by more than 7.42e-7 m. The [report](../../validation/reports/research/transition-bound.json)
retains the enclosures and the intermediate saved radii. The 170 m
probe did not trigger the early stop. No conclusion about a complete
bound for that probe follows.

The estimate accumulates absolute increments and allows the entire
energy error to concentrate at a point. It gives up cancellation and
directional information. This result rules out using that estimate for
this layout. It says nothing about whether an actual mixed solution
would pass. No mixed solve, timing, pressure qualification or deployment
decision follows. Keep the [uniform cubic control](distant-results.md),
the U4 rejection and the U5 deferral. A different estimate would need an
independent protocol before testing.

## Checks and reproducibility

The exact discrete modal solution defines the comparator. Binary64
controls contributed no values to the interval decision. They checked
all 4,804 visited endpoints, their differences and the two pairs of
833-sample histories. Their largest discrepancy was below 2.1e-14 in
single-band units. Local rational assembly gave the cross term −1/15
and diagonal 515/48. Both signs, constant increments, identical spaces,
the missing term, Fourier weights, threshold equality and unsupported
shear were checked.

The [first run](../../validation/reports/research/transition-refusal.json)
at `96ce2c8` refused a nonfinite enclosure before a decision. A general
power at the short carrier encountered an interval containing zero.
The reviewed correction uses interval multiplication for such squares,
checks all modal weights and guards both point norms. The layout, input
values, time cap and gates stayed fixed.

Use a clean checkout at the full `pin` in the report, Python 3.12.3,
NumPy 2.6.0 and python-flint 0.8.0 in a separate environment. Arb works
at 160 bits. Supply a new destination outside tracked files.

```sh
mkdir -p .work
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
taskset -c 10 nice -n 10 timeout 120 python -IB scripts/research/measure_transition.py \
  --pin "$(git rev-parse HEAD)" --output .work/measurement.json
```

The [driver](../../scripts/research/measure_transition.py) requires a clean
tree and unchanged design inputs. It records source hashes and versions.
The protocol has a two-working-day cap. The local cutoff was stricter,
24 hours from 30 December 2026 at 15:53 UTC.

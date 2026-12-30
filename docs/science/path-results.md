# Why the two enriched regions fell short

A [phase-only calculation](path-model.md) closely tracks the change in
returning elevation in both [failed layouts](region-results.md). It is
less accurate for pressure. Even extending this correction across the
entire distance between the probes leaves a substantial shortfall.
The next candidate needs to address the travel outside the region or
the dispersion of the underlying scheme.

This is a **retrospective diagnosis**. The signals were known, and an
exploratory calculation had already suggested the role of phase. The
calculation omits scattering and the response of the other branches.
Its conclusions about length apply only to the approximation.

## Compare histories

For each return the [report](../../validation/reports/research/path-results.json)
uses all 943 saved times and the original Airy reference including the
wall image. Divide the Euclidean norm of the error history by that of
the corresponding reference. The elevation is the left-going component.
The bed pressure includes both directions. The original limit was 0.35.

| Probe | Quantity | Cubic | Phase alone | Region 26 to 46 m | Region 22 to 42 m |
|---|---|---:|---:|---:|---:|
| D | Elevation | 0.51988 | 0.43725 | 0.43839 | 0.43846 |
| D | Pressure | 0.49363 | 0.41704 | 0.41920 | 0.41871 |
| U | Elevation | 0.72804 | 0.56485 | 0.56716 | 0.56730 |
| U | Pressure | 0.69886 | 0.56372 | 0.55504 | 0.55574 |

Similar error norms alone do not establish that the predictions agree
with the computed histories. Call the uniform cubic history B, the
phase prediction Y and the measured regional history M. The following
table compares the residual ‖Y − M‖ to both the reference norm and
the observed change ‖M − B‖. Ranges cover the two placements.

| Probe | Quantity | Residual / reference | Residual / change |
|---|---|---:|---:|
| D | Elevation | 0.00135 to 0.00196 | 1.60% to 2.31% |
| D | Pressure | 0.00956 to 0.00969 | 12.01% to 12.11% |
| U | Elevation | 0.00254 to 0.00296 | 1.47% to 1.72% |
| U | Pressure | 0.02896 to 0.02906 | 18.18% to 18.30% |

The residual includes all effects omitted by the approximation. It
cannot be identified with reflection or decomposed into independent
error shares. Reversing the sign of the phase change increases the
residual to between 1.97 and 2.03 times the observed change. At zero
length the prediction matches the archived cubic within `3.48e-13`
of the natural scales.

## What changing the length could do in this approximation

Let R be the reference vector and use Z and Δk from the
[derivation](path-model.md). For E(L) = ‖Y(L) − R‖ / ‖R‖, the reverse
triangle inequality gives

    |E(L) − E(l)| ≤ |L − l| ‖v‖ / ‖R‖,
    v(t) = Σⱼ |Z(t,j)| |Δkⱼ|.

Indeed each exponential changes by at most |Δkⱼ| |L − l|. Every
length lies within 1/32 m of a grid point when both endpoints are
included at spacing 1/16 m. Subtract the variation allowance from
the smallest sampled error. This bounds the effect of sampling length
in exact arithmetic. The numerical estimates below use binary64
without outward rounding. They are not certified interval bounds.

| Probe | Quantity | Lengths (m) | Sample minimum | Allowance | Estimated lower bound |
|---|---|---:|---:|---:|---:|
| D | Elevation | 0 to 28 | 0.40394 | 0.000351 | 0.40359 |
| D | Pressure | 0 to 28 | 0.38630 | 0.000343 | 0.38596 |
| U | Elevation | 0 to 56 | 0.49801 | 0.000358 | 0.49765 |
| U | Pressure | 0 to 56 | 0.50993 | 0.000331 | 0.50960 |

The main return has crossed the interval once at D and twice at U.
Use the full 28 m distance between probes as an upper limit per
crossing. No measured placement was selected from this calculation.
The error estimate remains above 0.35 across all four histories.
No bound on other physical layouts follows.

## Reproduction and scope

The [independent verifier](../../scripts/research/check_path.py)
integrates monomial products and applies the midpoint recurrence
one step at a time. It checks zero, nominal, reversed and maximum
lengths at both probes. Wavenumber differences and frequencies agree
within `9e-16` in the unit system. The largest history difference
is below `4.71e-13` of the natural scale.

In the [Q12-P environment](region-results.md#checks-and-reproduction)
use a fresh directory name without a suffix. The
[driver](../../scripts/research/measure_path.py) requires its sibling JSON
file and all eight probe archives to reproduce their frozen digests.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
mkdir -p .work
python -I -B scripts/research/measure_region.py --archive .work/baseline > .work/baseline.json
python -I -B scripts/research/measure_path.py --archive .work/baseline > .work/path.json
cmp .work/path.json validation/reports/research/path-results.json
```

This comparison has no new solver, cost, physical validation or
acceptance decision. Keep U4 rejected and U5 deferred. Before spending
another shared-state trial, challenge the cheapest uniform approximation
across both packets, including pressure and the return. The
[higher-band controls](detail-results.md#error-attribution) already
showed a material error even with the exact vertical structure.

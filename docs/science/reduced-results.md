# Two vertical coefficients pass three packet tests

The [reduced column](reduced-column.md) and the uniform quintic pass
every outward and return signal gate on all three packets. Both use
the same kinetic law. The reduced column ties the two shape coefficients
together in a fixed ratio, leaving just the discharge and one shape
coefficient. The cubic also uses two coefficients but misses the
higher-band and crossing-band returns.

The [prospective protocol](reduced-protocol.md) was frozen at
`ecab36579e5f47670d0bfbba2c8ccd9bd85d58a4`. Two experiments were already
known from earlier work. The [crossing packet](crossing-protocol.md)
adds 13 distinct frequencies and a new wall distance. No coefficient,
observation or limit was adjusted during the measurements.

## What the probes measured

The [full report](../../validation/reports/research/reduced-results.json)
retains each signal gate, both probe directions, and native field and
probe digests for 24 trajectories. The table shows the last return at
U. Each pair is the relative L2 history error in left-going elevation
and raw bed pressure. The limit is 0.35 for each.

| Packet | Cubic | Reduced | Quintic |
|---|---:|---:|---:|
| Lower band | 0.08279, 0.07220 | 0.09128, 0.08286 | 0.07179, 0.06449 |
| Higher band | 0.72804, 0.69886 | 0.32237, 0.31731 | 0.31860, 0.31309 |
| Crossing band | 0.38493, 0.36419 | 0.22871, 0.22799 | 0.21802, 0.21382 |
| Original U4 regression | 0.09462, 0.08580 | 0.09999, 0.09275 | 0.07975, 0.07347 |

- The reduced column improves the two more demanding returns over the
  cubic. It loses accuracy on the lower band and the regression. This is
  consistent with its [long-wave penalty](reduced-column.md). Keep the
  cheaper qualifying alternative per request in any future comparison.
- On the higher band the reduced column has little margin. The lag at
  the final return is 0.25 s. Its maximum spurious directional error
  across the six primary journeys is 0.01277 A against a limit of 0.03 A.
  The cubic misses both histories and the travel test on each return
  passage. On the crossing packet it misses both histories only at U.
- The additional U4 regression passes for all three uniform polynomial
  spaces. The [original mixed trial](patch-trial.md) used different
  spaces and remains rejected. No mixed transition was exercised here.

## Verification

The [native solution](../../scripts/research/reduced_motion.py) retains
both branches and evaluates the complete cell histories by Fourier
synthesis. The [independent calculation](../../scripts/research/check_reduced.py)
integrates the polynomial products by eight-point Gauss quadrature,
advances every midpoint step and sums all probe modes directly. The
first independent replay stopped at the lower-band periodic cubic
control. It had interchanged the averaging factors in the two rates.
With C = cos(kh/2), cell discharge q = C Q gives

    η̇ = −iκ q/C,        q̇ = −iκ C η/R.

Interchanging C and 1/C leaves the product of the rates unchanged.
A frequency check alone would miss this error. The original maximum
left-going discrepancy exceeded `9e-4` of the elevation scale. The
candidate, reference and acceptance criteria were unchanged. After
correcting the independent recurrence, the complete replay agrees to
within `6.93e-13` of the natural scales across every save and field.
The original comparisons agree within `3.12e-15`. Every deliberately
altered final pressure sample was rejected.

Independent review reproduced all trajectories and found that the
standalone column accepted a NumPy duration of zero as shear. A duration
in nanoseconds could also be converted to a wavenumber. Typed scalar
validation now excludes these inputs and retains integer and real
scalars. The run interface already excluded duration-valued shear.
The full experiment was repeated after this change.

Run the [driver](../../scripts/research/measure_reduced.py) in the
[reference environment](region-results.md#checks-and-reproduction)
from the repository root with a new archive directory. Any failed
consistency check stops the experiment. A signal failure remains in
the report. Each binary probe row uses the [same order](region-protocol.md#observations-and-decision)
as the finite-region screen.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
mkdir -p .work
python -I -B scripts/research/measure_reduced.py --archive .work/replay > .work/result.json
cmp .work/result.json validation/reports/research/reduced-results.json
```

## Decision

An end-to-end **uniform cost comparison** is now justified on these
requests. The Fourier replay uses the same number of propagating modes
regardless of vertical degree. Its timings would not measure the cost of
a physical-space pressure solve. Compare a native two-coefficient solve
with the three-coefficient solve at identical accuracy requirements.
Include the cubic on the requests where it passes. Establish the
benefit of a uniform reduction before considering any local enrichment.

The evidence is for linear waves over a flat, fully wet bed with known
zero shear. It does not cover arbitrary spectra. At κ = 6 the reduced
bed velocity has the wrong sign. Pressure at one point, moving vertical
detail, signed shear, wetting and drying, measured laboratory data and
cost still require their own evidence beyond these specific packet
tests. No production change, new U4 decision or U5 activation follows.

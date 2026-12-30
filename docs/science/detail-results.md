# When the extra vertical degree matters

The quintic meets the signal limits on the [higher-band packet](detail-protocol.md).
The cubic meets them on the outgoing journey but fails on the return.
Both passed the [lower-band packet](packet-results.md). The higher band
contains every Fourier index on this period between the two sufficient
wavenumber cuts. The [harmonic proof](wave-band.md) does not predict
relative errors at either probe. The return also runs beyond its horizon.

## Primary results

The [report](../../validation/reports/research/detail-results.json) uses the
protocol frozen at `29b2a440e344c1e2db8496fcca1c07de86007f6e`. Each pair
below gives the relative L2 history error in directional elevation and
in raw bed-pressure perturbation. Lag is the signed position of the
largest correlation on the saved time grid. The history limit is 0.35
for each quantity. The lag limit is one eighth of the carrier period.

| Geometry | Passage | Cubic errors | Lag (s) | Quintic errors | Lag (s) |
|---|---|---:|---:|---:|---:|
| Periodic | U outbound | 0.08172, 0.08788 | 0 | 0.03492, 0.03361 | 0 |
| Periodic | D outbound | 0.28584, 0.27576 | 0.125 | 0.12315, 0.11830 | 0.125 |
| Walls | U outbound | 0.08158, 0.08814 | 0 | 0.03485, 0.03350 | 0 |
| Walls | D outbound | 0.28572, 0.27135 | 0.125 | 0.12310, 0.12031 | 0.125 |
| Walls | D return | 0.51988, 0.49363 | 4.375 | 0.22597, 0.21570 | 0.125 |
| Walls | U return | 0.72804, 0.69886 | 4.500 | 0.31860, 0.31309 | 0.250 |

At both return probes the cubic fails the two history checks and the
travel check. No other primary gate fails. In particular its returning
peak amplitude ratio at U is 0.987. Judging the wave from this peak alone
would miss the history errors. The largest spurious directional errors
are 0.02902 A and 0.01202 A respectively, below 0.03 A. These are
reference-subtracted signals in **uniform** runs with no internal interface.

The carrier recurs in about 4.08 s. The maximum correlation can move by
a whole cycle when a narrow packet changes shape. The two large lags are
the prescribed scores, not measurements of envelope arrival delay. Do
not subtract a period. A control shifted by one rounded carrier period
passes the history check but [fails the travel check](../../validation/reports/research/detail-controls.json).

The [analytical return at U](../../validation/reports/research/detail-reference.json)
has already started at 259 s. The opposite image is present near the
end of the window. The scorer retains both when computing raw pressure.
The full-horizon raw elevation and pressure errors at U are 0.52255
and 0.50438 for the cubic and 0.23273 and 0.22689 for the quintic.
They use other denominators and are descriptive only.

## Error attribution

For the wall return at U, replace the indicated operators with their
continuous equivalents. Each row keeps the cell integrals and adjacent
cell observation. Values use the same norms as the table above.

| Replacement | Cubic errors | Quintic errors |
|---|---:|---:|
| Time | 0.64759, 0.61757 | 0.23268, 0.22772 |
| Horizontal space | 0.51102, 0.48170 | 0.08761, 0.08694 |
| Horizontal space and time | 0.42820, 0.39885 | 0.00099, 0.00132 |

The cubic still fails both histories with exact space and time. The
vertical approximation alone is sufficient to cause a miss here.
For the quintic the main remaining question is the horizontal and
temporal error. With exact vertical structure and the original grid
and time step, the errors are 0.31768 and 0.31249, close to the
quintic values. These experiments do not give additive error shares.
No diagnostic replacement qualifies a different production method.

## Reproduction and limits

The [native solution](../../scripts/research/detail_motion.py) retains
the original column functions, two travelling branches, wall image
and cell averages. The [independent calculation](../../scripts/research/check_detail.py)
uses integrated monomial products and applies a two-variable midpoint
recurrence at every step. Across all saves at U and D the largest
difference in the five fields is below `4.87e-13` of its wave scale.
Replacing all three operators recovers the analytical fields to within
`7e-14` on the same scales at every cell and save.

From the repository root in the same Python and NumPy environment
run the [driver](../../scripts/research/measure_detail.py) with a new
archive directory. It requires the two frozen reference reports and
the previous lower-band report to reproduce before candidate scoring.
It rejects missing or unsupported shear and tests altered pressure and
an omitted return against the independent calculation.

```sh
mkdir -p .work
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python3 -I -B scripts/research/measure_detail.py --archive .work/higher > .work/higher.json
cmp .work/higher.json validation/reports/research/detail-results.json
```

Binary files contain little-endian binary64 values in time-major order.
The four candidate probes use the [previous layout](packet-results.md#reproduction-and-decision).
For each geometry the reference file has 25 columns. Time precedes
elevation, discharge and pressure. For each field store the right and
image signals in that order. Each signal contains real U,D and imaginary
U,D values. Subtract the image for discharge. The regression directory
uses the previous format throughout.

The distinction between the two degrees warrants a local test. It gives
no evidence yet that the quintic is needed only in a small area.
A finite region has two interfaces. It must meet the return criteria
at both placements, close the balances and beat the cheapest qualifying
uniform run at matched output. The [U4 rejection](patch-trial.md) stands.
No laboratory validation, automatic choice or engineering accuracy
guarantee follows from these synthetic limits.

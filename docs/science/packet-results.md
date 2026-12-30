# Uniform waves on the second packet

Both the cubic and quintic meet every [signal requirement](packet-challenge.md)
in this experiment. The [first fixed patch](patch-trial.md) still failed.
No transition, adaptation or solver timing was tested here.

## What was measured

The [reference and scorer](packet-challenge.md#replay) were frozen at
`9dc3743ab11434b19d63ead7d01a779633b41b90` before the candidate replay.
Both clean and all five adverse controls behaved as required. The spectrum
is different and narrower than the first packet. It excludes the first
packet's shortest waves. The return runs to 240 s, exceeding the 224 s
[uniform harmonic proof](wave-band.md). That proof does not cover point
histories with cancellation or wall images at either duration.

The [machine report](../../validation/reports/research/packet-results.json)
gives the following relative L2 errors, rounded to five decimal places.
Elevation is directional. Pressure is the full bed perturbation.

| Geometry | Passage | Cubic elevation | Cubic pressure | Quintic elevation | Quintic pressure |
|---|---|---:|---:|---:|---:|
| Periodic | U outbound | 0.00845 | 0.00787 | 0.00736 | 0.00680 |
| Periodic | D outbound | 0.03050 | 0.02772 | 0.02654 | 0.02442 |
| Walls | U outbound | 0.00846 | 0.00789 | 0.00737 | 0.00681 |
| Walls | D outbound | 0.03051 | 0.02788 | 0.02655 | 0.02484 |
| Walls | D return | 0.05635 | 0.05138 | 0.04905 | 0.04529 |
| Walls | U return | 0.08279 | 0.07220 | 0.07179 | 0.06449 |

The largest spurious directional error was below 0.00114 times the
launch amplitude, against a limit of 0.03. Each passage maximised
correlation at zero saved lag. The spacing of 0.125 s leaves smaller
delays unresolved. The resolved histories still differ.

The return windows cut into the incoming packet. The U return begins
with a left-going signal already about 72% of its in-window absolute
peak. The full reference includes the overlapping image. As an additional
check, over the complete 240 s at U the raw elevation and pressure
relative errors are 0.05576 and 0.05146 for the cubic and 0.04917 and
0.04614 for the quintic. These descriptive values use a different
denominator and include both directions. No claim follows about an
isolated return outside its window.

## Independent calculation

The [native replay](../../scripts/research/challenge_motion.py) uses the
[original column functions](../../scripts/research/uniform_packet.py).
At each mode take the speed `u = 1/sqrt(R)`, `θ = k Δx/2` and Airy
speed c. The two midpoint branches have launch weights
`(1 ± c/(u cos θ))/2` and cell eigenvectors `(1, ±u cos θ)`.
Apply the native bed gain to the elevation amplitude. The inverse real
Fourier transform includes the half-cell phase and the integration
factor. Cell i pairs with cell `N−1−i` on the full period to impose
the even or odd wall extension.

The [second calculation](../../scripts/research/check_challenge.py)
assembles the vertical energy using eight-point Gauss quadrature and
endpoint-zero odd polynomial corrections. It advances the two modal
variables by solving the midpoint equations at every step and evaluates
the two probes directly. The [driver](../../scripts/research/measure_challenge.py)
compares all five fields at both probes and all saved times with values
observed from complete cell arrays. The largest disagreement is below
`3.6e-13` of the natural scale. This measures agreement on the discrete
equations. The table above measures disagreement with Airy theory.

The driver requires explicit zero shear, checks the initial state against
the analytic launch, and detects an altered pressure sample and an omitted
return. The [original regression](uniform-packet.md) and its input data
stay unchanged.

## Reproduction and decision

Use Python with NumPy as for the [original diagnostic](uniform-packet.md).
Supply an unused archive path. The driver checks the two frozen reference
reports before evaluating the columns. For byte comparisons use the same
numerical environment.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python3 -I -B scripts/research/measure_challenge.py --archive .work/probes > .work/result.json
cmp .work/result.json validation/reports/research/packet-results.json
```

The four files `O3.bin`, `W3.bin`, `O5.bin` and `W5.bin` are little-endian
binary64 records, one per save. Each contains time then the U,D pairs
for elevation, discharge, pressure, right-going and left-going elevation.
Native cell digests use time-major order, with x increasing within a row.
`O-reference.bin` and `W-reference.bin` preserve both complex elevation
signals on the full cadence. The nine binary64 columns are time and four
U,D pairs in order of right real, right imaginary, left real and left
imaginary. The driver reads both files back and checks the complex values
and times exactly before computing the candidate scores.

The cubic already meets this request. A future transition must therefore
compete with it as well as the quintic, using actual equal-output costs.
The smaller quintic error here cannot by itself justify a patch. Investigate
a conservative common-state transition and seek an independently specified
case requiring extra detail before considering a new prospective U4 trial.
No physical validation, cost advantage or general accuracy bound follows.

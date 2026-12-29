# Steep-bed and dry-cutoff threshold evidence

The four cases retain their draft status for independent review. This report uses the
first-order Cartesian research oracle, analytical references and the qualified local
TELEMAC-2D 9.1.2 image. It precedes all D1 engine runs.

## L03. A 4 mm film on a 21% slope

For the uniform inlet depth `h0` and discharge `q`, set
`E0 = h0 + q²/(2 g h0²)`. For position `s`, solve
`h + q²/(2 g h²) = E0 + S s` below the critical depth `(q²/g)^(1/3)`.
The inlet Froude number is 2.524. The outlet depth is 0.000561699 m.
The bed step exceeds inlet depth on the first three grids. Near the outlet it
exceeds the local depth on every grid.

With `K = q²/(2g)`, the integral of depth over a cell is the difference
of `h²/2 + 2K/h` at its two end depths, divided by `S`. Divide again
by the cell length for the reference average. The largest Bernoulli head
residual at the ends is 5.56e-16 m, and the largest discrepancy against
16-point Gauss-Legendre integration of the pointwise root is 8.00e-16 m.
The headerless CSVs store `s_center_m,h_average_m` for the five grids.
The 800-cell reference is stored in two files in longitudinal order. The inlet is
supercritical for both the face and the adjacent cell. The oracle checks
this throughout the run. The outlet uses the copied state with the model's
open-face slope correction. [Bernoulli source, §5.3](https://www.igpm.rwth-aachen.de/Download/reports/noelle/2017.ChenNoelle_SINUM_M105307_newHR.pdf)
and [L03 oracle outputs](l03.json).

The ceilings are 1.5 times the nominal oracle error, rounded upward to
two significant digits. The measured L1 is the largest depth L1 over
four rows and both axes. Both structural controls exceed every ceiling.
The signed margins here are the ceiling minus the comparator error.
All values are in m². [Case](../../../../cases/l03-lame-mince-forte-pente/case.toml).

| Cells | Oracle nominal | Ceiling | Margin to nominal | Oracle Audusse | Oracle without open-face slope | TELEMAC default | Margin to TELEMAC default |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 50  | 4.756e-5 | 7.2e-5 | +2.444e-5 | 3.246e-3 | 1.748e-4 | 3.841e-3 | -3.769e-3 |
| 100 | 2.542e-5 | 3.9e-5 | +1.358e-5 | 2.544e-3 | 8.705e-5 | 2.723e-3 | -2.684e-3 |
| 200 | 1.322e-5 | 2.0e-5 | +6.784e-6 | 1.673e-3 | 4.342e-5 | 1.718e-3 | -1.698e-3 |
| 400 | 6.749e-6 | 1.1e-5 | +4.251e-6 | 9.083e-4 | 2.168e-5 | 9.233e-4 | -9.123e-4 |
| 800 | 3.412e-6 | 5.2e-6 | +1.788e-6 | 4.267e-4 | 1.083e-5 | 4.330e-4 | -4.278e-4 |

The independent solver uses first-order HLLC on a triangular nodal mesh.
Each comparison square contains two triangles. The planar bed is prescribed
at vertices. Triangle integration projects affine depth to the exact
Cartesian footprints. The input field is uniform and the output at time
zero matches it. The default reconstruction retains the prescribed inlet
depth and velocity at the final time in both axes on all five grids.
The largest relative difference between a final row-mean discharge and
the prescribed inlet discharge is 8.40941e-5. Its depth error exceeds
each candidate. Raising the ceilings to its error level would
also accept both structural controls. Disabling the bed force entirely gives
9.066e-3 m² on each grid. Review is needed for an oracle-based
ceiling where the third-party output gives a discrepant comparison.
[Default reconstruction measurements](telemac-audusse.json).

The alternative TELEMAC hydrostatic reconstruction is documented for
steep and shallow flow. Its output changes the inlet nodal depth and
velocity on the two coarsest grids even with the same boundary input codes.
Its estimates also exceed the ceilings. The archived runs retain the
inlet and outlet observables in both axes. [Alternative reconstruction measurements](telemac-chen-noelle.json),
[TELEMAC option documentation](https://www.opentelemac.org/index.php/documentation/feature-log/217-new-features-of-telemac-2d-version-7-2),
[qualified image](../code-tiers/telemac/README.md).

## L04. Discrete Manning balance on the periodic inclined plane

At a periodic seam, copy the state at the opposite end and offset its bed
by the full domain fall (`+S L` at the upstream end, `-S L` downstream).
The limiter uses the adjoining periodic bed differences. Every face of
the affine plane has the same bed difference. For uniform depth and
velocity the nominal reconstruction retains the depth, and the opposing
mass fluxes cancel. The face corrections add `g h S` to longitudinal
discharge per unit time. Side walls reflect zero normal velocity and the
transverse discharge remains zero. Manning friction at fixed depth then
gives the scalar update

```text
u_n = h^(2/3) sqrt(S) / n
a = g S
b = u_old + a dt
u_new + (a dt / u_n²) u_new² = b
u_new = 2 b / (1 + sqrt(1 + 4 a dt b / u_n²))
```

Evaluate this root from rest with the oracle's accepted time increments
and compare every cell of both orientations after each step. The largest
relative depth and velocity discrepancies are 2.07e-14 and 2.26e-14.
The nominal transverse velocity is zero. The Audusse velocity discrepancy
reaches 0.847, while its depth remains uniform to roundoff. Rounding
`10 × 3662 × eps64` up to a power of ten gives the 1e-11 arithmetic
allowance. This check is an exact invariant in real arithmetic.

The continuous uniform solution is `u(t) = u_n tanh(a t/u_n)`. For
the discrete updates, the unique nonnegative root lies between
`u_old` and `u_n` whenever `0 <= u_old <= u_n`. If
`e = 1 - u/u_n`, subtract the update from the exact fixed point to obtain
`e_new = e_old / (1 + (a dt/u_n) (1 + u_new/u_n))`. With no intermediate stopping times, the first step from rest is
`D = CFL dx / (2 sqrt(g h))`, which is less than 100 s on all eight grids.
Writing `lambda = a/u_n`, the dimensionless first velocity is
`v = 2 lambda D / (1 + sqrt(1 + 4 (lambda D)²))`. The discrete velocity
increases toward `u_n`, so later steps satisfy
`dt <= D' = CFL dx / (2 sqrt(g h) + u_n v)`. Concavity of
`log(1 + lambda dt (1 + v))` on this interval gives
`e(t) <= (1 - v) exp(-(t - D) log(1 + lambda D' (1 + v)) / D')`.
At 100 s the maximum is 1.091e-12 at ratio 20. Adding the unrounded
binary64 allowance of 8.132e-12 gives a bound below the 1e-11 terminal
ceiling. The observed terminal row deviation is 6.167e-13, versus 0.842
with Audusse. The old imposed-level experiment
failed under different inputs and remains archived. A TELEMAC setup with
the specified periodic bed offset has not been established.
[Scalar recurrence results](manning.json), [L04 oracle outputs](l04.json),
[historical failures](../seuils/README.md).

## L05. Sawtooth under-resolution

Sample the same continuous sawtooth and ramp at cell centers on the two
grids. Wrap the perturbation periodically and apply the full mean-slope
fall to ghost bed elevations. Starting from rest keeps the same initial
mean depth for both grids. At 80 s take the signed mean longitudinal
discharge along each row, and divide each coarse row by its matching
fine row in the same orientation. Select the maximum absolute deviation
from one, retaining each ratio for interpretation. A zero denominator or
nonfinite value invalidates the run. The fine grid is a numerical
reference for this test. The 80 s comparison is a timed snapshot.

| Amplitude over depth | Nominal coarse mean (m²/s) | Nominal fine mean (m²/s) | Nominal ratio | Audusse ratio |
| ---: | ---: | ---: | ---: | ---: |
| 0.5 | 0.0965107 | 0.0589244 | 1.63787 | 1.62968 |
| 2 | 0.0163083 | 0.00220673 | 7.39024 | 7.45437 |

Within each run every row and both orientations have the same mean.
The archived grid and row series cover the nominal and Audusse variants.
The [full control sweep](l05-controls.json) also removes Manning friction
and omits the periodic bed shift, one fault per run. Without the shift,
the coarse and fine mean discharges fall to 5.679e-9 and 2.662e-6 m²/s for
amplitude 0.5. At amplitude 2 the coarse mean reverses to -4.708e-5 m²/s,
while the fine mean is 7.436e-6 m²/s. The signed ratios expose this reversal,
and the small positive denominators show why absolute discharges are retained
alongside a relative metric. Without friction, the smaller-amplitude coarse
mean rises to 3.403 m²/s and its coarse-to-fine ratio reaches 53.39.
The [control replay patch](l05-controls.patch) recovers the first run's exact
script from the current replay. Apply it only to a disposable replay copy.
The case inputs and the nominal and Audusse measurements are identical to
the pinned reference.

The separate [T6 study](../schema-2d/depart-reconstruction/DEPARTAGE.md)
documents a transient coarse solution at the larger amplitude. A third
party with this shifted periodic boundary is needed to freeze an
error-level threshold. [L05 oracle outputs](l05.json).

## L06. Momentum-only dry-depth cutoff

For Ritter, compare depth with the A06 cell averages at 6 s, reducing
across the same rows and orientations. For Thacker, compare depth with
the A11 cell averages after one period, integrating every 100 × 100 grid
cell. Use the same binary64 inputs and vary the momentum cutoff only.
For each reference, the metric is the larger relative change from the
baseline L1 error of the two alternate cutoffs. The baseline must be
finite and positive.

| Cutoff (m) | Ritter L1 (m²) | Thacker L1 (m³) |
| ---: | ---: | ---: |
| 1e-9 | 1.845550e-4 | 1.792086e-2 |
| 1e-6 | 1.863135e-4 | 1.789533e-2 |
| 1e-3 | 1.148321e-3 | 1.816156e-2 |

The relative spreads are 5.16338 for Ritter and 0.0148774 for Thacker.
Audusse gives the same Ritter spread on the flat bed and increases the
Thacker spread to 0.0811079. A 5% pressure gain changes the spreads to
4.32493 and 0.0165271. No common acceptance margin is established.
[L06 oracle outputs](l06.json).

TELEMAC's `MINIMUM VALUE OF DEPTH` gives bit-identical Ritter files
at the three cutoff inputs with `H CLIPPING = NO`. With
`H CLIPPING = YES` at 1e-3 m, the initialized depth field changes
and the starting volume increases from 0.0025 to 0.00299875 m³.
This control changes depth and fails the restart equality check.
The executable trial and keyword description do not establish an
equivalent momentum-only cutoff. L06 remains a sensitivity study with
thresholds pending. [External cutoff settings and results](cutoff-comparison.json),
[TELEMAC volume log extracts](cutoff-volumes.txt),
[TELEMAC keyword manual, section 7](https://www.opentelemac.com/downloads/Archive/v6p0/telemac2d_user_manual_v6p0.pdf).

## Replay

From the repository root, use the project's independent scientific
Python environment and existing research source tree.

```sh
report=validation/reports/gates/r0/steep-bed
python=../conception/essais/science/.venv/bin/python
mkdir -p .work/steep-bed
scratch=$(mktemp -d "$PWD/.work/steep-bed/replay-XXXXXX")
"$python" -B "$report/replay.py" "$scratch/oracle" l03 l04 l05 l06
"$python" -B "$report/manning.py" "$scratch/manning.json"
python3 -B "$report/check.py"
```

Stage only synthetic case inputs and the two replay entry points for the
external runs. The shared mesh helpers come from the historical equal-grid
report. The archived [TELEMAC case input](telemac-l03-input.toml) retains the
original file digest from before the 800-cell reference was split. The check
script verifies identical setup tables and reassembles the reference bytes.
The L03 oracle report hashes the version of the replay before a source-list
line wrap. The check script reverses that line wrap and verifies the hash.

```sh
mkdir -p "$scratch/input/slope" "$scratch/input/cutoff"
mkdir -p "$scratch/output/audusse" "$scratch/output/chen-noelle" "$scratch/output/cutoff"
cp "$report"/bernoulli-{50,100,200,400}.csv "$scratch/input/slope/"
cat "$report"/bernoulli-800-{upstream,downstream}.csv > "$scratch/input/slope/bernoulli-800.csv"
cp "$report/telemac.py" "$scratch/input/slope/"
cp "$report/cutoff.py" "$scratch/input/cutoff/"
cp validation/reports/gates/r0/equal-grid/replay.py "$scratch/input/slope/"
cp validation/reports/gates/r0/equal-grid/replay.py "$scratch/input/cutoff/"
cp "$report/telemac-l03-input.toml" "$scratch/input/slope/l03.toml"
cp validation/cases/a06-*/case.toml "$scratch/input/cutoff/a06.toml"
cp validation/cases/l06-*/case.toml "$scratch/input/cutoff/l06.toml"
cp validation/references/analytic/data/ritter.csv "$scratch/input/cutoff/"
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
docker run --rm --pull=never --network none \
  --user "$(id -u):$(id -g)" --label project=hydroflow --label lot=R-B2 \
  --tmpfs /tmp:exec,size=4g -e OPENBLAS_NUM_THREADS=1 -e OMP_NUM_THREADS=1 \
  -v "$scratch/input:/input:ro" -v "$scratch/output:/results" "$image" \
  sh -ec '
    python3 -B /input/slope/telemac.py /input/slope /results/audusse "$1" --reconstruction 1
    python3 -B /input/slope/telemac.py /input/slope /results/chen-noelle "$1" --reconstruction 2
    python3 -B /input/cutoff/cutoff.py /input/cutoff /results/cutoff "$1"
  ' sh "$image"
```

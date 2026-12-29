# First-order error ceilings on three analytical strips

Five ceilings from the historical challenge survive the nominal oracle, the primary TELEMAC comparison and the time-step sensitivity on the same square observation cells. Each ceiling rejects a defective oracle calculation on the pinned setup. The oracle margin is 1.5 times the nominal error, rounded up to two significant digits. The table gives the larger TELEMAC error across the two runs and the maximum oracle error across the two axes. The full results retain every tested variant. [Oracle and comparison results](results.json), [historical challenge](../seuils/CHALLENGE-SEUILS-2.md).

| Case and metric | Oracle | Larger TELEMAC error | Ceiling | Defective oracle |
|---|---:|---:|---:|---:|
| A05 depth L1 (m²) | 0.00016368 | 0.00022246 | 0.00025 | 0.0033955 |
| A05 discharge L1 (m³/s) | 0.000026225 | 0.000036720 | 0.000040 | 0.00070632 |
| A06 depth L1 (m²) | 0.00018631 | 0.00023649 | 0.00028 | 0.0033432 |
| A06 discharge L1 (m³/s) | 0.000034376 | 0.000041199 | 0.000052 | 0.00073575 |
| A10 relative discharge | 0.084379 | 6.03e-16 | 0.13 | 0.16421 |

## Dam breaks

Both solvers report each of the 400 × 4 square areas of side 0.025 m in each orientation at 6 s. The external solver advances a triangular mesh. Its area projection integrates affine depth and the quadratic product of depth and longitudinal velocity over both triangles. The row L1 reduction compares to the same analytical cell-average CSV and selects the largest of the eight rows. The continuous nodal representation of the initial jump contributes 0.000050 m² (A05) or 0.0000625 m² (A06) of initial row depth error, with zero initial discharge error and conserved water volume. The final metrics include this initialization difference. The primary and capped-step comparisons retain this derived observation-grid equivalence, different integration grids and different effective Courant and drying rules. [Projection derivation and controls](../equal-grid/README.md).

The new oracle calculations use the specified closed ends. On the wall strips the historical 5% pressure perturbation exceeds only the A06 discharge ceiling. The 0.001 m dry cutoff crosses both A06 ceilings. Omitting the hydrostatic pressure term in the momentum flux produces the four defective errors in the table on both axes. Preserve the earlier free-end pressure results separately. The [oracle replay](oracle.py) records the nominal, alternative reconstruction, increased dry threshold, reduced CFL and both pressure controls. The exact all-step depth and final transposition metrics have distinct [companion cases](../mixed-invariants/README.md).

## Manning decay

With 8 × 4 squares of side 1.25 m, the two open ends must pass the same evolving longitudinal discharge even while the upstream end admits water. A direct TELEMAC run with free depth and velocity at both ends emits an ill-posed entering-velocity diagnostic and yields a final relative error of 1.9953 on both axes, with negative discharge throughout the observation strip. Its initial and final states, spatial spread, step count and file digests are retained. The classification of end nodes as liquid alone cannot qualify this boundary condition. [Literal free ends](direct.json), [copied-backflow model](../../../../../docs/science/models/shallow-water-2d.md).

For this spatially uniform problem, extend the initial sheet by 128 columns of identical squares at either end. Keep the four rows, their wall boundaries, first-order HLLC, Manning coefficient, double precision and requested Courant number. Evaluate every original square on the central 8 × 4 grid after translating the observation origin. The extension supplies an evolving exterior state at each observation end, calculated from the same momentum equation. No analytical discharge is supplied after initialization. This realization uses a larger computational domain. Its validity is specific to the measured uniform trace in this case.

The primary run took 40 steps and saved 11 states per orientation. At each saved state the longitudinally adjacent exterior vertices matched the depth and both velocity components at both ends. A second run capped the step at exactly 0.125 s and checked every one of the 80 update endpoints on both axes. The output omits the first update, so the script repeats the identical first step from the same geometry, boundaries and initial state and checks its terminal frame. All checked exterior trace differences, transverse velocities and instantaneous ranges of square-averaged discharge in that run were zero. The maximum absolute depth deviation was 6.94e-18 m. These checks cover the crossing from supercritical to subcritical flow. The perturbation of the in-house HLLC pressure by 5% gives 0.16421 relative error with the requested copied end states. [Primary output](extended.json), [all-step output](steps.json), [oracle controls](results.json).

The pinned installation previously reproduced its authors' Ritter and Malpasset reference outputs. This test extends its use to the uniform Manning sheet using an independent analytical discharge and the measured trace equivalence. The native free-end result remains a failed boundary realization. Both calculations use the same qualified executable. [Published installation qualification](../code-tiers/telemac/README.md).

Attempts using 0.1 s with graphical-step alignment produced eight saved frames for 101 solver steps in the x orientation. The aligned 0.125 s attempt stopped with a zero time step at 9.875 s. The final replay uses a binary-exact interval, disables graphical-step alignment and checks the output time sequence explicitly.

## Offline replay

From the repository root, use the local scientific environment for the oracle and the qualified local image for the external solver. The receipt pins the original pre-split case file. The oracle verifies that the current case retains its entire setup body. The synthetic mount contains the individual inputs and the two project scripts. External solver source and solver binaries stay outside the repository.

```sh
report=validation/reports/gates/r0/strip-accuracy
science=../conception/essais/science
"$science/.venv/bin/python" -B "$report/oracle.py" "$science/oracle-seuils" | diff -u "$report/results.json" -
sha256sum -c validation/reports/gates/r0/equal-grid/SHA256SUMS

mkdir -p .work
out=$(mktemp -d "$PWD/.work/manning-XXXXXX")
mkdir -p "$out/input" "$out/results/direct" "$out/results/extended" "$out/results/steps"
cp "$report/friction.py" "$out/input"
cp validation/reports/gates/r0/equal-grid/replay.py "$out/input/strip_grid.py"
cp validation/references/analytic/data/friction_decay_8.csv "$out/input"
git show ea443cdd3ce82aac217d9e733ed8211a6a984e4a:validation/cases/a10-mise-au-repos/case.toml > "$out/input/case.toml"
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
docker run --rm --pull=never --network none --label project=hydroflow --label lot=R-B2 \
  --user "$(id -u):$(id -g)" --tmpfs /tmp:exec,size=1g \
  -e OPENBLAS_NUM_THREADS=1 -e OMP_NUM_THREADS=1 \
  -v "$out/input:/input:ro" -v "$out/results:/results" "$image" sh -ec '
    python3 -B /input/friction.py /input /results/direct
    python3 -B /input/friction.py /input /results/extended --pad 128
    python3 -B /input/friction.py /input /results/steps --pad 128 --frame-interval 0.125
  '
for run in direct extended steps
do
  diff -u "$report/$run.json" "$out/results/$run/results.json" || exit 1
done
```

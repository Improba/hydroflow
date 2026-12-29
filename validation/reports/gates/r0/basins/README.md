# First-order error levels for moving shorelines

Codex (GPT-6) checked the two Thacker cases on 29 December 2026, before any
engine run. [Numerical record](results.json) and [offline replay](replay.py).
Both cases are pre-registered because the magnitudes of shoreline damping and
ringing depend on the reconstruction and grid. The [separate conservation and
positivity controls](../mixed-invariants/README.md) remain mandatory.

## Scope of the comparison

The [independent residuals](../../../../references/residuals/CONSTATS.md)
check the SWASHES formulae. The [ten-period reductions](../ten-periods/README.md)
supply the raw analytical averages, including the radial interpretation
of the published parameter. For initialization only, clear all three state
components of the one negative planar average at zero-based (85, 173) on the
200 by 200 grid. Exact rational arithmetic puts the nearest corner exactly
one radius from the disk centre. Its wet area is zero. Reject a negative
average anywhere else. Retain the raw references for comparison.

The replay checks both setup hashes against the original split, pins the
in-house oracle, reproduces the one-period SRM and Audusse runs and reads the
archived ten-period runs with the same oracle hashes. It verifies the 100 by
100 reference against a fresh quadrature and regenerates the two 200 by 200
terminal CSVs twice with digest checks. Use the same cell-centre bed for the
numerical and exact stage reductions. Step to each output for the ten-period
cases. No time interpolation is needed.

[TELEMAC-2D 9.1.2](../code-tiers/telemac/README.md) supplies a comparison
using the qualified installation and its first-order HLLC finite-volume
scheme. The authors' qualification examples did not include this basin.
Each run uses the full square domain, closed walls, gravity, zero friction,
double precision, desired Courant number and times from the case. Each
Cartesian square contains two triangles split on its southwest to northeast
diagonal. TELEMAC samples the exact initial depth, velocity and bed at the
vertices. Its control volumes, wetting rules and step selection differ from
the Cartesian oracle. The time-zero projections in the record measure the
initial discrepancy. The final errors include it.

Following the [strip projection](../equal-grid/README.md), integrate affine
depth and the product of affine depth and velocity over each triangle.
Use both integrals to recover the averages on each original comparison
square. A second reduction integrates the bilinear interpolant of nodal
depth and discharges. Both reductions use the same physical comparison cells.
The replay checks connectivity, coordinates, initial fields, times, saved
states and solver diagnostics. This is a comparison on a common observation
grid. It cannot establish equality of the internal meshes.

## Results

The [computed results](results.json) retain the following errors, both
projections and all variants at full precision. Depth is an area integral
in m³, discharge an area integral in m⁴/s, amplitude a relative error and
variation a stage difference in metres.

| Run | Metric | SRM | TELEMAC | Cap | Rejected solver change |
| --- | --- | ---: | ---: | ---: | --- |
| One period | Depth | 0.01790 | 0.04733 | 0.027 | Omit bed |
| One period | Discharge x | 0.01211 | 0.01893 | 0.019 | Omit bed |
| One period | Discharge y | 0.01620 | 0.03785 | 0.025 | Omit bed |
| Planar, ten periods | Depth | 0.06757 | 0.12170 | 0.19 | Omit bed |
| Planar, ten periods | Amplitude | 0.00799 | 0.37416 | 0.57 | Lose momentum on restart |
| Planar, ten periods | Variation | 0.03978 | 0.01470 | 0.060 | Swap bed columns |
| Radial, ten periods | Depth | 0.04168 | 0.03686 | 0.063 | Omit bed |
| Radial, ten periods | Amplitude | 0.53990 | 0.93764 | 0.77 | Lose momentum on restart |
| Radial, ten periods | Variation | 0.01992 | 0.00555 | 0.030 | Swap bed columns |

TELEMAC exceeds three caps under both projections. The one-period depth
and y-discharge errors are larger than even the corresponding Audusse
errors. In the radial case TELEMAC loses most of the oscillation by the
last period. The SRM reference also loses over half its amplitude. These
tests discriminate major defects. Their margins leave significant room for
phase error and damping. No result here demonstrates engine performance.

## Decision rule

* Keep the three [one-period candidates](../seuils/CHALLENGE-SEUILS-2.md),
  1.5 times the SRM error rounded up to two significant digits. Both codes
  are compared with the analytical solution. The external discrepancies
  constrain the interpretation of these caps. Raising them to cover both
  solvers would lose the Audusse contrast.
* For ten periods, apply the same factor and rounding to the larger SRM and
  projected TELEMAC errors. This allows for the observed spread between the
  methods. Before these runs we bounded this rule by two failures that
  accuracy checks should detect. Terminal depth should reject a half-period
  phase error (tick 95 in place of 100). Amplitude should reject a complete
  collapse of the measured radius or amplitude. A disk held at the initial
  offset retains its centroid radius. The planar scalar alone cannot
  establish that the centroid travelled around the orbit. If the rounded envelope would admit either corresponding
  fault, use the midpoint from SRM to that fault, rounded up the same way.
  Require the cap to remain strictly below the fault. The midpoint leaves
  half the available discrimination interval before rounding. These are
  empirical first-order margins without a claim of engineering accuracy.
* The earlier two-tick substitution at tick 98 is an informative sensitivity
  check. Even the radial SRM error exceeds it. The radial depth cap therefore
  cannot establish phase accuracy at two tenths of a period. The amplitude
  and variation reductions remain separate.

## Solver controls

The defective runs use the same initial averages, wall conditions, grid and
timing as the nominal oracle. One omits every bed contribution in the update.
Another reads the bed from the adjacent column in each pair, modelling a
reversed pair of array elements. A third restarts at each intermediate output
with depth intact but momentum lost. All reductions still use the correct
physical bed and exact solution. The last two faults are tested on both long
runs. For each cap the replay requires an actual faulty trajectory above it.
Audusse is a legitimate alternative reconstruction retained as a contrast.
For example, dropping the bed passes the planar variation check even
though it fails the depth check. Reversing bed columns fails the variation
check while passing the depth check. The synthetic controls in the
ten-period report check the reductions separately.

## Offline reproduction

Use the pinned scientific environment and local qualified image. Only the
generated basin inputs and solver outputs share a directory with the container.
No solver source or third-party examples enter the repository.

```sh
mkdir -p .work
out=$(mktemp -d "$PWD/.work/basins-XXXXXX")
report=validation/reports/gates/r0/basins
py=../conception/essais/science/.venv/bin/python
oracle=../conception/essais/science/oracle-seuils
export OPENBLAS_NUM_THREADS=1
"$py" -B "$report/replay.py" prepare "$out"
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
docker run --rm --pull=never --network none \
    --label project=hydroflow --label lot=R-B2 --user "$(id -u):$(id -g)" \
    --tmpfs /tmp:exec,size=4g -e OPENBLAS_NUM_THREADS=1 -e OMP_NUM_THREADS=1 \
    -v "$out/basins:/results" "$image" sh -ec '
        for shape in short radial planar; do
            cd "/results/$shape"
            nice -n 15 telemac2d.py basin.cas >solver.log 2>&1
        done'
nice -n 15 "$py" -B "$report/replay.py" research "$out" --oracle "$oracle"
nice -n 15 "$py" -B "$report/replay.py" collect "$out"
"$py" -B "$report/replay.py" verify "$out"
diff -u "$report/results.json" "$out/results.json"
```

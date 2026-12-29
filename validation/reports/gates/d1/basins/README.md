# Thacker basin reference inputs

The [A11 error case](../../../../cases/a11-thacker-plan/case.toml) and
[exact controls](../../../../cases/a11-thacker-plan-invariants/case.toml) use the
100 × 100 planar initializer. The [L02 error case](../../../../cases/l02-thacker-dix-periodes/case.toml)
and [exact controls](../../../../cases/l02-thacker-dix-periodes-invariants/case.toml)
use the 200 × 200 planar and radial initializers and the matching tenth-period
reference samples. Each pair uses the same initial fields.

## Files and reproduction

[SHA256SUMS](SHA256SUMS) binds the four derived fixtures. Each initializer stores
four consecutive arrays `z, h, qx, qy` as little-endian binary64, without a header.
Within each field, `x` varies fastest. The bed comes from the registered module
at the midpoint of each pair of edges. The water depth and discharges come
from the module's cell averages at time zero. CI can read the tracked
[A11 initializer](a11-initial.f64le) directly.

[The L02 row table](l02-rows.csv) stores planar samples followed by radial
samples, each at ticks 0 through 100. At each tick `k` the module evaluates
`T * (k / 10)`, where `T` is the basin's registered period. The table stores
the first and last inclusive column indices of the contiguous set where the
exact average strictly exceeds `h0 / 2` on zero-based row 99. In the same set,
`exact_tv` sums absolute adjacent differences of exact depth plus cell-center
bed. `center_depth` gives the depth average at zero-based cell (99, 99).

Run the [generator](../../../../../scripts/generate_basin_references.py) from the
repository root with [pinned packages](../../../../references/requirements.txt).

```sh
py=python3
"$py" -B scripts/generate_basin_references.py
"$py" -B scripts/generate_basin_references.py --check
```

The generator verifies the frozen case and source digests and the pinned
package versions before loading the reference modules. It reproduces the
registered A11 and L02 terminal CSV digests. The two L02 initializers and the
two registered L02 terminal CSVs reside in `.work/thacker/`. The generator
supplies the terminal CSVs if needed and rejects a digest mismatch in an
existing terminal CSV. The second command compares regenerated fixtures
and evidence byte for byte. The recorded generation used Python 3.12.3 on
x86_64 Linux.

## Generation checks

[references.json](references.json) records the source digests, dependency
versions, analytic checks and adverse-control outcomes. The generator
checks the cell-center bed, depths of fully wet and disjoint cells, initial
discharge and initial volume against formulas derived from the registered
parameters. For each of the 202 L02 samples it checks the wet-core mask,
exact row variation and applicable central depth against the integrated
parabola in fully wet cells. It compares each shape's row-only averages
with its full-grid averages at ticks 0, 5, 90, 93 and 100.

In the L02 planar initialization, both case definitions require zero depth
and discharge at the tangent cell (85, 173). Rational arithmetic gives
the nearest squared distance to the disk center as
`0.96² + 0.28² = 1 m²`. The report records the raw values for this correction
and the digest of the complete raw initializer. A negative average in any
other cell fails generation.

The generator tests rejection of a modified initializer byte, a negative
wet-cell depth, transposed planar water fields, a truncated wet-core mask
and an altered exact row variation. These checks cover fixture generation.
The [R0 replay](../../r0/ten-periods/README.md) records the original
ten-period reference procedure and its trajectory controls.

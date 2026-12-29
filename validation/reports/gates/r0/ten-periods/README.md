# Ten-period Thacker replay

Codex (GPT-6.2 Sol) checked both analytical references, synthetic perturbations
and two research reconstructions on 29 December 2026.

Both 200 × 200 terminal references in [L02](../../../../cases/l02-thacker-dix-periodes/case.toml)
matched their registered SHA-256 digests on two independent generations. The
[results](results.json) record the source and artifact digests, the analytical
and synthetic controls, and four runs of the in-house research oracle. L02
remains a draft pending matched qualified third-party results and independent
written review under the [validation protocol](../../../../../docs/science/protocol.md).

## Reference and sampling

The replay uses the case's exact floating-point final times and the pinned
modules' own CSV writers, including their UTF-8 headers, cell-coordinate order
and data formatting. It checks the reference module and dependency lock digests,
resolves the package versions in the scientific environment, and validates all
40,000 CSV rows and coordinates. Appending a comment to each verified CSV
changes its digest and triggers rejection. Temporary CSVs are removed after the check.

The planar module returns a negative average of approximately `−5.33e−47 m`
at zero-based cell `(iy, ix) = (85, 173)` at initialization. The historical
oracle rejects this raw state. The cell spans `[3.46, 3.48] × [1.70, 1.72] m`.
The nearest corner to the planar disk center `(2.50, 2.00) m` is `(3.46, 1.72) m`.
Its squared distance is exactly `0.96² + 0.28² = 1 m²`, and the corner has zero
area. The replay proves this condition using rational grid coordinates and zeros
`h`, `qx` and `qy` in the tangent cell before starting the oracle. Negative
averages in a cell with unverified exact dryness are rejected. The reductions
use the raw analytical averages, including the terminal CSVs. The radial solution follows the module's documented interpretation of the published `r0`
parameter, with initial shoreline radius `sqrt(a × r0)`.

For each shape, output times are `T × (tick / 10)` for ticks 0 through 100. The
last period includes ticks 90 through 100. Each interval starts from the previous
interval's accepted state and shortens its last step to land on its output time.
The wall conditions are autonomous, so the oracle's interval-local clock is
sufficient for this run. Volume is observed from the initial state through every
accepted step. Depth, amplitude and variation use the specified output samples.

The row tie resolves to the smaller zero-based `iy`, 99, at 1.99 m, and the
radial center tie resolves to `(iy, ix) = (99, 99)`. The results include both
row maxima and all four central-cell depth ranges in increasing `iy`, then `ix`,
so reviewers can assess this proposed convention. Planar center of mass uses
cell centers weighted by cell-average depth and takes the maximum radius in the
last period. The radial range compares with the exact range of the same cell
at the same ticks. For each row and output, total variation sums adjacent stage
jumps with both exact cell-average depths strictly greater than `h0/2`. Both
stages use the cell-center bed. The maximum of the signed variation excess over
all outputs includes the initial observation. S-7 motivates this reduction.
The [prototype observation in S-7](../../../../../docs/science/limits.md) used
its own variation measure and supplies no cap for L02.

## Volume and controls

For wet depth `κ(R² − r²)` on a disk of radius `R`, polar integration gives
`πκR⁴/2`. The planar disk remains inside the walls, with `κ = h0/a²` and `R = a`.
For the radial solution `κR⁴ = h0a²` throughout the oscillation, and its disk
also remains inside the walls. On the numerical grid each interior face mass
flux cancels between its two adjacent cells and each wall mass flux is zero.
Volume therefore has an exact-invariant basis under both configurations.

The volume budgets use the [corpus candidate rule](../corpus-review/README.md).
For the actual accepted step count `N`, round `10 × N × ε` upward to a power of
ten, with binary64 `ε` and relative scale 1. This is a calculation-size budget
independent of observed drift. Each step uses `fsum(h) × dx × dy` to evaluate
volume relative to its initial value. The budget values in the results apply
to the reported replay step counts. The review must decide how to bind the step
count or budget for future implementations and record volume as mandatory
floating-point evidence. The current schema supports that basis under the
exact-invariant family. The six remaining metrics use the error-level family.

The controls substitute tick 98 at the terminal output, suppress the tenth-period
amplitude with an averaged pair of opposing planar disks or a frozen radial disk,
and add a volume-balanced alternating 2 cm surface ripple on the selected row.
These changes exercise L1 depth error, amplitude and total variation, respectively.
A separate control temporarily removes one wet cell between outputs and restores
it before the next output. The all-step volume reduction detects the loss and the
output-only reduction returns zero. The controls demonstrate detection on
synthetic inputs. Threshold discrimination for the error levels requires the
qualified comparison and a degraded-oracle witness for each proposed cap.

## Oracle comparison

Audusse gives a larger amplitude error for both shapes and a larger terminal
L1 depth error for the planar shape. It gives a smaller radial terminal depth
error and less TV excess in both shapes. This comparison therefore provides
some adverse observations without establishing a degraded run for every
error-level metric. A single blanket margin would hide those differences.

## Replay

Run from the repository root with the registered scientific environment. The
optional oracle argument points to the disposable **in-house** R0 research oracle.
`--summary` emits the numerical summary and a digest over the 101 JSON sample
records. Omit it to inspect records and step counts for every output interval.
Use `--reconstruction audusse` to reproduce the comparison runs. The historical
oracle's fluxes and shoreline conventions limit the scope of this evidence to
R0 research.

```sh
py=../conception/essais/science/.venv/bin/python
replay=validation/reports/gates/r0/ten-periods/replay.py
oracle=../conception/essais/science/oracle-seuils
for shape in planar radial; do
  "$py" -B "$replay" "$shape" --controls
  "$py" -B "$replay" "$shape" --oracle "$oracle" --summary
  "$py" -B "$replay" "$shape" --oracle "$oracle" --summary --reconstruction audusse
done
```

Omit `--oracle` and `--controls` to regenerate and check only the terminal CSV
for the selected shape. The archived runs used Python 3.12.3 on x86_64 Linux
with the registered NumPy, SciPy and SymPy versions.

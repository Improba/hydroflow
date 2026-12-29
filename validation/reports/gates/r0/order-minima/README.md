# Finite-grid order minima before the first engine run

Technical validation study by Codex (GPT-6), 29 December 2026.
The [computed results](results.json) give the proposed `order1` minima and all
adjacent slopes. The [independent oracle observations](series.json) retain the
grid errors and step counts. The [protocol](../../../../../docs/science/protocol.md)
requires independent review and a collective freeze. No engine was used.

| Metric | Proposed minimum | Finite-grid source in the [bibliography](../../../../../docs/science/bibliography.md) | Fault that fails |
|---|---:|---|---|
| A12 depth | 0.8 | [projet2026strip](../order-certificate/README.md) | Uniform 1 m depth |
| L01 Stoker depth | 0.7 | [projet2026shock](../wet-shock/README.md) | Dam left intact |
| L01 Ritter depth | 0.6 | [projet2026dryfront](../dry-front/README.md) | Dam left intact |
| L10 depth and both discharges separately | 0.8 each | [projet2026vortexorders](../vortex-orders/README.md) | Remove the balancing terrain |

## Derivation and scope

For each adjacent doubling use the proved lower error on the coarse grid divided
by the proved upper error on the fine grid. All errors are positive. Compare
the tenth power of each ratio exactly with 2 to the power k to establish an
order of at least k/10. The [checker](verify.py) interprets printed binary64
endpoints by round trip and outward decimal endpoints as rationals.

For smooth solutions retain the [historical A12 rule](../seuils/CHALLENGE-SEUILS-2.md)
of first order minus two tenths. Apply that same criterion to the smooth
manufactured fields. The finite-grid bounds justify that criterion on each
pair, independently of any asymptotic argument. For discontinuous initial
data use the largest certified tenth up to first order for each problem.
This new reporting choice uses the same decimal resolution without assuming
smoothness. The former oracle-minus-0.15 proposal in the
[historical auditor](../../../../references/thresholds/apply_thresholds.py)
cannot establish a theoretical bound. Neither can a moving-contact result
for these depth profiles. See the [earlier challenge](../order-review/README.md).

The four linked proofs specify the precise expression sequences. Require the
[2D model](../../../../../docs/science/models/shallow-water-2d.md), sections 5 and 6,
round-to-nearest binary64 with gradual underflow, no contraction or reassociation,
identical opposing transverse pressures and flux differencing before updating
the symmetric strips. Include both speed maxima, CFL 0.9 and a shortened last
step with no intermediate outputs. The dry-front and vortex proofs require
their specified input rounding and update order. The wet strip proofs assume
completion without diagnostic termination. These bounds cover only the given
recurrences and grids. Check arithmetic compatibility when implementing D1.
A failure remains blocking. No alternative evaluation order licenses moving a limit.

## Inputs and challenge

The cases at `ea443cdd3ce82aac217d9e733ed8211a6a984e4a` precede this study.
The checker pins all case fields except thresholds, status and verification,
plus the model, local references, proof outputs and sampled series. The
[scheme decision](../../../../../docs/architecture/adr/0010-schema-2d.md)
supplies the numerical conventions. Gravity and inviscid equations follow
`delestre2013swashes` sections 2.1 and 2.2. The [residual replay](../residuals/replay.json)
covers the simple wave and both dam breaks.

- [A12](../../../../cases/a12-onde-simple/case.toml) uses the original
  [characteristic construction](../../../../references/analytic/simple_wave.py)
  of `projet2026solutions`. The 1 m background, 20% amplitude, 1 m width,
  7 m center and 20 m length are synthetic. At half breaking time the
  Gaussian tails are small at the walls. The proof retains the whole-line
  reference and the wall recurrence separately.
- [L01](../../../../cases/l01-convergence-ruptures/case.toml) takes depths,
  dam location, length, time and frictionless flat bed from
  `delestre2013swashes` sections 4.1.1 and 4.1.2. Wall strips are the
  project discretization. The waves remain inside the domain.
- [L10](../../../../cases/l10-manufactured-vortex/case.toml) uses the
  [manufactured balance](../manufactured/README.md) of `projet2026vortex`.
  The 20 m square, 1 m depth, peak Froude 0.2, two modes and one second
  are original synthetic choices fixed before the numerical study.
  The bed follows by integration of both accelerations. Neither synthetic
  case establishes physical representativeness.

The [driver](series.py) uses the project research oracle `projet2026oracle`
with two wall orientations for strips. It integrates the vortex modes at
cell edges with 55 decimal digits and samples terrain at centers. Affine bed
extension supplies interior limiter slopes. The adapter restores equal mirror
depths and zero corrections at the walls. The oracle uses its own operation
order, contact sign test and cutoff conventions. Agreement checks the series
without assuming bitwise equivalence. Every nominal error and step count
matches its enclosure and count. The flat vortex also matches. In particular
the faulty y discharge clears the first pair and fails the second. Checking
only the last pair would miss the limiting Stoker pair. The checker rejects
invalid errors, a last-pair-only reduction and an unproved bound.
The [update counts](results.json) count the vortex run once across all three
fields. They measure work for smoke sizing, without claiming engine timing.

## Reproduction outside CI

From the repository root with Python 3.11 or later, verify all proposals
without a solver. To resample, use the archived research environment while
available, with the versions in [series.json](series.json). The driver checks
both oracle source hashes against the [previous replay](../corpus-review/controls.json).

```sh
d=validation/reports/gates/r0/order-minima
python3 -B "$d/verify.py" | diff -u "$d/results.json" -
s=../conception/essais/science
nice -n 15 "$s/.venv/bin/python" -B "$d/series.py" "$s/oracle-seuils" | diff -u "$d/series.json" -
```

All four original proof programs reproduced their recorded bytes on the
pre-threshold cases. Their launchers pin the entire old TOML file. Use that
revision for the original checks, leaving the current files intact. Requires
g++ with C++20 as detailed in each study.

```sh
set -eo pipefail
tmp=$(mktemp -d)
git archive ea443cdd3ce82aac217d9e733ed8211a6a984e4a docs/science/models validation | tar -x -C "$tmp"
for name in order-certificate wet-shock dry-front vortex-orders; do
    d="$tmp/validation/reports/gates/r0/$name"
    nice -n 15 python3 -B "$d/replay.py" | diff -u "$d/results.txt" -
done
```

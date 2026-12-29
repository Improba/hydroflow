# Ritter tail at the dry cutoff

**R0 technical check.** All five [L01 grids](../../../../cases/l01-convergence-ruptures/case.toml)
have the same upstream face at 7.6 m for the band of cells with exact mean depth in
`(0, 10^-6 m]` at six seconds. The [computed bounds](results.json) give the front position,
the number of such cells on each grid, their total water volume per unit width and their
spatially integrated longitudinal discharge. They also give a lower bound for a combination
of depth and discharge errors under the
[inactive-state rule](../../../../../docs/science/models/shallow-water-2d.md).
The registered depth order remains open.

## Derivation

Use the Ritter solution on a flat bed from `delestre2013swashes`, section 4.1.2, as specified
in the [analytical reference](../../../../references/analytic/ritter.py). The check uses its own
antiderivatives. Let H denote the upstream depth, g gravity, T the final time and c = √(gH).
For front position `f = x0 + 2cT` and distance `d = max(f - x, 0)`, the fan has

```text
h = d² / (9gT²)
q = h (2c - 2d/(3T)).
```

Integrating from x to the front, with zero integrals on the dry side, gives

```text
M(x) = d³ / (27gT²)
Q(x) = M(x) (2c - d/(2T)).
```

These integrals increase with d in the fan since their derivatives in d are h and q.
They are nondecreasing in c at fixed d too. Bracket c between adjacent multiples of
10^-36 by integer square root and check both squares. Evaluate the integrals at both
endpoints of this bracket. For a lower bound on each cell mean subtract the right
integral's upper bound from the left integral's lower bound, then divide by the exact
cell length. Reverse the endpoint choices for the upper bound. The code checks that
all evaluated points lie in the fan or the dry region.

The front bracket identifies one tip cell per grid. Each mean from 7.6 m through that
cell is strictly positive and below the cutoff. The mean immediately upstream exceeds
the cutoff. Monotonicity of the whole Ritter depth profile excludes earlier cells.
The tail integrals telescope to M and Q at 7.6 m, including the partly wet tip cell.
This band is selected by **cell means**. The continuous cutoff occurs instead at
`f - 3T sqrt(g h_sec)`.

## Consequence for reported states

For one row in the direction of propagation, let E_h and E_q denote the sums of
absolute errors times cell length, using the exact means h_i and q_i. Suppose reported
discharge vanishes whenever numerical depth is at most h_sec, as in model section 5.5.
For each tail cell, either that rule sets discharge to zero and the absolute discharge
error is q_i, or the numerical depth exceeds h_sec and the absolute depth error exceeds
`h_sec - h_i`. Hence

```text
E_h + E_q/(2c) >= dx Σ_tail min(h_sec - h_i, q_i/(2c)).
```

Dividing discharge error by the analytical front speed puts both terms in m².
The lower bounds in the output use the least favorable values over the analytical
enclosures, the reference CSV decimals and their binary64 conversions. They also allow
the smaller of the exact and binary64 cutoffs. The inequality concerns exact sums at
the nominal cell lengths. It makes no claim about floating-point metric accumulation.

If every numerical cell in the band stays inactive, its integrated discharge error
against the exact solution totals Q(7.6). There is no assumption that a simulation
will produce that mask. A field with exact depths and zero tail discharge satisfies
the cutoff rule and incurs zero depth error. Thus this argument supplies no positive
lower bound on E_h alone. It neither encloses any time-stepping trajectory nor sets
a new metric or threshold for L01.

## Replay

Run from the repository root with Python 3.11 or later and the standard library.

```sh
report=validation/reports/gates/r0/ritter-tail
python3 "$report/check.py" | diff -u "$report/results.json" -
```

[The checker](check.py) verifies the setup and all five Ritter CSV digests against L01.
It compares the tail index sets and bounds the largest absolute differences between
the CSV decimals and analytical cell means within those sets. Decimal bounds round
outward to 26 places. The comparison covers only the tail. It rejects a copy with
the tip discharge erased on each grid. At 200 cells, a sample at the tip cell center
would give a dry state even though its mean discharge is strictly positive.

Codex (GPT-6, 29 December 2026) derived and checked these formulas without an engine,
numerical oracle or third-party solver. Independent review remains pending.

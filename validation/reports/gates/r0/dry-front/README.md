# A finite-grid Ritter bound with inactive water

**Technical study, R-B2.** For the binary64 recurrence below, the minimum adjacent
depth order on the [five L01 grids](../../../../cases/l01-convergence-ruptures/case.toml)
is in **[0.631748431591, 0.631748431596]**. The 1600 to 3200 pair sets the minimum.
The [computed intervals](results.txt) exclude order one for all four pairs.
The calculation includes the evolution of the dry front and the removal of
discharge from inactive cells. The [analytical tail](../ritter-tail/README.md)
alone cannot bound the depth order.

Keep the case in draft. This bound applies to one specified rounding and
evaluation order on these grids, with no inference about the real-arithmetic
trajectory, alternative binary64 expressions, asymptotic convergence or a future
engine. The calculation uses neither an engine nor numerical oracle values.
The prior [oracle replay](../corpus-review/controls.json) has matching step counts
and its errors and adjacent orders fall inside these intervals. Independent
mathematical review, acceptance of the arithmetic assumptions and bibliographic
basis for any threshold, independent qualification and a collective freeze
remain separate under the [protocol](../../../../../docs/science/protocol.md).

## Replay

From the repository root, outside CI, run the following with Python 3.11+ and
g++ supporting C++20 and unsigned 128-bit integers. Tested with Python 3.12.3
and g++ 13.3 on x86-64, binary64 with gradual underflow and round to nearest,
ties to even. Disable contraction and reassociation as in the launcher.

```sh
report=validation/reports/gates/r0/dry-front
nice -n 15 python3 "$report/replay.py" | diff -u "$report/results.txt" -
```

[The launcher](replay.py) checks the model, case and five CSV hashes. It builds
the [arithmetic witness](trajectory.cpp) under `.work/`, reads its final depths
in hexadecimal, then uses rational bounds for the reference and metrics.
Any failed check leaves the proof inconclusive.

The output gives cell and step counts, checked scalar arithmetic operations
(including clock, budget and gap diagnostics), transitions from inactive to
active, nonzero provisional discharges reset to zero, a decimal lower bound on the minimum rounded
absolute difference of an updated depth from the cutoff in m, an upper bound
on the largest CSV depth discrepancy in m and bounds on integrated depth
error in m². Gap diagnostics measure proximity on this trajectory only. The
remaining lines give the adjacent ratios, orders, degraded control and minimum.
Decimal bounds round outwards.

## Reduction and exact arithmetic graph

Apply [model sections 5 and 6](../../../../../docs/science/models/shallow-water-2d.md).
Use the same arithmetic on all four rows and on both rotated strips. With
identical rows and zero transverse discharge, transverse face depths coincide,
including at the mirrored walls. Transverse mass and tangential momentum fluxes
are zero. The normal pressure flux agrees on opposite faces when evaluated by
the same expression. Differencing before updating then preserves transverse
rest and row identity by induction, including when the cutoff resets discharge.
Axis exchange leaves the longitudinal calculation unchanged. Thus all eight
row errors coincide for the same metric arithmetic. If any row uses the other
covered reference or metric arithmetic, their maximum stays in the same interval.
A separate pressure formula on lateral walls or individual face accumulation
would require a new check.

On the flat bed all limited rises and corrections vanish and reconstructed
depths equal cell depths. The emergent-step branch only occurs for two zero
depths and returns zero. Use all N cells with a dam at the midpoint, initial
depths 0.005 m and zero, zero discharge, gravity 9.81 m/s², cutoff 0.000001 m,
no friction and mirrored longitudinal ghosts `(h,-q)`. Here q is discharge per
unit width. Round input constants once. With spacing `d = 10/N` on both axes,
use the following expressions at each step, reading products and sums of equal
precedence left to right with each primitive individually rounded.

```text
u = q/h if h > cutoff else 0
c = sqrt(g*h),  f = h*u,  F = f*u + g*h*h/2
ax = max_cells(abs(u)+c),  ay = max_cells(c)
dt = min(0.9/(ax/d + ay/d), 6-time),  w = dt/d
p = max(0,uL+cL,uR+cR),  m = max(0,cL-uL,cR-uR)
H(X,A) = (p*A_L + m*A_R - (m*p)*(X_R-X_L))/(p+m)
B = (H(h,f), H(f,F)) if p+m > 0 else (0,0)
(h',q') = (h,q) - w*(B_east-B_west)
q' = 0 if h' <= cutoff
time = time + dt
```

Mirroring leaves both speed maxima unchanged. The step uses every old face
before changing any state. Strictly dry pairs have zero flux. Positive
inactive depths still enter pressure, celerity and the mass jump. The
momentum jump uses reconstructed discharge. The checker verifies finite
arithmetic, no negative updated depths, zero mass flux at the ends, no
strictly dry outflow and the budget
`w*(max(0,-B_west.mass)+max(0,B_east.mass)) <= h` in the indicated arithmetic.
The clock advances to 6 s with the remaining-time step and no intermediate
output times.

## Checking every rounding

[The integer checker](dyadic.hpp) treats each hardware value as a proposed
answer. A finite binary64 magnitude is exactly `M 2^e`, with at most 53 bits in
M, using e = -1074 for subnormals. For a proposed magnitude R with coefficient
M the upper midpoint is `(2M+1) 2^(e-1)`. The lower midpoint for positive R
replaces +1 by -1, except at M = 2^52 and e > -1074 where the spacing below
halves, giving `(4M-1) 2^(e-2)`. The cell includes ties precisely for even M.
At zero only the upper bound matters. Signed zeros are equivalent here since
no division uses a zero denominator and no branch depends on a zero sign.
Check the sign separately for nonzero proposals.

Compare exact magnitudes against each midpoint t. Multiply the input
coefficients for a product. For division compare the numerator with
`t * abs(denominator)`. For a square root compare the radicand with `t*t`.
For sums and differences put the larger magnitude first. When the exponent
gap exceeds 55, the smaller magnitude is less than one eighth of the larger
operand's upper spacing, below either midpoint distance. Otherwise align and
add or subtract the coefficients exactly. Alignment needs at most 53+55 bits
before addition. The largest midpoint coefficient uses 54 bits, hence its
square fits in 108 bits. All fit unsigned 128 bits. Comparisons first check
the leading power of two, shifting only for equal leading powers where both
coefficients fit in the wider field. Input decimals are checked strictly
between midpoints by rational arithmetic.

Each accepted operation therefore fixes a unique numerical value. Induction
through the comparisons, maxima, time steps and cutoff tests fixes the
trajectory without differentiating at switches. Controls cover half ties,
changes of spacing, signed operands and the subnormal floor. On a fixed set
of operands from zero to the largest finite value, finite operation results
must pass and either finite adjacent replacement must fail.

## Independent reference and ratio proof

Use Ritter as in `delestre2013swashes`, section 4.1.2 and the
[analytical specification](../../../../references/analytic/ritter.py). At time T
the depth at x as a function of upstream wave speed s is

```text
h(x,s) = max(0,min(s,(2s-(x-5)/T)/3))² / g.
```

This is nondecreasing in s. Bracket `sqrt(g*0.005)` by integer square root on
a grid of spacing 10^-36 and check both squares. For each endpoint s, clip the
head `5-Ts` and tip `f = 5+2Ts` to the cell, obtaining a and b. From the left
face x to a the depth is constant. The fan contributes the integral of a
quadratic. The total mass per unit width is

```text
(a-x)*s²/g + ((f-a)³-(f-b)³)/(27 g T²).
```

Divide by exact spacing. Take the hull of the resulting interval, the CSV
decimal and its binary64 conversion. For each cell subtract this reference
from the witnessed depth, take absolute value, multiply by spacing and add
serially from left to right. Enclose the spacing, subtraction, multiplication,
addition and adjacent ratio by converting rational endpoints to binary64,
stepping out by one neighbour and checking containment. Since the new endpoints
are representable, this includes exact arithmetic and nearest rounding of
each metric operation.

For each ratio inside (1,2), bisect the exponent bracket [0,1] up to 40 times.
Enclose the corresponding power of two at the midpoint by the geometric mean
of the endpoint powers using the same integer square root bound. Retain a
half only on strict separation, stopping on overlap. This bounds the
mathematical log₂, independently of any library logarithm. A degraded output
holding the dam fixed at its initial position has upper ratio bounds below
the witnessed lower bounds on every pair. The checker also verifies strict
separation of the limiting pair from all others.

Codex (GPT-6, 29 December 2026) derived and checked this study. Independent
technical review accepted the conditional calculation. See the integration PR for scope.

# Finite-grid orders for a steady vortex pair

**Technical study, R-B2.** On the [L10 grids](../../../../cases/l10-manufactured-vortex/case.toml)
with the binary64 arithmetic below, all three smallest adjacent orders occur
between 16 and 32 cells per side. The [computed bounds](results.txt) exclude
order one for each minimum. Depth alone has order above one on the finer pair.

| Area-integrated absolute error | Lower bound on minimum order | Upper bound |
|---|---:|---:|
| Depth | 0.993192756875 | 0.993192756876 |
| x discharge | 0.965597276372 | 0.965597276387 |
| y discharge | 0.949194825891 | 0.949194825893 |

The result concerns this finite recurrence with correctly rounded inputs.
It gives no general asymptotic guarantee and does not cover real-arithmetic
time evolution, other roundings or a future engine. Keep L10 in draft.
Independent mathematical and residual review, parameter provenance, a
bibliographic basis acceptable under the [protocol](../../../../../docs/science/protocol.md),
independent replay, smoke cost and collective approval remain open.
This study sets no threshold.

## Offline replay

From the repository root, use Python 3.11+ and g++ with C++20 and unsigned
128-bit integers. Tested with Python 3.12.3 and g++ 13.3 on x86-64.
Use IEEE binary64 with gradual underflow, round to nearest with ties to even
and the compile options in [replay.py](replay.py). No solver or external
package is required. Run outside CI.

```sh
report=validation/reports/gates/r0/vortex-orders
nice -n 15 python3 -B "$report/replay.py" | diff -u "$report/results.txt" -
```

The launcher pins the case, model, registered reference program and shared
`../dry-front/dyadic.hpp` by SHA-256. It implements the pinned formulas directly,
without evaluating TOML strings or running the reference program. The
[witness](witness.cpp) uses the dry-front study's arithmetic checker.
The rational metric calculation adapts that study's enclosure method.
Any failed check leaves the result inconclusive.

The output gives steps, checked arithmetic operations including diagnostics,
a lower bound on the minimum cell depth over the run and the three error
intervals on each grid. Depth error has units m³ and discharge errors m⁴/s.
The remaining lines retain the ratios, both slopes and each minimum.
All displayed bounds round outwards.

## Certifying inputs and the reference

Use the [manufactured steady solution](../manufactured/README.md) at all
times. For zero-based cell indices i,j, write angles in units of π/(2N).
The center phases X,Y then have indices 2i+1 and 4j+2. With H = 1 m,
g = 9.81 m/s², U = sqrt(g)/5 and V = U/2 in SI, set

```text
z   = -(4 sin²(X) + sin²(Y))/200
A   = sinc(π/(2N)) sinc(π/N)
qx  =  A U sin(X) cos(Y)
qy  = -A V cos(X) sin(Y).
```

Here z is a point sample and A accounts for integration over each cell.
For π use Machin's identity `16 atan(1/5) - 4 atan(1/239)`. Indeed, doubling
the first angle twice gives tangent 120/119. Subtracting the second gives
tangent one with the difference in the first quadrant. The 40-term and
41-term alternating sums enclose each arctangent. For cosines reduce to the
first quadrant by symmetry and use the positive square root of
`(1 + cos(2x))/2`. Doubling reaches a coordinate axis on these dyadic grids.
Sines follow by complementary angles. Each square root uses integer square
root and rational bounds with both squares checked. Products take the extreme
endpoint products. The exact bed, initial discharges and decimal constants
must each fit strictly inside one binary64 rounding cell. Exchange those
values and the final states as integer bit patterns.

## Discrete arithmetic

Apply [model sections 5 and 6](../../../../../docs/science/models/shallow-water-2d.md)
to every cell on each square without symmetry reduction. Use spacing d = 20/N,
no friction and no intermediate outputs. Round each primitive individually.
Read equal-precedence products and sums from left to right. In each direction
point the normal along the increasing axis. Exchange normal and tangential
components for y. Use the bed differences and minmod limiter of section 5.1
with repeated end differences for the first and last interior cells.
Test signs directly in minmod. At a wall set both bed jumps to zero and
negate only normal discharge in the mirror. With equal wall depths this
makes both limited rises zero. Check zero wall mass and tangential flux.

Use section 5.2 as printed. The witness verifies strictly positive reconstructed
depths no larger than their cell depths and active cells throughout, including
the final step. Hence no dry branches or momentum resets apply. Compute
normal and tangential velocities u,v from the cell discharges divided by the
original depth. For reconstructed depth h* use the following equivalent
form of section 5.3 with L and R denoting the two traces.

```text
c = sqrt(g*h*), f = h* u, F = f u + g h* h* / 2
p = max(0,uL+cL,uR+cR), q = max(0,cL-uL,cR-uR)
B(X,A) = (p A_L + q A_R - (q p)(X_R-X_L))/(p+q)
mass = B(h*,f), normal = B(f,F)
tangent = mass (vL if mass >= 0 else vR)
```

Use both side corrections exactly as in section 5.4 with the active-neighbor
branches. Form all face contributions before changing any cell. With the
two speed maxima of section 5.6 on original states (mirrors leave them
unchanged), use

```text
dt = min(0.9/(ax/d + ay/d), 1-time), w = dt/d
U' = U - w (east-west) - w (north-south)
time' = time + dt.
```

For each cell check that w times the sum of positive outward mass fluxes
in west, east, south, north order fits the original depth. The last step
must use the remaining time and land at exactly one second.

The integer checker verifies each arithmetic proposal against its exact
binary64 rounding midpoints, accounting for sign, ties and spacing changes.
It moves denominators or squares to the comparison side for division and
square root. The accepted operations therefore fix the trajectory by induction,
including comparisons and branch choices. A signed zero cannot affect a
denominator or change any decision here. Correct translation of the model
into this particular expression sequence remains a review obligation.

## Metrics and controls

For each field take the hull of the analytic mean interval and the correctly
rounded reference. Subtract from the witnessed state, take absolute value,
multiply by the exact dyadic cell area and accumulate serially with x fastest.
For subtraction, multiplication, accumulation and adjacent ratios, convert
each rational bound to binary64 and extend by one representable neighbor,
checking containment. Representable endpoints enclose both exact and
nearest-rounded operations. Bisect the mathematical log₂ of each ratio on
[-2,2] after checking its range. Enclose each midpoint power of two by the
geometric mean of the endpoint powers. Retain a half only under strict
separation. Stop on overlap or after 42 iterations. Check the coarser slope
interval lies strictly below the finer one for each curved-bed field.

The shared checker challenges rounding with incorrect neighbors. The metric
controls reject zero error, as from a frozen state compared with its rounded
initial data, and check logarithms on both sides of one. In the physical
negative control set all bed samples to zero while retaining the original
vortex and reference. Every minimum must lie strictly below its curved-bed
counterpart. The flat-bed y discharge still shows substantial decay of error
while the depth error increases on the finer pair. Positive order of one
component alone would miss this defect.

Codex (GPT-6, 29 December 2026) derived and checked this study. Independent
review is pending.

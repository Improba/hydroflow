# A finite-grid bound for a wet-bed dam break

**Technical study, R-B2.** On the [L01 Stoker grids](../../../../cases/l01-convergence-ruptures/case.toml),
the minimum adjacent order lies between 0.74255450 and 0.74255452 under the
arithmetic and symmetry conditions below. The 400 to 800 pair controls the
minimum. [Computed enclosures](results.txt) exclude order one for every pair.
This is a computer-assisted bound on the discrete equations at the prescribed
time, with no assumption that the shock already has an asymptotic error law.

No threshold is selected. The [protocol](../../../../../docs/science/protocol.md)
requires review, a bibliographic source for the bound and an independent
oracle check before freezing anything. The [previous replay](../corpus-review/controls.json)
has errors inside these enclosures. No replay values enter the calculation.
The other L01 metric remains open. [Ritter](../ritter-tail/README.md)
contains inactive water outside this proof.

## Reproduce

From the repository root with Python 3.11+ and g++ on IEEE binary64 hardware,
run the following local check outside CI.

```sh
report=validation/reports/gates/r0/wet-shock
nice -n 15 python3 "$report/replay.py" | diff -u "$report/results.txt" -
```

[The launcher](replay.py) checks hashes of the case, model, five Stoker CSVs
and [A12 source](../order-certificate/enclose.cpp). It extracts the shared
interval, characteristic and numerical flux definitions, replaces the absolute
rounding allowance as described below, then appends [the wet-shock calculation](shock.cpp).
Tested with Python 3.12 and g++ 13.3 on x86-64.
The program rejects unresolved step selection, a wave reaching the outer
stencil limit, loss of active or subcritical states, nonpositive total
errors or a ratio outside (1,2). Such a rejection would leave this calculation
inconclusive about the corresponding order.

The output gives cell and step counts, a lower depth bound in m and upper
Froude number bound over the trajectory, the maximum final depth radius and
largest reference discrepancy bound in m, then the integrated depth error
interval in m². Ratio and slope lines compare successive grids. Decimal
output identifies binary64 endpoints.

## Recurrence and exterior reduction

Use the [A12 proof](../order-certificate/README.md) with its stated
[model](../../../../../docs/science/models/shallow-water-2d.md) expression
tree and assumptions. In particular, identical transverse rows, transverse
wall and interior pressures evaluated identically, zero transverse discharge
and differencing of opposite fluxes before updating make both orientations
reduce to the same strip recurrence. Retain the transverse CFL contribution
at every step. Exact arithmetic and strict binary64 evaluation are covered,
with round to nearest, gradual underflow, correctly rounded square root, no
reassociation or contraction. Take the case's exact or correctly rounded
constant initial depths, zero discharge, dx = dy = 10/N, CFL 0.9, reflective
walls and one requested time of 6 s. Limit the last Euler step to that time.
As in A12 the result is conditional on completion, with no claim about
a future implementation's diagnostic decisions.

A resting constant region stays exactly still wherever the three-cell stencil
is constant. Both mass fluxes vanish, both pressures agree bitwise and a wall
mirrors the same rest state. By induction only indices N/2-k through N/2+k-1
(zero based) can change by step k. At the start of each step include the
next exterior cell on each side in the speed maxima. They represent all
remaining constant cells and the two longitudinal walls. Evaluate fluxes
one cell further out and verify the window stays inside the domain. Saving
the eastern flux before writing each updated cell preserves the simultaneous
Euler update. Thus the proof retains the full domain, including the exterior
in the final error sums.

The same characteristic interval derivative argument as for A12 encloses
the full trajectory, including through the discrete shock. It differentiates
the local active-state arithmetic at fixed admissible time ratio and fixed
additive rounding defects. It needs no spatial derivative of the hydraulic
solution. For each local arithmetic operation with range V before rounding,
use the next binary64 number above `2^-52 max(abs(V))` as the absolute
rounding allowance. This covers the usual half-ulp error, including at the
subnormal floor, while scaling to small discharges. The bound is constant
over the whole input box for the operation. Interval endpoints still expand
by one neighbour on every operation. Time and error accumulation use outward
interval arithmetic directly.

An earlier development run bounded final subtraction roundoff using only
the centre of the old state. Review identified missing state variations,
invalidating that argument. The launcher now passes both full old-state
ranges through the subtraction before computing the local rounding allowance.
The centre values remain unchanged and the projected derivatives still use
the explicit identity term. Only the corrected replay supports this report.

## Shock position and average depth

Use the Stoker solution of `delestre2013swashes`, section 4.1.1, also
documented in the [analytic module](../../../../references/analytic/stoker.py).
Let L and R be the left and right depths, s = √(gL), and H = c²/g.
Match the velocity behind the shock to the rarefaction by solving

```text
(H-R) sqrt(g(H+R)/(2HR)) = 2(s-c).
```

On √(gR) < c < s the left side increases strictly. Its square is proportional
to `(H-R)² (1+R/H)` whose derivative is `(H-R)(2+R/H+(R/H)²)`.
The right side decreases. Start with verified opposite signs and bisect
until the midpoint sign becomes uncertain or the iteration budget runs out.
Keep the enclosing bracket. With dam at 5 m, the two fan endpoints and
shock at six seconds are

```text
a = 5 - 6s,    b = 5 + 6(2s-3c),    d = 5 + 12H(s-c)/(H-R).
```

Clip the three interfaces to each cell. The three pieces outside the fan have depths
L, H and R. In the fan the mean on any subinterval is
`(u²+uv+v²)/(27g)` with u and v the endpoint values of `2s-(x-5)/6`,
by integrating the quadratic. Enclose each reference by the hull of the
analytical cell average and the stored CSV depth with conversion allowance.
This includes the effect of shock location relative to every cell face.

## Order and negative control

Form the interval for each adjacent error ratio. To enclose log₂ without a
library logarithm, start with exponents 0 and 1 and powers 1 and 2. Compare
the ratio with the interval geometric mean of the powers. Halve the dyadic
exponent bracket only on strict separation. Stop on overlap or after 30
iterations. For a degraded field that leaves the initial dam in place at
six seconds, the upper ratio bounds are all below the smallest certified
lower ratio for the recurrence. The control would show essentially no
improvement under refinement.

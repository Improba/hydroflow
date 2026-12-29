# A finite-grid bound for a symmetric active strip

**Technical study, R-B2.** For the recurrence specified below, the historical
[A12 candidate](../order-review/README.md) of 0.8 follows on both registered
grid pairs. The [computed enclosures](results.txt) bound the ratios from below
by 1.8409 and 1.9083. We test the candidate selected before this calculation
by proving `(E_N / E_2N)^5 >= 16` with outward rounding. This is a finite
calculation on the equations, independent of engine and oracle outputs.
It gives no general asymptotic result.

**Keep the draft.** Independent mathematical review, bibliographic registration,
confirmation of the arithmetic assumptions and the collective freeze remain
open under the [protocol](../../../../../docs/science/protocol.md).
The [separate oracle replay](../corpus-review/controls.json) has all three
errors inside the intervals. The simple wave does not address the separate
manufactured-solution requirement.

## Reproduction

From the repository root with Python 3.11+ and g++ on IEEE binary64 hardware,
run the following command and compare stdout to [results.txt](results.txt).
Tested with Python 3.12 and g++ 13.3 on x86-64, round to nearest, gradual
underflow, no reassociation or contraction. Basic operations and square root
must be correctly rounded. No external numerical packages are needed.

```sh
python3 validation/reports/gates/r0/order-certificate/replay.py
```

[The launcher](replay.py) checks the [case](../../../../cases/a12-onde-simple/case.toml),
model and three CSV hashes. [The proof program](enclose.cpp) checks the interval
hypotheses and exits unsuccessfully if the bounds fail to separate. Columns
give grid count, Euler steps, maximum final depth radius (m), upper bound
on the largest absolute reference discrepancy (m) and bounds on the integrated
depth error (m²). The printed decimals identify binary64 endpoints. Use the
interval comparisons in the program for decisions.

Negative controls reject equal errors and an uncertain ratio straddling
the target. A degraded output that returns 1 m everywhere is proved to fail
both pairs against the actual reference enclosures. An exact ratio of two
is the positive control. During development, separately enclosing every
term of the quotient rule lost the active-state bound at step 32 on the
coarsest grid. The collected derivative below removes that overestimate.

## What arithmetic is covered

Apply [model sections 5 and 6](../../../../../docs/science/models/shallow-water-2d.md)
with the case's fixed parameters and no intermediate output times. The bed
is flat and all cells remain active. All four rows must start identical with
zero transverse discharge. Each initial depth and longitudinal discharge
may differ from its analytic average by up to 2^-32 in SI units. This extra
input box tests sensitivity and is a sufficient hypothesis for this proof,
not a new case tolerance. Exact and correctly rounded averages qualify.

At a transverse face, the two states coincide, including a mirrored wall
state up to signed zeros. Mass and tangential flux vanish. Both opposing
normal momentum fluxes agree, including in binary64 if evaluated identically.
With flux differences formed before updating, transverse discharge stays
zero and all rows evolve identically by induction. Rotation only exchanges
axes. Both orientations obey the same bounds even if their trajectories
differ within them. Hence so does the maximum over rows and orientations.
This argument requires identical operations across equivalent rows and
transverse faces. Changing a wall pressure formula, accumulating faces
individually or losing row symmetry requires a fresh check.

Use `dx = dy = 20/N`, longitudinal wall ghosts `(h,-q)`, and, for each
side, `u=q/h`, `c=sqrt(g*h)`, `f=h*u`, `F=f*u+g*h*h/2`.
For `p=max(u+c)`, `m=max(c-u)` over both traces, compute the two
longitudinal fluxes by

```text
H = (p*f_left + m*f_right - m*p*(Y-X))/(p+m)
```

using the pair of mass fluxes with states `X,Y=h`, then the momentum
fluxes with states `X,Y=h*u`. Subcriticality is checked. Update by
`U - (dt/dx)*(H_east-H_west)`. Identity operations on the flat bed and
zero friction are omitted. Use the indicated evaluation order, including
the reconstructed discharge. The certificate covers exact arithmetic and
ordinary binary64 evaluation of this expression tree.

At every step interval evaluation covers both maxima over all cells,
`ax=max(abs(u)+c)`, `ay=max(c)`. Mirrors give the same absolute speeds.
Use `dt=0.9/(ax/dx+ay/dy)`, shortened to `T-time` on the last step.
The two possible time intervals must be strictly ordered on every step.
Accumulate time by addition. The result uses the intended last step once.
The proof concerns the recurrence through this step, conditional on
execution without an early diagnostic stop. It gives no validation verdict
for a future implementation.

## Why the intervals enclose the discrete solution

Arithmetic on intervals extends each endpoint out by one binary64 neighbour.
This includes the CFL, clock, final absolute differences, products with
spacing and serial accumulation. In the flux and update, replace each
rounding by an arbitrary additive constant in ±2^-47. Each intermediate
before rounding has magnitude below 63, checked in the calculation. Thus
the constants cover all actual rounding errors. For the proof of one step
fix any such constants and any admissible time ratio. Their possible
dependence on the input is harmless since the bound is uniform over them.
This avoids differentiating a rounded function or the global time step.

Represent a cell by a centre and two vectors `r_j (1,lambda_j)` with
independent coefficients in [-1,1]. Take the two slopes near `u±c` at
the centre. Their computed values define the basis exactly. Project by
inverting this two-column basis without the radii, checking the denominator.
The initial projection encloses the input box.

For each face, carry centre values, full ranges and derivative ranges with
respect to all four input coefficients. At a speed tie take the hull of
both branches. Along a segment the maximum is Lipschitz and the derivative
bounds apply almost everywhere. In the quotient derivative use the raw
quotient `B` before division roundoff, the rounded jump `J`, product `M=m*p`
and denominator `D`. The numerator of the derivative over `D` is

```text
dp*(f_left-m*J-B) + dm*(f_right-p*J-B)
+ p*df_left + m*df_right - M*dJ.
```

This follows by holding the additive constants fixed. For the centre cell
combine the identity and both face derivatives before projection. Add
neighbour contributions separately, allowing independent mirror variation
as a conservative enlargement. Integrating derivatives along the segment
from the centre bounds each outgoing coefficient by the projected centre
defect plus the sum of absolute projected derivatives. This is the new
radius in `advance`. Induction covers all steps without assuming a small
remainder in a formal order expansion.

## Independent continuous reference

Use the [simple wave construction](../../../../references/analytic/simple_wave.py)
with initial depth `H=1+exp(-(x-7)^2)/5`. For `lambda=3 sqrt(g H)-2 sqrt(g)`,
the map `x=y+T lambda(y)` has derivative above 1/3 since
`|H'| <= sqrt(2/e)/5` and `|lambda'| <= 1.5 sqrt(g) |H'|`.
The foot lies between `x-4` and `x`. Bisect using interval signs or enclose
the root within three times the absolute residual if its sign is uncertain.
Between feet a and b the exact mass is

```text
integral_a^b H(y) dy + T [H(y) sqrt(g H(y))]_a^b.
```

This follows by changing variable and integrating `H lambda'`. The reference
retains the Gaussian tails while the recurrence uses reflecting ends.
Take the hull of each analytic depth average and the stored CSV depth,
including decimal conversion. No equality of wall and whole-line solutions
is assumed.

For initial averages and the transformed integral use eight-point
Gauss-Legendre on panels of length at most 0.101 m, four panels per
transformed cell. The Legendre recurrence brackets four distinct positive
roots by signs. Symmetry supplies the rest. Normalized weights are
`1/((1-x²) P8'(x)²)`. For the quadrature remainder, in the complex disc
of radius 1/2 around a real midpoint, `|H-1| <= exp(1/4)/5 < 0.26`.
The square root is analytic there and both depth and discharge have
modulus below 17. Cauchy's coefficient bound and exactness through
degree 15 give an average error at most
`2*17*0.101^16/(1-0.101) < 1e-14` by positivity of the weights.
For the Gaussian, scale the exponent by 1/256, check modulus at most one,
use Taylor through degree 20 with remainder below 2^-63, then square eight
times.

## Limits for L01

[Stoker and Ritter](../../../../cases/l01-convergence-ruptures/case.toml)
start with a jump. Ritter includes inactive cells where the smooth velocity
derivative and the active basis above do not apply. Even for a wet shock,
the projected derivative bounds need separate verification over the much
longer series. No lower bound is inferred for either case. The
[previous decision test](../order-review/README.md) still applies.

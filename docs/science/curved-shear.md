# A signed first moment does not identify a curved current

Two steady currents can have the same depth, discharge, kinetic energy
and signed first moment yet propagate a linear surface mode at different
speeds. The gap exceeds twice the synthetic phase tolerance, even when
phase wraps around a full cycle. Preserve the profile, justify a narrower
class of currents, bound the unresolved contribution or withhold the
requested accuracy. A second signed moment distinguishes this pair alone.

## What the coarse state can identify

Follow the [signed shear conventions](signed-shear.md) in a periodic
channel. Use a parallel current of constant density, a flat slip bed,
atmospheric surface pressure and no capillarity. Scale length, velocity
and time by H, √(gH) and √(H/g). The bed sits at y = 0 and the mean
surface at y = 1. Set k = 2 and T = 224. Use infinitesimal two-dimensional
Euler modes proportional to exp(ik(x-ct)). The following pair extends
the [affine closure](vertical-closure.md) question to curved profiles.

    U± = 0.01(y-1/2) ± 0.02(6y²-6y+1)

Orthogonality gives equal zero discharge, equal signed first moment 1/1200
and equal integrated squared velocity 0.01²/12 + 0.02²/5. The profiles are
non-monotone, and a second signed moment or either endpoint velocity distinguishes
them. The test only challenges estimators given those common base-state inputs.

For unit surface amplitude let F denote the vertical displacement. Linearized
continuity and momentum give w = ik(U-c)F, u = -[(U-c)F]', pressure perturbation
P = (c-U)²F' and P' = 4(c-U)²F. No irrotational perturbation is presumed.
Here pressure is the Eulerian perturbation per unit density in scaled units.
Boundary values are F(0) = 0, F(1) = 1, P(1) = 1. For c above the maximum flow,
the minimum of J = ∫(c-U)²(F'²+4F²) for fixed F endpoints equals P(1), by
integration by parts. To see strict increase, take c₂ > c₁ > max U.
The difference of the two weights is at least
(c₂−c₁)(c₂+c₁−2 max U) > 0. The unweighted integral is bounded below
by 1/c0² at its minimizer F0 defined below. With M = 0.025 bounding
|U| and c0² = tanh(2)/2, comparison with still water at c0 ± M brackets
a unique real root on this branch, separated from all current speeds.
The positive coefficient makes the fixed-endpoint problem coercive
and its minimum continuous in c on the bracket. Other branches and
stability remain open.

### Bounds independent of the shooting diagnostic

Take F0 = sinh(2y)/sinh(2), W = c0²(F0'²+4F0²) = 4 cosh(4y)/sinh(4),
a unit-integral weight. Let μ and v be the W-weighted mean and variance of U.
The trial F0 gives (c-μ)² ≥ c0²-v. By stationarity,
∫(F'F0'+4FF0) = 1/c0². Weighted Cauchy-Schwarz, then a Taylor bound, give

    1/c0² ≤ ∫W/(c-U)² ≤ 1/(c-μ)² + 3v/(c0-2M)⁴.

Since 3[(c0+2M)/(c0-2M)]⁴ < 6, the upper bound implies (c-μ)² ≤ c0²+6v.
The maximum weight is below 4.01, so v < 0.000355. The possible interval
for c-μ has width below 0.00181. Direct integration yields

    μ₊ − μ₋ = 0.04(7/4 - 3 coth(2)/2), between 0.0076 and 0.0078.

The unwrapped separation kT(c₊ − c₋)/(2π) is therefore between 0.41 and
0.69 cycles. Even the shortest circular distance exceeds 0.31 cycles.
A common prediction must miss the synthetic 1/8-cycle target on at least
one profile, by the triangle inequality. This is a modal frequency question.
At the same surface amplitude η the perturbation discharges differ,
since linear continuity gives Q̂ = c η̂. This rules out a frequency
guarantee based solely on the listed background moments for a class
including both profiles. It leaves intact the affine model and methods
that can distinguish these profiles using extra information. No conclusion
about nonlinear stability, local pressure accuracy or wall return follows.

### Independent numerical check

An independent check integrates F' = P/(c-U)² and P' = 4(c-U)²F from F(0)=0,
P(0)=1 and locates P(1)-F(1)=0. Normalize by F(1) after the solve.
[The script](../../scripts/research/curved_shear.py) also checks the two affine signs and still water
against exact modes and repeats with tighter tolerances. The [results](../../validation/reports/research/curved-shear.json)
give speeds 0.7008454294 and 0.6930418295, a separation of 0.556408 cycles,
or 0.443592 on the circle. The numerical integration does not certify interval
bounds. This is a retrospective check of an analytical counterexample. An
exploratory shooting calculation preceded the final report. The rational
comparisons use the Taylor series for exp(4) with a geometric remainder.
As adverse controls, reversing the slope or removing the curvature must
break the moment match. Run from the repository root with Python 3.12
and SciPy 1.18.1.

    OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 -IB scripts/research/curved_shear.py

# Phase accumulated on the wall return

[Q12-L](../plans/adaptive-physics.md#propagation-along-the-return-path)
asks how much of a change in the returning packet can come from replacing
cubic travel by quintic travel over a prescribed distance. This is a
retrospective approximation. The [predictor](../../scripts/research/path_prediction.py)
uses only the [packet](detail-protocol.md) and [region protocol](region-protocol.md).
It computes two observables at cubic probes in geometry W, the left-going
elevation and the raw bed-pressure perturbation.

## Matching frequencies

Use the linear still-water problem with explicit zero shear, unit depth,
gravity, density and width, horizontal spacing h = 1/16 m and midpoint
step dt = 1/32 s. For each j from 43 through 55 take k = k₃ = 2πj/128.
Define θ = kh/2, κ = 2 sin(θ)/h and X = κ². A staggered difference acts
as iκ on a mode evaluated at the respective cell and face positions.

With K, G and e from the [junction equations](wave-junction.md#one-state-and-its-work),
let M = K + XG at degree d. The minimum kinetic coefficient for unit
surface discharge is R_d = 1/(eᵀM⁻¹e). Indeed the minimiser of vᵀMv
subject to eᵀv = 1 is v = R_d M⁻¹e. The uniform equations for cell
elevation E and face discharge Q then give

    E_t = −iκ Q,          R_d Q_t = −iκ E,
    σ_d²(X) = X/R_d,      ω_d(k) = 2 atan(σ_d dt/2)/dt.

Here σ_d is the positive continuous-time frequency on the discrete grid.
The last equality follows from the midpoint multiplier
(1 − iσ_d dt/2)/(1 + iσ_d dt/2). At a stationary transition match the
temporal multiplier. The positive branch has 0 < ω_d dt < π, so it
suffices to match σ². The [uniform column formulas](uniform-packet.md#column-and-pressure)
give R_d = F_d/D_d by elimination of the free coefficients.

    F₃ = 1 + 3X/7 + X²/105,              D₃ = 1 + 2X/21,
    F₅ = 1 + 5X/11 + 2X²/99 + X³/10395,  D₅ = 1 + 4X/33 + X²/495.

There is exactly one positive propagating k₅ below π/h at ω₃(k₃).
First, X increases strictly there. At either degree

    dσ_d²/dX = eᵀM⁻¹ K M⁻¹e > 0.

Second, for X > 0 the quintic space strictly lowers the minimum R.
The cubic minimiser in the junction basis has positive second coefficient
(X/15)/(1/5 + 2X/105). With zero third coefficient it fails the last
stationarity equation of the quintic because the off-diagonal coupling
is −X/315. Thus σ₅²(0) = 0 < σ₃²(X) < σ₅²(X). Continuity and strict
increase give a unique root X₅ in (0,X). The predictor bisects this
interval in binary64, then uses k₅ = 2 asin(h√X₅/2)/h. Hence Δk = k₅ − k₃
is negative. This proof concerns the propagating branch and does not
exclude evanescent modes.

## Cubic wall solution and observation

Use the [Gaussian weights](detail-protocol.md#frozen-inputs-and-observations)
aⱼ with carrier 49, width 0.22 m⁻¹ and sum 0.001 m. In each mode write
C = cos θ, c = √(tanh(k)/k) and u = C/√R₃. The mean of adjacent faces
converts Q to cell discharge q = C Q. The two midpoint eigenvectors
in (E,q) are (1,b u) for b = ±1. The prescribed cell launch (1,c)
therefore assigns weight (1 + b c/u)/2 to each branch, after factoring
out the common cell average and initial phase.

Use s = +1 for the direct wave and s = −1 for the image. Their sum
gives even elevation and odd discharge on the 128 m period, satisfying
both walls at 0 and 64 m. Cell averaging introduces sinc θ = sin(θ)/θ.
Averaging the two adjacent cells at probe x introduces a further C.
For each index the resulting complex terms are

    E_{b,s} = aⱼ sinc(θ) C (1 + b c/u)/2 exp(i[k(sx − 10) − b ω₃ t]),
    q_{b,s} = s b u E_{b,s},
    left_{b,s} = (E_{b,s} − q_{b,s}/c)/2,
    p_{b,s} = (1 − X/14 + X²/280) E_{b,s}/F₃.

The split uses the analytical speed c for both signs of k. These are all
the spatial modes of the extended uniform solution. The pressure follows
from the saved endpoint acceleration. With f the cubic minimising profile,
integrating the vertical pressure gradient down from the surface gives
p/E = 1 − (X/R₃)∫₀¹ f dy. Substituting f = y + v₁(y³ − y)/2 with the
second coefficient v₁ above gives the displayed gain. No directional split
applies to pressure.

Sum the real parts over both signs of b, both signs of s and all j for
each cubic baseline. Keep every eighth-second save from 164.875 through
282.625 s at D (48 m) and from 259 through 376.75 s at U (20 m),
including both endpoints. No tail or overlapping image is removed.

## Changing the main return

The main return is the image with b = +1 and s = −1. Its spatial phase
k(−x − 10) equals k(128 − x − 10) modulo 2π. Both legs contribute positive
distance along this path. Replacing a length L by quintic propagation at
the same temporal frequency adds Δk L to the phase. Either placement
covers 20 m before reaching the wall and a further 20 m between D and U
on return. Thus use L = 20 m at D and L = 40 m at U.

For each observable let B be its real baseline and Z its complex matrix
of main return terms with rows indexed by time and columns by j. The
prediction at any specified length is

    B_L(t) = B(t) + Re Σⱼ Z(t,j) [exp(i Δkⱼ L) − 1].

This preserves the other three terms, both probe filters and the cubic
pressure gain. It recovers B at zero length. Only the main image acquires
a new phase. The approximation assumes unchanged transmission amplitude
and omits interface phase shifts, scattered waves, evanescent fields and
changes to the launch or other paths. An [isolated junction reflects](wave-junction.md),
and two junctions can interact. This calculation neither bounds those
effects nor determines whether any physical layout meets the signal limits.

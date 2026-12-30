# Reflection at a sharp change of vertical degree

**An isolated cubic to quintic junction necessarily reflects.** For incidence
from either side at every frequency strictly inside the common propagating
band, the outgoing solution exists, is unique and conserves pressure work.
Its reflection amplitude has strictly positive imaginary part in the
discharge convention below. The propagating quintic profile cannot
fit on a cubic face. Matching the two sides requires decaying modes.

This [technical study](../plans/adaptive-physics.md#sharp-junction) treats
one stationary junction on an infinite lattice. The theorem concerns the
discrete equations. The [numerical checks](../../validation/reports/research/wave-junction.json)
sample the result at specified frequencies.

## One state and its work

Use a flat, fully wet, inviscid channel of unit depth and width with unit
gravity and density, no forcing, known zero current and zero shear. Linearise
about rest. Let y run from 0 at the slip bed to 1 at the free surface.
Set horizontal spacing h = 1/16 and midpoint step dt = 1/32.

As in the [fixed patch balances](patch-physics.md), store cell elevations η
and one cumulative discharge ψ per face. The face at horizontal index 0
has degree three. Faces to its left have degree three and those to its
right have degree five. Use the first two or all three functions below,
writing ψ(y) = b(y)ᵀx in terms of native face coefficients x.

    b₀ = y,   b₁ = (y³ − y)/2,   b₂ = (7y⁵ − 10y³ + 3y)/8
    Q = ψ(1) = eᵀx,   e = (1,0,...)ᵀ
    K = ∫ b′ b′ᵀ dy = diag(1, 1/5, 1/9)
    G = ∫ b bᵀ dy   = [  1/3    −1/15     0    ]
                      [ −1/15    2/105   −1/315 ]
                      [  0      −1/315    2/693 ].

All vertical integrals without limits cover [0,1]. These are the same
[odd spaces](uniform-packet.md#column-and-pressure) in a different basis.
The derivatives are Legendre polynomials of degrees 0, 2 and 4. Both
Gram matrices are positive definite. Use leading blocks for the cubic.

Write D for right face minus left face divided by h within each cell,
Bψ = DQ, u = ψ′ and w = −Dψ. Evaluate each difference in the larger
space by extending a cubic with a zero last coefficient. Use its transpose
on the forces. With the common factor h removed, the weak equations are

    vᵀ M ψ = Σ_faces ∫ v′ ψ′ dy + Σ_cells ∫ (Dv)(Dψ) dy
    η̇ = −Bψ,                        M ψ̇ = Bᵀη.

Here v is any finitely supported face test profile. Dots denote endpoint
differences divided by dt and undifferentiated fields on the right use
endpoint averages. The cell perturbation pressure P and acceleration
profile a = ψ̇ satisfy

    P(y) = η_mid − ∫[y,1] Da(s) ds.

Thus P(1) = η_mid, P′ = −ẇ and P′(0) = 0. Integrating the Dv term
against P′ by parts cancels the top forcing. A test on one face gives

    ∫ v′ a′ dy = ∫ v′ (P_left − P_right) dy / h.

In particular v = y gives the discharge equation with integrated pressure
flux. Testing with v = ψ_mid gives the rate of change of horizontal
kinetic energy on that face. In each cell the sum of surface potential and
vertical kinetic energies changes at rate −∫ P Du_mid dy by continuity
and vertical momentum.
Sharing each face kinetic energy equally between its two cells gives the
local energy flux ∫ u_mid (P_left + P_right)/2 dy. This argument also
applies at face 0. There is no velocity reset or dissipative projection.

## Frequency and outgoing branches

Use exp(−iνt), 0 < ν dt < π. From now on amplitudes refer to midpoint
averages. Endpoint differencing acts on them by multiplication by −iσ,
where σ = 2 tan(ν dt/2)/dt. Eliminating η gives
(BᵀB − σ² M)ψ = 0. Set

    A = eeᵀ − σ²G,                m = h²σ².

In a uniform half-line with outward face index n increasing away from
face 0, each interior equation is

    A(2xₙ − xₙ₋₁ − xₙ₊₁) − m K xₙ = 0.

Write q for the common face coefficients and E_s for their injection on
side s, either identity or extension by zero. The first face on each
side sees x₀,s = E_s q. The one equation at the junction is

    Σ_s E_sᵀ A_s (E_s q − x₁,s) − m K_common q = 0.                 (1)

Indeed each adjacent cell contributes its own difference term to the
weak equation. The shared horizontal energy term occurs once.
E_sᵀ K_s E_s = K_common on both sides. For identical degrees use the
full native space also at face 0.

The propagating band of a side in σ² is exactly the image of
0 < X < 4/h² under

    σ²(X) = X eᵀ(K + XG)⁻¹e,       X = 4 sin²(θ/2)/h².

Substitute xₙ = v exp(iθn) into the recurrence to obtain
X eeᵀv = σ²(K + XG)v. A nonzero v then has eᵀv ≠ 0, giving the formula
and its converse. The derivative of σ² in X is
eᵀ(K + XG)⁻¹ K (K + XG)⁻¹e > 0. Nesting implies the quintic band
contains the cubic band since the minimum of vᵀ(K + XG)v at eᵀv = 1
can only decrease upon enrichment and equals 1/[eᵀ(K + XG)⁻¹e].

At a frequency strictly inside both bands take real eigenvectors
A v = λ K v, collected in V with Vᵀ K V = I. These exist by symmetric
diagonalisation in the K metric. One eigenvalue is λ = σ²/X > m/4.
All others are strictly negative since A is negative definite on the
codimension-one space eᵀv = 0. Select the propagating eigenvector with
positive top discharge eᵀv. For a branch zⁿ the equation is

    z + 1/z = 2 − m/λ.

The positive eigenvalue gives outward z = exp(iθ), 0 < θ < π, and
inward 1/z. Thus a right-going wave has increasing phase with increasing
physical x on either side. Each negative eigenvalue gives one evanescent
root 0 < z < 1 and its growing reciprocal. Exclude growth at infinity.
Every branch has two distinct roots. The complete eigenbasis therefore
spans all admissible solutions with prescribed incident waves.

## Current and normalisation

The phase average of the product of two real harmonic fields with complex
amplitudes U and P is Re(U†P)/2, where † denotes conjugate transpose.
The same average follows over infinitely many steps since 0 < ν dt < π.
At a face the two pressure traces give the same mean power because the
face kinetic energy has zero mean change.

Consider one link from face n to n+1 in the outward direction. For the
right side η_mid = −i DQ/σ and a = −iσψ. Substitute in P, multiply by
the conjugate face velocity and integrate. The identity
∫ ψₙ′(y)† ∫[y,1] f(s) ds dy = ∫ ψₙ(s)† f(s) ds gives outward power

    J = Im(xₙ† A xₙ₊₁) / (2σh).

The self term xₙ† A xₙ is real. On the left both D and the outward
normal change sign, giving the same expression. Modal cross terms
vanish by Vᵀ A V = diag(λ). An evanescent root contributes zero power.
On the propagating branch with incoming coefficient p and outgoing
coefficient r the interference terms are real, so

    a_s = λ sin θ > 0,            J_s = a_s (|r|² − |p|²)/(2σh).

Define incoming and outgoing amplitudes α_s = √a_s p and β_s = √a_s r.
Their squared magnitudes give flux magnitudes up to the same factor
1/(2σh). Both directions use
the same discharge eigenvector and phase origin at face 0. A convention
based on elevation would change the reflected phase.

## Impedance, uniqueness and reciprocity

Assign half the inertial term in (1) to each side. In its eigenbasis
the resulting force per unit modal trace for an outgoing branch is

    Z = λ(1 − z) − m/2
      = −i a_s                 for the outward propagating wave
      = −b,   b > 0            for each evanescent wave.

The first line uses λ(1 − cos θ) = m/2 on the propagating branch.
An incoming wave has impedance +i a_s instead. Define
C_s = V_sᵀ K_s E_s, so C_s q contains all modal traces at face 0.
Its propagating entry is p + r. Let W have rows √a_s times the
propagating row of C_s. With Z_s the diagonal of outgoing impedances,
(1) becomes

    H = Σ_s C_sᵀ Z_s C_s,        Hq = −2i Wᵀα,        β = Wq − α.

The extra term accounts for the impedance difference on incoming
components. If Hq = 0, the real and imaginary parts of q†Hq force
every evanescent and every propagating trace respectively to vanish.
All weights b and a_s are positive. Each C_s is injective, so q = 0.
Thus H is invertible. This proves existence and uniqueness including
the fields on both half-lines.

H is complex symmetric. The scattering matrix
S = −I − 2i W H⁻¹ Wᵀ is therefore symmetric, giving reciprocal
transmission. Taking the imaginary part of (1) tested with q† gives
Σ_s J_s = 0. Consequently S† S = I for arbitrary incident amplitudes.
At identical degrees, continuing the incident mode unchanged satisfies
(1) and uniqueness gives zero reflection and transmission amplitude 1.

## Why the reflection cannot vanish

Take unit incoming flux amplitude on one side only. Write R for its
reflected amplitude and c for each evanescent trace at face 0. Multiply
(1) by q†. The incoming side's propagating term has real part
Re[(1 + R)† i(1 − R)] = 2 Im R. The purely outgoing transmitted wave
contributes no real part. Thus

    2 Im R = Σ_both sides Σ_evanescent b |c|².                       (2)

The real part here measures the impedance contribution of decaying
fields. Their mean power is zero.

If the right side of (2) vanished, all evanescent traces would vanish.
The quintic trace would be a multiple of its propagating eigenvector.
That vector must have nonzero last entry. Otherwise the last row of
A v = λ K v forces the middle entry to vanish since A₂₁ = σ²/315.
The middle row then forces the first entry to vanish since A₁₀ = σ²/15.
The common cubic trace has zero last entry in quintic coordinates, so
the only possibility would be q = 0. This contradicts Hq = −2i Wᵀα
because the incident row of W has nonzero first entry by positive
top discharge. This argument covers either incidence side, including
the possibility of a node at the junction. Hence Im R > 0.

## Replay and limits

The [impedance calculation](../../scripts/research/wave_junction.py)
uses j = 18 through 38 and the [uniform cubic symbol](uniform-packet.md).
For k₃ = 2πj/128 take κ₃ = 2 sin(k₃h/2)/h and X = κ₃². Then

    R₃ = (1 + 3X/7 + X²/105)/(1 + 2X/21)
    σ = κ₃/√R₃,                 ν = 2 atan(σ dt/2)/dt.

Use this same frequency for either direction and for the 3/3 and 5/5
controls. Each side solves for its own θ. For each incidence the
relative residual of (1) is its Euclidean norm divided by the sum of
the norms of the two force terms and the single inertial term. Apply
the same scaling to each adjacent recurrence, with one force term per
link. Reconstruct the two neighbouring faces from all modal amplitudes.
The adverse control removes the most negative λ branch on the quintic
side for left incidence at j = 28, holding q fixed. Require the junction
residual to exceed the limit.

Measure current in units of incident power. Check its balance and its
agreement with propagated amplitudes on both sides. Check S† S = I,
reciprocity, (2) and the identical-degree solutions by maximum absolute
entry error for unit incident amplitudes. Use the [planned limit](../plans/adaptive-physics.md#sharp-junction)
of 1e-10 throughout. Also require strict positivity in (2) for the mixed
junction. The proof covers the open band independently of floating-point
resolution near either endpoint.

The [independent calculation](../../scripts/research/check_junction.py)
uses monomials in the weak form and eight-point Gauss quadrature on
[0,1]. It enforces the full equations on faces −4 through 4 with two
additional faces for the outer modes. At each of the nine faces divide
the residual norm by the sum of the Euclidean norms of the two balancing
terms. Report the maximum. Reconstruct the power directly as half the
real part of the integral of conjugate velocity times the mean of the
two adjacent cell pressures. Normalise by incident power. Compare all
nine powers with both far-field balances in the same orientation.
Omitting all evanescent components in a least-squares fit at j = 28
must fail the residual check.

The combined replay compares σ and ν by relative error and all four
complex scattering amplitudes by absolute error. Its report gives the
reflection magnitudes for incidence from each side. Both calculations
use the same limit and phase origin. The frequency comparison rejected
an initial independent calculation that used k₃/2 instead of k₃h/2
in the sine. The corrected check tests the recovered angles and rejects
the wrong cell angle as an adverse control. This correction affects
no other study.

With NumPy, run the direct checks and the [combined replay](../../scripts/research/measure_junction.py)
from the repository root.

```sh
export OPENBLAS_NUM_THREADS=1
python3 -I -B scripts/research/wave_junction.py
python3 -I -B scripts/research/measure_junction.py
```

The theorem excludes zero frequency, band edges and any transition
with a different shared space or force law. It gives no packet error
threshold. Two interfaces can interfere and their decaying fields can
overlap. The work identity alone cannot validate a pressure history,
a probe prediction or a cost saving. The [fixed patch decision](patch-trial.md)
and the scope of the production solver remain unchanged.

# A vertical closure for linear surface waves on signed shear

This [U2 proposal](../plans/adaptive-physics.md) defines one family for a
uniform spectral trial. Its two evolving variables are elevation and total
discharge. Vertical degrees of freedom are constrained by those variables
and a **prescribed signed shear**. The trial can test vertical truncation
in phase and bed pressure. Local changes of order remain an open problem.

## Physical problem

Use the [signed shear conventions](signed-shear.md). Water of constant
density `ρ` is inviscid and incompressible. Take `H,g,ρ > 0`, a flat slip
bed at `z = −H`, atmospheric pressure, no capillarity and infinitesimal waves
about the mean surface `z = 0`. Use metres and seconds. All perturbations,
including pressure, are periodic in `x` with matching fluxes. There is no
transverse variation or flow. Parallel slip walls thus have zero normal
pressure gradient. Open ends, reflectors and internal transitions require
separate conditions.

Take `U(z) = V + s z`, `V = sH/2` so base discharge vanishes. Keep `x`
fixed under reversal of `s` (inverse seconds). Only irrotational perturbations
of this constant-vorticity flow are admitted. Require the signed profile
or its base moment `∫(z + H/2)U dz = sH³/12` under this assumption. Decline
the prediction if missing or incompatible. An unknown profile, an evolving
vorticity anomaly or a dry column lies outside the family.

Write complex amplitudes for `exp(i k x)`, `k > 0`, with conjugates for
real fields. Hold mean elevation and discharge fixed. Let `η` denote surface
displacement, `u,w` perturbation velocities and `P` pressure perturbation
divided by density, above the base gauge field `−gz`. With
`D_z = ∂t + ikU(z)` and prime denoting height derivative, linear Euler gives

    ik u + w' = 0           u' = ik w
    D_z u + s w = −ik P     D_z w = −P'
    w(−H) = P'(−H) = 0      w(0) = D_0 η       P(0) = gη.

Bed pressure follows from the solution. Only the excess `P − gη` vanishes
at the mean surface. These are the assumptions of [Ellingsen and Brevik,
sections 2 and 3, equations 6 to 10 and 19 to 27](https://arxiv.org/pdf/1311.1073),
with a uniform Galilean shift from their zero bed current.

## Column and vertical solve

All unmarked integrals span `[−H,0]`. At first order the discharge per unit
width is `Q = Vη + A`, `A = ∫u dz` (m²/s). The moving upper limit contributes
`Vη`. Continuity and irrotationality give

    w = −ik A f       u = A f'       f'' = k² f       f(−H) = 0, f(0) = 1.

The exact shape is `sinh(k(z+H))/sinh(kH)`. The proposed discretisation
uses the same velocity reconstruction with a continuous piecewise linear
shape on `N = 1, 2, 4, 8` equal intervals of length `ℓ = H/N`. It preserves
continuity of normal velocity and the integral of `u`. Irrotationality
holds weakly. Minimise `a(f,f)` with endpoints fixed, where

    a(f,v) = ∫(f'v' + k²fv) dz
    element matrix = [[1,−1],[−1,1]]/ℓ + k²ℓ [[2,1],[1,2]]/6.

Number the nodes upwards from zero. Assemble `K`, solve `(Kf)[j] = 0`
at interior nodes, and take reactions `R = (Kf)[N]` and `B = −(Kf)[0]`
in inverse metres. The interior problem is
positive definite by the integral. The outward sign changes at the bed.
Use these weak derivatives in the boundary momentum equations. End
interval slopes alone omit the mass matrix terms. Check the first identity
for every piecewise linear test, then take `v = f, 1, z` respectively.

    a(f,v) = R v(0) − B v(−H)          R = a(f,f) ≥ 1/H
    R − B = k² ∫f dz                   HB = 1 + k² ∫z f dz.

Cauchy-Schwarz gives the bound. Nested minimisation makes `R` nonincreasing
under doubling, bounded below by the continuum minimum `k coth(kH)`.
The exact bed derivative is `k/sinh(kH)`. No such positivity guarantee
applies to `B` on a coarse grid.

## Evolution, modes and pressure checks

The surface kinematic and horizontal momentum equations close the update
for each Fourier component, with `D = ∂t + ikV`,

    D η = −ik A                     R D A = −ik(gη − s A)
    ∂t η = −ik Q                    ∂t Q = −ik F
    F = V²η + 2V A + (gη − s A)/R.

The two rows are equivalent. For time dependence `exp(−iωt)` write
`Ω(z) = ω − kU(z)`, `d = Ω(0)`, `c = d/k`. The two solutions satisfy

    A = c η              R c² + s c − g = 0
    c± = (−s ± sqrt(s² + 4gR))/(2R)         ω± = k(V + c±).

They are real and distinct for every finite real `s` in this domain.
The vectors `(1,V + c±)` span the two-variable state. Decompose an initial
`(η,Q)` in this basis and multiply each coefficient by `exp(−iω± t)`.
The signs refer to the surface frame. Check bed-frame phase direction
from `V + c±` and packet direction from `dω±/dk` separately. A stationary
or blocked wave need not carry the desired signal. This argument covers
continuous time and uniform order only.

For each mode with nonzero elevation, compute bed transfer from horizontal
momentum and check the vertical momentum integral with the same shape.

    P_b/(gη) = (d + ksH) B A/(kgη)
    P_v(z) = gη − k A ∫[z,0] Ω(ξ) f(ξ) dξ          P_v(−H) = P_b.

Indeed, `v = Ω` is affine, so `dR − (d + ksH)B = −ks + k²∫Ω f dz`.
Multiply by `A/k` and use `gη = A[(d/k)R + s]` at the surface.
This check uses no division by the local intrinsic frequency. Compare
both outputs against the continuum separately. At zero shear the exact
transfer is `1/cosh(kH)`. A small algebraic residual alone cannot detect
a shared physical bias.

**Pressure in momentum flux.** Use pressure traces from `P_v` and layer
means from horizontal momentum as distinct approximations. On an interval
`[a,b]` the latter is constant because `Ω' = −ks` and `f'` is constant,

    P_m = A[(Ω/k) f' + s f]
    V²η + ∫(2Uu + P_m) dz = F.

The flux identity follows by parts using `∫U f' dz = V − s∫f dz`.
To see why the distinction matters, let `t = (z−a)/ℓ`. The upward
derivative at the lower end is `B_a = f' − k²∫[a,b](1−t)f dz` from the
element reaction. Adjacent upward reactions agree by the interior solve.
Applying the affine test `Ω` on successive elements from the surface gives
`P_v(a) = A[(Ω(a)/k) B_a + s f(a)]`. Integrating `P_v'` from there yields

    mean(P_v) − P_m = −k²s A ℓ ∫[a,b] t(1−t) f dz
                    = −k²s A ℓ² mean(f)/6.

Thus using the vertical integral for the flux as well would change the
momentum balance under shear. Retain this reconstruction defect in checks.

## Energy, controls and reduction

For fixed `H,s,k,N` the modal quadratic energy per density in complex
normalisation is `E = (g|η|² + R|A|²)/2`. The second term is
`∫(|u|² + |w|²) dz/2`. Taking real parts after multiplying the evolution
by `g conj(η)` and `conj(A)` cancels surface work. Advection and the shear
term are imaginary, hence `∂t E = 0`. This is a periodic perturbation
budget. It excludes energy of the base current and boundary forcing.

* With one interval, `R = 1/H + k²H/3`, `B = 1/H − k²H/6`. At rest this
  gives `ω² = gHk²/(1 + (kH)²/3)`, also obtained by linearising the
  [Serre-Green-Naghdi equations, equation 25](https://arxiv.org/pdf/2408.02665).
  With the same linear vertical velocity, integrating vertical acceleration
  gives bed transfer `1 − ω²H/(2g) = B/R` in still water.
  The depth-averaged dispersive control assumes zero shear. Report any
  use on a signed case as loss of the profile. A negative bed gain at
  rest for `kH > √6` illustrates why real frequencies are insufficient.
* As `k → 0`, the minimiser tends to the affine shape and `R,B → 1/H`.
  Substituting `A = Q − Vη` and `sH = 2V` gives `F → (gH + V²)η`.
  The bed-frame speeds tend to `±sqrt(gH + V²)` and bed transfer to one.
  Retaining shear even at hydrostatic pressure changes the momentum flux.
* To project explicitly, retain depth `h` and both discharges `q`, set
  horizontal velocity uniform to `q/h`, drop vertical inertia and set
  excess pressure to zero. The horizontal momentum flux becomes
  `q ⊗ q/h + gh² I/2`. Its rest linearisation gives `F = gHη`, transfer
  one and speeds `±sqrt(gH)`. With enrichment disabled use the complete
  [D1 update](models/shallow-water-2d.md), including reconstruction,
  face fluxes, sources, cutoff, boundaries and step rule. A full numerical
  step comparison belongs to U4.

For a fixed patch, the multiplier `R(k)` represents a nonlocal operation.
Substituting cellwise orders gives no interface law. U4 must preserve
the signed input through restriction and return, share face fluxes in
one state, and account for pressure work, base shear and projection losses.
Even at fixed `η,Q,s`, changing uniform order changes modal energy by
`ΔR |A|²/2`. Erasing the base profile also loses `s²H³/24` kinetic energy
per density and area at equilibrium. The [R0 interface tests](precision-adaptable.md)
motivate checking both directions of travel independently of balances.
This trial establishes no local coupling, error guarantee or solver release.

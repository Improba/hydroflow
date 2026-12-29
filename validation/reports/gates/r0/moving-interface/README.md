# A compact pulse crossing a moving pressure-closure interface

A prescribed moving interface changes how much of a smooth incident pulse returns upstream, even
when both conserved quantities balance exactly. For the two-speed model below, moving the interface
towards the incident pulse at half its speed **triples** the magnitude of the reflected elevation
relative to a fixed interface. Moving away at the same speed divides it by three. Enforcing a
stationary matching law on the receding face loses two thirds of the incoming integrated elevation.

This R0 experiment gives a closed-form test of moving-face bookkeeping. It extends the existing
[stationary vertical interface](../../../../../docs/science/precision-adaptable.md#can-accuracy-vary-partway-along-a-channel)
and [whole-domain temporal switch](../wave-switch/README.md) with a different, deliberately
nondispersive surrogate. The coefficients below belong only to this surrogate.

## Equations and interface conditions

Use dimensionless distance and time in a straight channel on the real line. The variables are
surface displacement η and depth-integrated horizontal discharge q. The unit-density linear
conservation law and its flux are

    U = (η, q),    F(U,c) = (q, c²η),    ∂t U + ∂x F = 0.

The second flux prescribes an effective depth-integrated perturbation pressure c²η. In the
uniform limit this is the acoustic form of the linear flat-bed shallow-water equations. Here the
rest state is zero on both sides. A numerical closure coefficient takes speed a to the left of
x = vt and b to its right. This experiment imposes the conservative pressure gradient ∂x(c²η)
and zero concentrated source at the face. The alternative operator c²∂xη would require its own
transmission law when c jumps. The experiment represents no moving bed or physical depth step.

In a control volume moving at speed v, the flux through a face is F − vU. Integrating across
the interface gives continuity of both q − vη and c²η − vq. The conserved integrals are signed
volume perturbation and horizontal momentum per unit density. A right-going characteristic has
q = cη and laboratory speed c. A left-going characteristic has q = −cη and speed −c.
Throughout, |v| < min(a,b), so each side has one incoming and one outgoing characteristic relative
to the face. Prescribe incidence only from the left. At sonic speeds a characteristic is tangent
to the interface. Outside this speed range the incoming data and number of outgoing modes need to
be reconsidered.

For unit incident displacement write r for reflected and d for transmitted amplitude. In the
frame moving with the face the two flux equations become one vector equality,

    (a−v)(1,a) + (−a−v) r (1,−a) = (b−v) d (1,b).

Eliminating d and then recovering it gives

    r = [(b−a)/(a+b)] [(a−v)/(a+v)]
    d = 2a(a−v)/[(a+b)(b−v)].

## Transient check in the laboratory frame

Prescribe a compact pulse at the face with f(t) = cos²(πt/2) for |t| < 1 and zero elsewhere.
Its first derivative is continuous. Each travelling component of laboratory speed s has the
form f(t − (x−vt)/(s−v)), multiplied by its amplitude. At the interface the arguments are equal.
This construction also supplies initial data before incidence and outgoing pulses after crossing.
A sinusoidal component of the face signal has laboratory frequency proportional to |s/(s−v)|.
Thus the same face-frame frequency can give different laboratory frequencies on the three branches.

For a = 1 and b = 3/4 the signs of r indicate an inverted reflected pulse. The energy columns use
the explicitly defined quadratic energy below. [Computed results](results.json).

| Interface v | Reflected r | Transmitted d | Reflected / incident lab frequency | Reflected / incident energy | Interface work / incident energy |
|---:|---:|---:|---:|---:|---:|
| −1/2, approaching | −3/7 | 48/35 | 3 | 6.12% | −5.71% |
| 0 | −1/7 | 32/21 | 1 | 2.04% | 0% |
| +1/2, receding | −1/21 | 16/7 | 1/3 | 0.68% | +47.62% |
| +1/2, equal speeds a = b = 1 | 0 | 1 | No reflected signal | 0% | 0% |

A second check uses the complete pulses. Since the integral of f is one, the initial mass and
momentum are a−v and a(a−v). Final inventories are (a+v)r + (b−v)d and −a(a+v)r + b(b−v)d.
These follow from each pulse's width and direction. The script checks exact rational equality
between final minus initial inventories and the two moving-flux jumps. Both vanish in every
correct run. It separately reconstructs both fields and integrates them in space at seven times
from t = −2 to +2, including partial transmission. The domain spans [−8,8] with quiescent ends
for these tests. Composite Simpson integration splits at the moving face and uses both one-sided
traces. Across correct runs the largest absolute quadrature residuals are 3.05 × 10⁻⁷ for mass
and 2.29 × 10⁻⁷ for momentum.

**Faulty control.** For v = +1/2 compute r and d from the two stationary matching conditions
[q] = [c²η] = 0, where brackets mean right minus left. Propagate with the actual moving pulse
widths. The peak jump in q − vη is −1/3, and the final integrated elevation falls from 1/2 to 1/6.
The momentum jump is exactly zero because both q and c²η are continuous under this faulty law.
Checking only the momentum balance would miss the failure.

## Energy and scope

For a fixed c, multiplying the two equations by c²η and q gives the local energy law with
E = (c²η² + q²)/2 and energy flux G = c²ηq. This is a quadratic energy of the chosen surrogate.
Across the moving face its integrated source equals [G − vE] integrated in time. For a single
travelling pulse E = c²η², so each outgoing energy scales with the pulse width, the local c²
and its squared amplitude. The code checks with exact fractions that the sum of outgoing energies
less the incident energy equals the work at the face, then checks the final-to-initial energy
ratio by quadrature. A conserved pair of mass and momentum budgets can coexist with sizable work
done by the closure change.

For a future moving refinement boundary, record the face velocity, both traces of F − vU, upstream
wave amplitude and the change in modeled energy. This example tests their signs and distinguishes
the fixed-face limit from the equal-closure limit. It does not resolve a multilayer or dispersive
pressure field. Matching vertical traces, evanescent modes, moving grids, boundary acceleration,
oblique incidence and wetting or breaking each require further evidence. A whole-domain temporal
switch lies outside the subcritical speed range of this derivation.

## Reproduce

From the repository root with the Python 3 standard library:

```sh
python3 -I -B validation/reports/gates/r0/moving-interface/check.py
```

All rational identities are exact for the prescribed speeds. The floating-point quadrature uses
2,048 subintervals on each side per sample. The analytical and programmatic checks share an author.

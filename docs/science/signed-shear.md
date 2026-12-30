# Which vertical information must survive refinement?

A velocity profile can carry information that is absent even from its first
two depth integrals. This matters when choosing which quantities to keep on
the coarse side of a [variable-accuracy calculation](../plans/adaptive-physics.md).
The following test isolates this ambiguity before choosing a discretisation.

## Question and conventions

Can a rule using only depth, discharge and the integrated squared base
velocity predict the right-going linear wave frequency to within one eighth
of a cycle for each of two base currents? The [R0 phase request](precision-adaptable.md#3-wave-dispersion-experiment)
is synthetic. It has no engineering accuracy significance.

Take a flat impermeable bed at `z = −H`, a mean surface at zero, constant
density, uniform gravity, inviscid flow and atmospheric surface pressure.
Ignore capillarity and use infinitesimal two-dimensional perturbations.
The background velocity is `U(z) = s(z + H/2)`. Reverse the sign of `s`.
Both base flows have depth `H`, zero discharge, the same hydrostatic pressure
and the same advective momentum flux per unit density and width,
`∫ U² dz = s² H³/12`. Their signed first vertical moment
`∫ (z + H/2) U dz = s H³/12` distinguishes them.

This is a frequency question about two base states. Their perturbed
eigenfunctions need not have identical depth-integrated initial conditions.
The result does not rule out using extra information from observations,
history or a prescribed profile.

## Derivation

Use `exp(i(kx − ωt))` with `k > 0`. Write `d = ω − ksH/2` and
`a = tanh(kH)`. For constant base shear, an irrotational perturbation
satisfies the linear Euler equations. The perturbation potential is
`A cosh(k(z+H))`. The bottom vertical velocity vanishes and the free-surface
kinematic condition sets `A = −i d η̂ /(k sinh(kH))` for elevation amplitude
`η̂`. The linear pressure perturbation satisfies

    k p̂/ρ = (ω − kU) û + i s ŵ
    ∂z p̂/ρ = i (ω − kU) ŵ
    p̂(0)/ρ = g η̂

The last condition is evaluated at the mean surface. Substituting at zero
gives the positive intrinsic branch

    d² + s a d − g k a = 0
    ω = k s H/2 − s a/2 + sqrt(g k a + (s a/2)²).

This is the downstream branch in the surface frame with the surface
velocity added back, following [Ellingsen and Brevik, section 3, equations
25 to 27](https://arxiv.org/pdf/1311.1073). Keep the positive horizontal
direction fixed when reversing the shear. Both tested modes propagate to
the right in the bed frame. The horizontal equation at the bed gives

    p̂(−H)/(ρ g η̂) = (ω + k s H/2) d / (g k sinh(kH)).

The [independent reference](../../scripts/research/shear_modes.py) also
integrates the vertical pressure gradient down from the surface, then
compares the two bed pressures. The residual checks the consistency of
the same physical solution. It is not a second experimental reference.

## Reproducible counterexample

Set nondimensional `g = H = k = 1` and `T = 8π`. Measure unwrapped phase
as `ωT/(2π)`. At `s = ±1/2`, subtracting the two roots gives a separation
of `2(1 − tanh(1))` cycles. By the triangle inequality at least one error
of any common prediction is at least half the separation.

| Case | Angular frequency | Bed pressure transfer |
|---|---:|---:|
| Negative shear | 0.833621 | 0.538141 |
| Still water | 0.872694 | 0.648054 |
| Positive shear | 0.952824 | 0.719343 |

The [machine record](../../validation/reports/research/shear-modes.json)
gives **0.476812 cycle** of separation and **0.238406 cycle** as the best
possible worst error for a common prediction. The requested 0.125 cycle
cannot be met by that rule. The still-water gain is `1/cosh(1)`. A
hydrostatic transfer of one would also miss that pressure response.

Run from the root with Python 3. First require a nonzero exit and pressure
residuals near 0.298 for the deliberately sign-erased negative mode.
Then require exit zero on the signed and still-water controls.

```sh
python3 -I -B scripts/research/shear_modes.py --erase-sign
python3 -I -B scripts/research/shear_modes.py | python3 -m json.tool --sort-keys --indent 2
```

The second command prints the versioned report on the reference machine.
The script states its quadrature bound and numerical roundoff allowance.
Last digits can vary across maths libraries. Require residual checks to pass
and retain the negative control. Do not treat machine roundoff as model error.

## Consequence for the design

Test a signed vertical moment or resolved layer profile before declaring
a transition from a depth average reliable. When a missing profile affects
the requested output, obtain additional input, carry a justified uncertainty
range, or decline the accuracy claim. Never silently assign zero shear to
satisfy a requested tolerance. This calculation establishes a necessary
information test, without validating any proposed layer count, nonlinear
closure, breaking wave, moving shoreline or production solver.

# What happens when pressure detail is dropped while a wave is travelling?

A temporary hydrostatic approximation can launch a backward wave in constant-depth water. With a
smooth packet centred on kH = 3, a quarter-period downgrade produced a backward RMS elevation
amplitude of **57.48%** of incident RMS after the dispersive closure returned. At half a period the
carrier alone recovered its direction, but the packet retained **16.61%** backward amplitude. A
third case recovered both direction and total energy while accumulating **0.881 turns** of phase
error in one mode.

This R0 trial isolates two **temporal** interfaces. Every point in a periodic channel changes
closure at the same instant, then returns. This differs from a stationary boundary between two
vertical approximations and from an instantaneous reduction of a column. The pre-existing
experiments supply the flat-bed dispersion relation, spatial-interface comparison and hydrostatic
flux identity. [Dispersion and spatial
reflection](../../../../../docs/science/precision-adaptable.md#3-wave-dispersion-experiment),
[column reduction](../column-limit/README.md).

## Initial condition and evolution

Use small-amplitude, irrotational, inviscid gravity waves in one horizontal dimension. Use depth H
as length unit and √(H/g) as time unit, so g = H = 1. Write k for the dimensionless wavenumber.
Elevation is η and q is the perturbation of depth-integrated horizontal discharge. For a real field
take the real part of each complex Fourier mode times exp(ikx). All amplitudes can be multiplied by
the same arbitrarily small constant.

For one mode, continuity gives η′ = −ikq. The linearised momentum equation gives q′ = −ik c²η. In
the exact linear closure the horizontal pressure force uses the integral of the wave pressure over
the column. With vertical coordinate z running from bed 0 to surface 1, the perturbation pressure
per unit density solves p″ = k²p, p′(0) = 0, p(1) = η. Integrating p = η cosh(kz)/cosh(k) gives c² =
tanh(k)/k. Hydrostatic perturbation pressure p = η instead gives c = 1. The restoring force
therefore changes at each switch. Hold η and q continuous. Periodic mass and linear horizontal
momentum (the integrals of η and q) stay at their initial zero means in every case. The equations
also preserve constant means if supplied.

Take five wavenumbers k = k₀(1 + j/8), j = −2, −1, 0, 1, 2, with initial elevation coefficients
proportional to (1, 4, 6, 4, 1) and q = cη in the dispersive closure. This specifies a
right-travelling modulated wave on a periodic interval of length 16π/k₀. Propagate dispersively for
one time unit, change closure for a prescribed dwell, restore the dispersive closure and propagate
one further time unit. The reference stays dispersive throughout. Each constant-closure interval
uses the exact oscillator solution, with no spatial mesh or time-integration error. The
repeated-pulse case also inserts a dispersive quarter carrier period after each hydrostatic
interval.

Measure backward RMS elevation divided by incident RMS across the full periodic domain.
Orthogonality makes its square a mean of squared modal ratios weighted by the squared initial
coefficients. Forward gain and unwrapped phase error are per-mode maxima over the entire input band.
All period counts below use the **hydrostatic** carrier period 2π/k₀, except for the dispersive gap
in the repeated-pulse case. [Computed output](results.json).

| Carrier kH | Hydrostatic dwell in periods | Maximum phase error (turns) | Maximum forward amplitude gain | Backward RMS amplitude | Final / initial dispersive energy |
|---:|:---|---:|---:|---:|---:|
| 1 | Zero-duration control | 0 | 0% | < 10⁻¹³% | 1.00000 |
| 0.25 | ¼ | 0.00493 | 0.011% | 1.04% | 1.00022 |
| 1 | ¼ | 0.0540 | 1.61% | 13.70% | 1.03755 |
| 3 | ¼ | 0.141 | 19.63% | 57.48% | 1.66080 |
| 3 | ½ | 0.319 | 11.92% | 16.61% | 1.05517 |
| 1 | 4 | 0.881 | < 10⁻¹³% | < 10⁻¹³% | 1.00000 |
| 1 | ¼, repeated four times | 0.200 | 15.20% | 50.09% | 1.50177 |

## Transfer calculation and energy accounting

To check the propagator algebraically, begin the dwell with a unit right-going mode and let s be its
dispersive speed, θ = k times dwell duration, γ = (s + 1/s)/2 and β = (1/s − s)/2. After hydrostatic
evolution, η = cos θ − i s sin θ and q = s cos θ − i sin θ. Upon restoring dispersion, the forward
coefficient A = (η + q/s)/2 equals cos θ − iγ sin θ. The backward coefficient B = (η − q/s)/2 equals
iβ sin θ. The uniform reference has A = exp(−i sθ), B = 0, apart from common propagation before and
after the dwell. The carrier can thus have B = 0 while neighbouring modes have B ≠ 0. For the
four-period case every mode has θ a multiple of π, allowing all modes to recover direction even as
their phases drift.

In any fixed closure the conserved modal energy in common units is E = (|η|² + |q/c|²)/2.
Differentiating with the two evolution equations cancels the cross terms. When c changes, work
assigned to the closure change is the jump (1/c_new² − 1/c_old²)|q|²/2 in this model energy. The
script accumulates the two jumps and checks them against the final dispersive energy. For the k₀ = 3
quarter-period case these terms are −0.332836 and +0.993632 of initial packet energy. The surplus
remains after restoration and is an artefact of the switching law. At restored dispersion |A|² −
|B|² = 1 per unit incident amplitude, whereas the energy ratio is |A|² + |B|². The jumps account for
the difference despite continuous mass and discharge.

A quarter hydrostatic period followed by a quarter dispersive period gives the carrier transfer
matrix diag(−1/s, −s) in (η,q). Raising it to the fourth power predicts |B| = sinh(4 log(1/s)) =
0.572018 at k₀ = 1, checked against the direct propagation. Repeating an apparently mild downgrade
can amplify an artefact coherently. A new incident state containing a backward component requires
carrying both amplitudes through subsequent transfers.

## A decision for one proposed interval

For a known right-going incident band, test every occupied k over the longest proposed dwell.
Single-dwell conservative upper bounds are

    backward amplitude / incident amplitude ≤ β min(θ, 1)
    forward amplitude gain / incident amplitude ≤ γ − 1
    absolute forward phase error (turns)
        ≤ [(1 − s)θ + (γ − 1) min(θ, 1/2)] / (2π).

The amplitude bounds follow from the expressions for A and B. For phase, exp(iθ)A has real part at
least one and imaginary part bounded in magnitude by (γ − 1) min(θ, 1/2). Its angle stays on a
continuous branch and obeys the same bound in radians. Adding the uniform phase difference gives the
displayed result. All three bounds grow as s decreases on (0, 1]. In this example s is known. A
certified lower bound for s on the same flat-bed problem can replace it conservatively.

Keep dispersion wherever the band's upper bounds exceed an engineer's requested tolerances, or
shorten the proposed dwell and retest. With the earlier trial's illustrative ⅛-turn requirement, the
phase bound permits the k₀ = 0.25 quarter-period interval (0.00495 turns rounded up) and rejects the
k₀ = 3 quarter-period interval (0.1693 turns rounded up). The calculated bounds on backward
amplitude for those cases are 1.60% and 71.08% rounded up. Choosing an acceptable backward amplitude
or gain depends on the observable. For a sequence of intervals, propagate the transfer matrices for
the proposed schedule or keep higher detail. Reusing the single-dwell test independently loses the
phase and direction of the incoming state.

## Replay and limits

From the repository root, using only Python 3 and its standard library:

```sh
python3 validation/reports/gates/r0/wave-switch/check.py
```

The program checks each single dwell against the transfer algebra, verifies each per-mode bound,
balances the energy ledger and reproduces the repeated carrier result. Numerical checks use
floating-point roundoff tolerances. The JSON includes unrounded values, per-case budgets and the
carrier diagnostics. Both derivation and program have the same author.

The exact dispersive closure here applies only to linear free waves over constant depth. The
whole-domain temporal switch preserves two fields by assumption. A moving or spatially local
interface, vertical shear, shocks, breaking, nonlinear pressure work, discrete projection and
computational savings require separate evidence. This supplies a stress test and a rejection
criterion for prospective transitions. D1 solver acceptance and CAP-6 validation still require their
own cases.

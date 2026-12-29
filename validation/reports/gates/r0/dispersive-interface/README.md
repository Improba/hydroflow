# A moving interface between two dispersive vertical approximations

**Small reflection misses a large error.** At face speed 0.23 the reflected power
is about 5.54 parts per million of the incident power. Yet the moving change of
approximation supplies an extra 73.64% of incident power. At least **49.02% of
transmitted power** falls at frequencies where the exact linear water problem has
no outgoing wave to the right in the moving frame. Even a uniform detailed
calculation with this polynomial space admits those spurious waves.

This R0 research test extends the [fixed vertical interface](../../../../../docs/science/precision-adaptable.md#can-accuracy-vary-partway-along-a-channel)
and [moving two-speed test](../moving-interface/README.md). Both sides now
disperse. The experiment uses one potential model in two nested vertical spaces.
The spaces describe irrotational waves. They do not represent freely evolving
layer shear or test a pressure solver.

## Experiment

Use the [flat-bed linear wave assumptions and scaling](../../../../../docs/science/precision-adaptable.md#3-wave-dispersion-experiment)
with depth and gravity one. The face is at x = vt in an infinite channel. Use
even polynomials through degree 2 on the left (level 1), through degree 4 on the
right (level 2). A positive speed expands the coarser region. Impose five incident
elevation tones from the left with angular frequencies σ = 0.95, 1, 1.05, 1.10,
1.15 **at the face**, amplitudes proportional to 1, 4, 6, 4, 1, and zero initial
phase there. Scale the amplitude arbitrarily small. This is a periodic wave train
in the face signal, with modulation period 40π. Changing v at fixed σ also changes
incident laboratory frequencies and wavelengths.

Compare the elevation eight depths ahead of the moving face to a uniform level-2
calculation. For each σ the reference uses the same incident face elevation on the
smallest positive wavenumber among modes whose group velocity exceeds v. This compares
transfers from a prescribed signal. It excludes upstream phase accumulation.
Report RMS of the difference divided by reference RMS over one modulation period.
Compute by summing squared complex differences, weighted by squared incident
amplitudes. The probe includes decaying modes and interference. Per-tone phases in
[the output](results.json) are principal arguments of probe / reference in turns.

| v | Reflected power / incident | Transmitted / incident | Face work rate / incident | Relative probe RMS error |
|---:|---:|---:|---:|---:|
| −0.20 | 0.00000294 | 0.999957 | −0.00003965 | 0.058% |
| 0 | 0.00000030 | 0.9999997 | 0 | 0.350% |
| +0.20 | 0.00000088 | 1.01224 | +0.01224 | 14.27% |
| +0.23 | 0.00000554 | 1.73641 | +0.73642 | 319.51% |

Power is the time mean of G − vE, the laboratory energy flux through the moving face.
The comparison separates two issues. The probe measures the transfer difference from uniform level 2 caused by
changing spaces. The following test exposes a failure shared with level 2.

## A rejection test independent of the approximation

For v > 0 an exact linear wave with k > 0 and positive face frequency must satisfy

    σ = √(k tanh k) − vk < √k − vk ≤ 1/(4v).

The last step completes the square in √k. For k < 0 the positive laboratory
frequency branch travels left. The negative frequency branch can have σ > 0
only if v exceeds its positive phase speed. Its group speed is smaller than its
phase speed because tanh(|k|)/|k| decreases. Neither can carry energy away to
the right of the face. Thus 4vσ ≥ 1 rules out any transmitted propagating wave
in that direction. This is a sufficient exclusion only.

At v = 0.23 this excludes σ = 1.10 and 1.15. Level 2 transmits both with k above
26. In contrast, at σ = 1.05 its three positive real roots are approximately
3.192, 8.883 and 22.680. The middle root is incoming from the right and has
zero amplitude here. The other two carry 100.61% and 18.55% of that tone's
incident power. The larger k alone violates the first strict bound at that k.
The reported 49.02% counts only the two wholly excluded frequencies. A value
of zero for this diagnostic does not establish accuracy. A moving numerical boundary
can outrun the corresponding exact waves while a truncated model still
propagates a short wave ahead of it. Check the available modes before accepting
any proposed speed and frequency band.

## Derivation of the moving law

Write the potential as a coefficient vector P(x,t) in orthonormal even Legendre
polynomials on [0,1] measured from the bed. The jth basis function is the
ordinary Legendre polynomial of degree 2j times √(4j+1). Let b be the vector of
surface values, S = bᵀP and K the Gram matrix of vertical derivatives. Use the
appropriate leading block on each side. Padding the smaller vector with zero
preserves the potential and its vertical derivative. The following is one
choice of variational coupling. Use action density

    L = (S_t² − |P_x|² − PᵀKP)/2.

This gives the fixed-interface bulk equations from the earlier test. Vary P
subject to a continuous potential trace. Integration by parts in space and time
gives the interior equation and boundary conditions, with [ ] denoting right
minus left and Π projection onto the smaller space,

    P_xx − KP − b S_tt = 0,
    [P] = 0,       Π[P_x + v b S_t] = 0.

Indeed the space-time normal on the left is proportional to (1,−v) in (x,t)
coordinates, and trace variations lie in the smaller space. Set η = −S_t,
q = (P_x)₀, and integrated perturbation pressure p = −(P_t)₀. Testing the
bulk equation against the constant basis function gives η_t + q_x = 0.
Mixed derivatives give q_t + p_x = 0. The projected condition gives [q − vη] = 0.
Differentiating the common constant coefficient along the face gives
[p − vq] = 0. These are signed volume and linear horizontal momentum balances.

Multiplication by P_t gives E_t + G_x = 0 on each open side, where

    E = (S_t² + |P_x|² + PᵀKP)/2,     G = −P_tᵀP_x.

Put W = P_t + vP_x on the face and A = I − v²bbᵀ in the larger space. W is a
common trace in the smaller space. The second boundary condition becomes
ΠA[P_x] = 0. Substitution of P_t = W − vP_x gives

    [G − vE] = −Wᵀ A[P_x] + (v/2)[P_xᵀ A P_x]
             = (v/2)[P_x]ᵀ A[P_x].

The cross term with the left gradient vanishes by projection. A is positive
definite here since 15v² < 1. Consequently a receding interface adds energy
whenever the gradient jumps. This is work of the change in representation.
No physical bed or actuator supplies that power in the target water problem.

## Modes and independent checks

Use real parts of amplitudes times exp(ik(x−vt) − iσt). Laboratory frequency
ω = σ + vk can be complex for evanescent modes. Compute roots from the rational
dispersion relation Uₙ in the earlier note. Starting with u = 0, replace
u by k²/(2j−1+u) for j descending from 2n+1 to 1. Set u = ω². For every root
compute a unit elevation mode and check directly

    (k² I + K − ω² bbᵀ) P = 0,     iω bᵀP = 1.

For these degrees the entries of K are bᵢbⱼ d(d+1)/2 with d = 2 min(i,j),
by integrating the polynomial derivatives. The program checks simple polynomial
roots and counts real roots with exact rational arithmetic. It checks all
computed roots in the matrix equation. For each real root, differentiating
the matrix equation and multiplying by P* gives group speed kω|P|² under this
normalisation. All real roots tested have positive ω. Keep outgoing waves by
the sign of group speed minus v, plus modes decaying at the corresponding
infinity. Suppress every incoming mode except the prescribed one. Solve the
three trace and two projected derivative equations for two left and three right
amplitudes. The uniform control has three unknowns per side.

For a real root the mean energy is 1/2 by the matrix identity. Relative power
is (kω|P|² − v)/2 times squared amplitude. Compare its sum on each side to the
direct trace evaluation of G − vE using **all** modes and their cross terms.
Time averaging a real harmonic product gives half the real part of the conjugate
product. Check the work formula separately. As a further check, the imaginary
part of P* times (P_x + v b S_t) is continuous by matching. In a uniform side
its derivative in the moving coordinate vanishes by the harmonic bulk equation.
Spatial averaging there removes distinct real-root cross terms and decaying
terms, giving the same power balance weighted by 1/ω on each branch.

**Faulty control.** Omit v b S_t only in the matching equations at v = 0.23,
σ = 1.05. The modified system still solves and horizontal momentum still balances.
The relative mass-flux jump has amplitude 0.4262 per unit incident elevation.
The measured power jump differs from the correct work formula applied to the faulty field's one-sided gradients
by 2.639 times incident power. Both checks reject this control.

## Reproduce

From the repository root with Python 3.12, SymPy 1.14.0 and mpmath 1.3.0,

```sh
dir=validation/reports/gates/r0/dispersive-interface
python3 -I -B "$dir/check.py" | cmp - "$dir/results.json"
```

The program uses 55 decimal digits and checks algebraic residuals below 10⁻³⁸
before printing 12 significant digits. This arithmetic check sets no engineering
tolerance. Each tone has a uniform control with zero reflection, work and probe
difference to that precision. The checks and derivation share a Codex GPT-6
author, 29 December 2026. Independent review remains separate.

This benchmark excludes tangencies, acceleration, multiple interfaces, initial
transients, grid error, shocks, wetting and breaking. The chosen speeds and band
stress mode selection. They do not establish safe limits for other speeds,
vertical spaces or multilayer closures. Testing a finite incident packet with
a common upstream source and a resolved pressure field remains open.

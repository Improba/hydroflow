# Can an energy bound afford a local change of vertical detail?

Q12-M is a prospective mathematical screen, capped at two working days.
It tests whether one specified sufficient error certificate is already
too loose to support a mixed calculation. It does not evolve a mixed
state, measure runtime, reopen U4 or activate U5. A rejection concerns
this certificate and layout, not the accuracy of the mixed equations.

[Q12-E](distant-results.md) established a cheaper uniform far request
and a qualifying uniform cubic for the joint request. Its timings cannot
be multiplied by a region length. The [Q12-S envelope](packet-spacing.md)
bounds an Airy component on a limited rectangle, not a mixed-state error.
The failed cubic/quintic placements remain rejected.

## Fixed candidate and control

Retain every Q12-E input: the periodic 512 m domain, 8,192 cells,
h = 1/16 m, dt = 1/32 s, 7,168 steps, 111 positive launch modes,
both temporal branches, and the 833 scored saves from 120 to 224 s.
Use the same Airy target, complete Fourier observation and seven gates
at x = 100 and 170 m. Keep known zero current and shear; refuse other
or missing shear. No new placement, grid, window or spectrum search.

Use the [Q12-J basis and weak work law](wave-junction.md):
b0 = y and b1 = (y^3-y)/2. Faces strictly inside 170 < x < 266 m
have b0 only. All other faces, including both endpoints, are cubic.
These endpoints follow the pre-existing distant rectangle, not measured
mixed errors. Apply this fixed layout from launch, including before
120 s. Do not truncate packet tails. The periodic seam stays cubic.

Let T inject native mixed face coefficients into the uniform cubic
coordinates, filling absent shape coefficients with zero. Let Rc drop
those same coordinates, so Rc T = I. With Mc the uniform cubic kinetic
matrix and Bc its top-discharge divergence, define

    M = T^T Mc T,       B = Bc T,
    H = h diag(I,M),    J = h [ 0   -B ],
                              [ B^T  0 ]
    H (u[n+1]-u[n])/dt = J (u[n+1]+u[n])/2.

The state is u = (eta,psi). M is positive definite and J is skew
symmetric, including both transitions and the periodic seam. Thus
E = u^T H u/2 is exactly conserved by midpoint in exact arithmetic.
Sharing an actual face profile and using transpose forces is essential.

Define the mixed initial state by the existing kinetic initialization:
use the Q12-E eta and every face top discharge Q, and minimize psi^T M psi
over the remaining shape coefficients at these fixed Q. This is a
definition, not permission to perform that solve in this screen.

## The sufficient certificate being screened

Let uc[n] be the unchanged, independently verified uniform cubic
discrete trajectory from [Q12-E](distant-cost.md). Form the trial state

    z[n] = (eta_c[n], Rc psi_c[n]),
    r[n] = H (z[n+1]-z[n])/dt - J (z[n+1]+z[n])/2.

No mixed evolution is needed to evaluate a component of r. Since
truncation preserves Q, the elevation residual is zero. Define
delta[n] = (I-T Rc) psi_c[n] and dot(delta)[n] by endpoint difference
over dt, not an analytical time derivative. The face residual is

    r_psi[n] = -h T^T Mc dot(delta)[n].

For the hypothetical exact mixed solution let e[n] = u[n]-z[n].
The Cayley update is an H-isometry. Its forced resolvent has norm at
most one in the H metric, since H^(-1/2) J H^(-1/2) is skew symmetric.
Consequently the following radius is a valid, possibly very loose bound:

    ||e[N]||_H <= R[N],
    R[N] = ||e[0]||_H + dt sum_(n<N) ||r[n]||_(H^-1).

For a fixed linear observation ell, beta = sqrt(ell^T H^-1 ell) gives
|ell^T e[N]| <= beta R[N]. Use right-going elevation in physical units,
with exactly Q12-E's full resolved Fourier interpolation, de-averaging,
adjacent-face discharge mean and physical Airy speed. It is linear in
(eta,psi); do not filter it down to the launch band in a mixed state.
Because z retains eta and Q, this trial observation equals the cubic's.

At either probe let a be the 833-sample Airy right-going history, c the
cubic history, and G = ||c-a||_2. The proposed sufficient history test is

    G + beta sqrt(sum_s R[n_s]^2) <= 0.35 ||a||_2.                (1)

The available absolute history margin is m = 0.35 ||a||_2 - G.
Use the actual pinned histories, not rounded report values. This screen
addresses only this necessary member of the seven gates. Surviving it
cannot certify pressure, peak, arrival, reflection or the joint request.

## A cheap necessary condition: one face suffices

Let j0 be the face at x = 170 m and j1 its right neighbour at 170+h.
The b1 coefficient at j1 is removed; j0 itself remains cubic. In the
uniform matrix K01 = 0 and G01 = -1/15. Only j1 contributes to the
retained b0 residual at j0. Its exact value and diagonal weight are

    r_i[n] = -h dot(psi_c,1)[n,j1] / (15 h^2),
    H_ii = h (1 + 2/(3 h^2)).

For any positive definite H, Cauchy-Schwarz gives
||r||_(H^-1) >= |r_i|/sqrt(H_ii). Discarding the nonnegative initial
error and all other information therefore gives the lower bound

    L[N] = dt sqrt(h)/(15 h^2 sqrt(1+2/(3 h^2)))
           * sum_(n<N) |dot(psi_c,1)[n,j1]| <= R[N].             (2)

This is a lower bound on the certificate's radius, not on the true
solution error. Absolute increments cannot cancel. Evaluate the one
face's uniform cubic coefficient using its frozen 111-mode solution,
including both branches and the actual midpoint frequencies. The
initial launch and profile minimizer remain those of Q12-E.

Write ell_eta for the elevation portion of the physical right-going
observation. Since H is block diagonal,

    beta >= beta0 = ||ell_eta||_2 / sqrt(h).

This lower bound needs no pressure or mixed mass solve. It includes the
factor 1/2 in the directional split. For an independent check, let
S_j = sin(k_j h/2)/(k_j h/2), S_0 = 1, k_j = 2 pi j/512 and Ncell = 8192.
Real Fourier Parseval gives, with x the probe and origin = h/2,

    beta0^2 = [1 + 2 sum_(j=1..Ncell/2-1) S_j^-2
                 + cos(pi (x-origin)/h)^2 S_(Ncell/2)^-2]
              / (4 Ncell h).

Count the real Nyquist coefficient once; it vanishes at both specified
cell-edge probes. Retain all resolved frequencies in this norm.
The resulting necessary condition for certificate (1) is

    beta0 sqrt(sum_s L[n_s]^2) <= m.                            (3)

A strict, verified violation at either probe proves that this certificate
cannot establish even the elevation-history gate. Stop without computing
the complete residual norm or any mixed trajectory.

An earlier stop is possible. After accumulating through step n, let q
be the number of scored saves with n_s >= n. Since R is nondecreasing,

    beta0 sqrt(q) L[n] > m                                     (4)

already rules out (1). Uncomputed future residuals and unknown initial
error can only enlarge that certificate. Evaluate (4) as the scalar
series streams; use (3) if it reaches the final save.

## Work ledger and independent checks

Before execution, freeze the source revision, exact reference histories,
formulae, scalar evaluator, rounding policy and reports. The first stage
has no global matrix factorization, inverse, timestep solve or native
field archive:

| Work | Algebraic budget |
|---|---|
| One-face cubic history | O(K Nt), K = 111, Nt <= 7,168; store O(K) recurrence data |
| Radius and early test | O(Nt), retain O(833) saved radii or streaming sums |
| Observation lower norm | O(Ncell), using Parseval; no matrix inverse |
| Reference margins | O(K Ns) if regenerating two cubic and Airy probe histories, Ns = 833 |

All steps from launch count, not just saved steps. A uniform modal
recurrence is permitted only after independent verification against the
closed discrete solution. It is not a mixed-state evolution. Ledger
counts describe arithmetic scaling, not milliseconds or speedup.

Check the residual sign and factor directly by assembling just the
neighbouring cubic Gram blocks, independently of the scalar formula.
Check constant trial states and an identical-space layout: both give
zero residual. A deliberately omitted boundary term must disagree
with the direct weak residual. Check the midpoint endpoint difference
against the modal recurrence, including both branches. Verify the
observation normalization by direct Fourier weights and Parseval,
including mean, off-support and Nyquist tests from Q12-E. Synthetic
scalar controls must exercise both sides and equality of (3) and (4).

For a mathematical stop, enclose beta0 and L from below and m from above
with controlled rounding, including trigonometric inputs, modal histories
and norms. Report a strict lower-versus-upper separation. Agreement of
two binary64 calculations to 1e-10 alone is not a rounding certificate.
If reliable enclosures are unavailable, label a numerical indication
inconclusive. Do not infer rejection by rounding near the threshold.

Computing the full proposed certificate would require the mixed initial
minimizer and mass dual norms, after an additional reviewed protocol.
The sparse mass and initialization matrices have nearest-face block
structure plus a periodic seam. With p_j in {1,2}, a suitable direct
factorization has O(sum p_j^3) setup and O(sum p_j^2) storage and work
per solve, including explicit treatment of the cyclic corner. Exact
residual norms at every step need up to Nt mass solves; each additional
observation dual norm needs its own solve. Count those costs before
authorizing that stage. No midpoint mixed evolution is part of Q12-M.

## Decision and limits

- **Certificate ruled out:** a reviewed strict violation of (3) or (4).
  Preserve the scalar evidence and stop this layout/certificate screen.
  This does not prove that the mixed solution fails the signal gate.
- **Necessary condition survives:** every prescribed check passes and
  no verified violation occurs. This is not a sufficient bound or a
  reason to run a mixed model. Review the cost of obtaining the full
  certificate first; retain the qualifying uniform cubic comparator.
- **Abstain:** missing pinned histories, inconsistent independent checks,
  unsupported shear, unreliable rounding, ambiguous threshold, or expiry
  of the two-day cap. Keep the failed or incomplete evidence. Do not
  tune the interval, replace the selected component or alter a gate.

There is a structural risk, not yet a numerical result: this energy
certificate accumulates absolute forcing over the complete journey and
uses the unrestricted point-observation norm. It discards cancellations
and can become useless even for an accurate mixed solution. The cheap
necessary condition is specifically intended to detect that situation
before paying for a full certificate. The Q12-S tail envelope cannot
repair this loss of information. A different certificate would need a
new independent protocol, not an unreported adjustment after failure.

U4 remains rejected, U5 deferred and D1 unchanged. This screen neither
qualifies a shared-state solver nor establishes regional cost savings.

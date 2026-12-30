# Finite enriched region signal protocol

Q12-P tests two stationary cubic to quintic transitions on the
[higher-band packet](detail-protocol.md). Freeze this protocol, the reference,
the scoring controls and the independent field checker before mixed replay.
The [research plan](../plans/adaptive-physics.md#finite-region-with-two-transitions)
caps the screen at two days. The question is whether both placements and both
journeys meet the existing signal limits.

## Layout, state and launch

Use the Q12-H linear still-water setup with unit width, depth, gravity and
density. Require an explicit finite real zero shear. Refuse missing,
nonnumeric, complex, Boolean, nonfinite or nonzero shear. Use spacing `h = 1/16 m`,
midpoint step `dt = 1/32 s` and the complete analytical tails and wall image.
Geometry O has 2,048 cells on `[0,128)` m, 6,432 steps and 1,609 saves through
201 s. Geometry W has 1,024 cells on `[0,64]` m, 12,056 steps and 3,015 saves
through 376.75 s. Both save every four steps from launch to the final step.

Run the same four layouts in each geometry. Face j is at `x = j h`.

| Layout | Face degrees |
|---|---|
| Uniform cubic | Degree three at every face |
| Uniform quintic | Degree five at every face |
| Region 26 to 46 m | Degree five only at faces 417 through 735 |
| Region 22 to 42 m | Degree five only at faces 353 through 671 |

All other faces in a regional layout, including both interval endpoints, are
cubic. The two placements mirror one another about 34 m. Probe U is at 20 m
(face 320) and probe D is at 48 m (face 768). Both are outside both regions.

Advance one state on the entire domain. The state contains cell elevation
`η` and one native cumulative discharge `ψ = Σ bᵢ xᵢ` on each active face,
with `b₀ = y`, `b₁ = (y³ − y)/2` and
`b₂ = (7y⁵ − 10y³ + 3y)/8` at height `y` above the bed. The cubic uses the
first two functions. Extend it by zero in the third coefficient in a mixed
cell. Transpose the same inclusion on forces. Treat the two periodic seam
faces as one unknown and impose a zero profile at both rigid walls.
The [junction equations](wave-junction.md#one-state-and-its-work) specify
the weak midpoint update and pressure work at each transition. Use fixed
degrees and advance all native coefficients through this law.

Launch with Q12-H modes 43 through 55, Gaussian carrier 49, width
`0.22 m⁻¹`, center 10 m and summed elevation amplitude `A = 0.001 m`.
Set `η` to the analytical cell averages. The Q12-H launch discharge on the
faces uses the analytical discharge component with speed `ω/k`, multiplied
by `sinc(kh/2)/cos(kh/2)` for each mode, with `sinc(z) = sin(z)/z`.
This gives the analytical cell discharge under the arithmetic adjacent-face
mean. Use the odd discharge image in W and set both wall profiles to exactly
zero. Determine all coefficients other than `Q = ψ(1) = x₀` by minimizing
the discrete kinetic energy at fixed analytical face Q. Advance the state
from this initialization. Check the original launch array at every cell
and face for elevation, cell discharge and face discharge.

## Native trace and independent physical checks

Send the actual native arrays to an independent reducer in consecutive
blocks. The block starts at `first_step`, a multiple of four, and covers
`4 ≤ b ≤ 64` steps, also a multiple of four. Arrays are finite, real binary64 and
C-contiguous, with time first. Repeat shared endpoints exactly between
blocks. The two copies of the O seam are equal, the W wall profiles are
zero, and the cubic's unused `b₂` coefficient is zero.

| Array | Shape | Meaning |
|---|---|---|
| `eta` | `(b+1,n)` | Elevation at step endpoints |
| `psi` | `(b+1,n+1,3)` | Face coefficients in `b₀,b₁,b₂` at step endpoints |
| `pressure` | `(b,n,4)` | Midpoint cell pressure coefficients in `1,y²,y⁴,y⁶` |
| `bed` | `(b/4+1,n)` | Instantaneous bed pressure, including both saved endpoints |

Use the actual native midpoint pressure used for the pressure law. The
saved pressure comes from the same spatial operator at the endpoint with
its own acceleration solve `M a* = Bᵀη`. Here `D` is the right minus left
face difference divided by `h`, `Bψ = DQ` and `M` is the kinetic Gram matrix.
Send no precomputed pressure residual, reconstructed directional history or
analytic replacement in place of a native field.

The [independent checker](../../scripts/research/check_region.py) uses
monomials and eight-point Gauss-Legendre quadrature on `[0,1]`. It reads
the actual endpoint and pressure arrays. Recover `a = (ψⁿ⁺¹ − ψⁿ)/dt`
and the midpoint averages directly. Check each cell and active face at
every step, including the periodic seam or the wall cells.

- Require `η̇ + DQ_mid = 0`, `P_mid(1) = η_mid`, `P_mid′(0) = 0` and
  `P_mid′(y) = Da(y)` at the eight Gauss points. The even pressure space
  imposes the bed gradient exactly.
- For each active face, use `v = y,y³` and include `y⁵` on quintic faces.
  Require `∫ v′ a′ dy = ∫ v′(P_left − P_right) dy / h`. This tests the
  shared pressure-force law using the same two traces regardless of the
  degrees of the adjacent faces. Report each mixed cell and its two
  adjacent test faces separately as well as the full-domain maxima.
- Assemble a separate sparse `M` by applying the Gauss rule to monomial
  values and their derivatives, with no rigid-wall unknowns. At launch
  and every save, independently test kinetic stationarity with respect to
  `y³ − y` and, on quintic faces, `y⁵ − y`. These tests hold Q fixed.
- Independently solve `M a* = Bᵀη` for every saved elevation and compare
  `η − ∫ Da* dy` with the actual saved bed pressure at every cell.

All numerical checks above use a maximum absolute cutoff of `1e-10` times
the relevant wave scale. Use `A` for elevation, `Q₀ = A sqrt(gH)` for
discharge and the kinetic stationarity test, `P₀ = ρgA` for pressure,
`A/t₀` for continuity, `Q₀/t₀` for the monomial force residual, and `P₀/H`
for the pressure gradient, with `t₀ = sqrt(H/g)`. All scales evaluate to
`0.001` in this unit setup. Index residual maxima by step and cell or face,
with the quadrature or test index for checks with several local values.

## Preflight and adverse checks

Reproduce the analytical eligibility and the clean and adverse scorer
controls from [Q12-H](detail-protocol.md#signal-gates-and-controls). These
include omitted return, a one-carrier-period delay, hydrostatic pressure,
constant discharge and injected spurious reflection. Require known zero
shear and check refusal of unsupported values.

Before a mixed replay, test the independent checker with eight-step,
12-cell manufactured O and W cases. Use both uniform degrees and strict
quintic face intervals `(2,8)` and `(3,9)` in face indices. The clean
states use independently integrated monomial moments and the constrained
minimum at nonzero initial elevation and discharge. In separate adverse
records for each mixed cell, add `10⁻⁶` in the respective SI units to
the higher face coefficient on the adjacent quintic face at endpoint one,
the midpoint pressure as `10⁻⁶(y² − y⁴)`, one saved bed value at step four,
and one cell elevation at endpoint one. Require rejection respectively
by the local horizontal-force, pressure-gradient, saved-pressure and
continuity checks. The higher face fault preserves Q. The midpoint
pressure fault preserves the bed and surface pressure values.

Run both uniform controls with the same native checks on the full Q12-H
grids. Compare the saved native elevation, discharge and pressure histories
and every full-cadence probe for these raw fields and both directional
elevations with the pinned Q12-H controls, to `1e-10` of each natural scale.
Require the previous signal pattern of a cubic return miss and a passing
quintic. A missing control,
malformed trace, numerical-check violation or uniform disagreement makes
the screen inconclusive.

## Observations and decision

Derive cell discharge as `(Q_L + Q_R)/2`. At every save use the full
native elevation and discharge in the frozen Q12-H Fourier split.
Extend W with even elevation and odd discharge. Use every nonzero spatial
mode and report the mean separately. Evaluate each raw or directional
probe field as the mean of the two cells adjacent to its face. Keep the
complete analytical fields, including tails and image, for the pressure
and raw depth comparisons.

| Geometry | Passage or reflection | Direction | Probe | Inclusive window (s) |
|---|---|---|---|---|
| O and W | Incident | Right | U | 0 to 78.5 |
| O and W | Outbound transmitted | Right | D | 62.75 to 180.5 |
| W | Wall reflected | Left | D | 164.875 to 282.625 |
| W | Return transmitted | Left | U | 259 to 376.75 |
| O | Spurious reflection | Left | U | 0 to 201 |
| W | Spurious reflection | Right | D | 196.25 to 318.625 |

Use the [frozen scorer](../../scripts/research/detail_scoring.py) with
those windows and the index-49 carrier period. Apply every passage gate.

| Signal | Limit |
|---|---|
| Directional elevation absolute peak ratio | `[0.90, 1.10]` |
| Directional elevation relative L2 history error | `≤ 0.35` |
| Absolute signed lag | `≤ 1/8` of the carrier period |
| Difference of largest signed raw saved depths | `≤ 0.10 A` |
| Difference of raw pressure RMS values | `≤ 0.05 P₀` |
| Raw pressure relative L2 history error | `≤ 0.35` |
| Peak pointwise reference-subtracted directional reflection | `≤ 0.03 A` |

Measure lag by unnormalized cross-correlation of the cropped, zero-extended
signals over integer save lags up to half the window length. A zero series,
tied maximum or search-endpoint maximum fails. Keep the signed lag and
carrier phase. Require the previously frozen eligibility checks, including
the reference peak of at least `0.2 A` for every passage.

Report each gate and failing comparison for every layout and both
geometries. Retain the full probe histories, trace digests in canonical
little-endian binary64 order, numerical maxima and worst indices. Stream
step arrays for checking and retain each logical endpoint only once in the
digest. Each probe row contains time, then U and D for each of elevation,
discharge, pressure, right-going elevation and left-going elevation in that
order. A reproducible signal miss in either geometry rejects that layout.
The screen passes only if both placements meet every gate. A pass permits
preregistration of a separate U4 experiment for structure, full budgets
and cost. The previous U4 decision remains in force.

## Reproduction before candidate replay

Use the [Q12-H environment](detail-results.md). Run the
[preflight](../../scripts/research/region_preflight.py) from the repository root.
Compare stdout with the [control record](../../validation/reports/research/region-controls.json).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python -I -B scripts/research/region_preflight.py
```

The [manufactured controls](../../scripts/research/region_controls.py) use
contiguous enriched faces to distinguish the two transitions. The
[trace reducer](../../scripts/research/region_observations.py) also rejects
eight malformed blocks before testing any packet.

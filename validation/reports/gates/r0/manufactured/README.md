# Manufactured solution for two counter-rotating vortices

[The L10 draft](../../../../cases/l10-manufactured-vortex/case.toml) supplements
[A12](../../../../cases/a12-onde-simple/case.toml), which retains the simple wave and its original inputs.
L10 exercises both momentum equations and a spatially varying bed force on a square with four slip walls.
The construction uses only initial water depth, discharges and fixed terrain admitted by the
[2D model](../../../../../docs/science/models/shallow-water-2d.md). It requires no distributed water
source, artificial body force, friction or time-dependent boundary data.

## Inverse construction

Choose constant depth H and the velocity stream function
`ψ = U sin(X) sin(Y)/(2k)`, with `k = π/L`, `X = kx`, `Y = 2ky` and `V = U/2`.
On the square from 0 to L along each axis, differentiating gives

```text
u =  ∂ψ/∂y =  U sin(X) cos(Y)
v = -∂ψ/∂x = -V cos(X) sin(Y)
```

Mixed derivatives commute, so the mass equation holds for constant depth. The stream function
vanishes on all four walls, giving zero normal velocity. The flow is steady. Constant depth makes
the pressure gradient zero. Using zero divergence to expand the conservative momentum fluxes gives

```text
u ∂u/∂x + v ∂u/∂y =   k U² sin(X) cos(X)
u ∂v/∂x + v ∂v/∂y = 2 k V² sin(Y) cos(Y)
```

Each acceleration depends only on its own coordinate. Integrating their negatives divided by gravity
gives the manufactured bed with zero elevation at the origin,

```text
z = -(U² sin²(X) + V² sin²(Y))/(2g).
```

The two accelerations balance the two components of the slope force throughout the square.
The maximum speed is U, attained at the midpoint of the lower wall, since
`u² + v² <= U² (sin²(X) + cos²(X))`. The chosen peak Froude number therefore bounds the entire field.
The depth stays above the dry cutoff. These identities concern the continuum. A finite-volume scheme
has no obligation to preserve this moving equilibrium to roundoff.

## Projection and future test

For cell indices i and j starting at zero, evaluate terrain at `((i+1/2)d, (j+1/2)d)` with `d = L/N`.
Use the same point to evaluate `(H, Hu, Hv)`. Keep H and multiply both discharges by
`sinc(kd/2) sinc(kd)`, where `sinc(a) = sin(a)/a`. This yields the exact averages for initialization
and for comparison at the final time. Each sine or cosine integrates over a centered interval to its
central value times the interval length and the corresponding sinc factor.

For each conserved variable separately, compute `E_N = d² Σ |cell value - exact mean|` over every cell.
Keep the CFL fixed, shorten the final step to land at the specified time and retain all three errors
and both adjacent slopes. Zero, negative or nonfinite errors invalidate the series under the
[protocol](../../../../../docs/science/protocol.md). In particular a frozen initial state cannot
demonstrate convergence. The minimum slope for each quantity is a separate metric. No minimum
is proposed. See the [limitations of finite-grid order claims](../order-review/README.md).

## Replay and scope

Run at repository root with Python 3.11 or later in an isolated environment using the
[pinned dependencies](../../../../references/requirements.txt).

```sh
report=validation/reports/gates/r0/manufactured
python -B "$report/balance.py" | diff -u "$report/results.json" -
```

[The program](balance.py) differentiates the conservative fluxes directly, independently of the
stream-function calculation above and of any engine or numerical oracle. It checks altered fields
and equations first. [The output](results.json) records the signed residuals in mass, x momentum
and y momentum order. Flattening or reversing the bed and omitting mixed transport each leave
both momentum residuals nonzero at the witness point. Reversing the transverse discharge breaks
continuity. Translating the pair produces a wall leak. A center sample alone misses the cell mean.
The positive checks use symbolic identities for all coordinates and cell widths. Decimal values
for the first cell on each grid are illustrative. The program reads numerical parameters from
the case, verifies the program digest and records the case digest. It does not interpret formula
strings in TOML. Compare those strings against the derivation when reviewing changes.

Codex (GPT-6, 29 December 2026) authored the construction and performed the symbolic and format checks.
Independent review remains pending. Gravity follows `delestre2013swashes` in the
[bibliography](../../../../../docs/science/bibliography.md). The geometry, amplitude and duration are
synthetic choices fixed in the draft before calculation. The construction has no published physical
parameter set. Resolve parameter provenance, obtain independent residual verification, check smoke
cost and establish finite-grid bounds with theory and independent replay before considering promotion.
This report supplies no solver verdict, threshold approval or R0 gate decision.

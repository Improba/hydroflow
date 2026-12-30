# Dispersion of the uniform wave packet

This [technical diagnostic](../plans/adaptive-physics.md#uniform-diagnostic)
asks how much of the [failed return](patch-trial.md#where-accuracy-failed)
can be explained on a uniform grid. The [Fourier replay](../../scripts/research/uniform_packet.py)
evaluates the [U4 equations](patch-physics.md) directly at the saved times.
It uses the [prescribed launch and probes](patch-protocol.md), with no
measured input or fitted phase. The measurements were known before this
analysis. The linear, flat, fully wet channel has unit depth, gravity and
density. The replay requires explicit zero shear.

## Column and pressure

Let `y=z+1` run from bed to surface. For positive physical wavenumber `k`,
write `θ=k Δx/2`, `κ=2 sin(θ)/Δx` and `X=κ²`. A Fourier exponential evaluated
at the native face and cell positions converts the staggered difference
to `iκ`. Write the cumulative face discharge as `Q f(y)`, with `f(0)=0`
and `f(1)=1`. The [column minimisation](vertical-closure.md) gives

    R = min ∫₀¹ (f'² + X f²) dy
    E_t = −iκ Q              R Q_t = −iκ E
    p_b = G E                G = 1 − (X/R) ∫₀¹ f dy.

Here E is cell elevation. At a saved instant the pressure gradient is
`iκ Q_t f` and surface pressure is E. Thus G uses instantaneous acceleration,
even with midpoint time stepping. Track the bed slope `S=f'(0)` separately.
The continuous shape `sinh(κy)/sinh(κ)` gives `R=κ coth(κ)`, `G=sech(κ)`
and `S=R G`. That last identity need not hold in a finite space.

**Piecewise linear.** For N equal intervals start with one element of
diagonal `r=N+X/(3N)` and off-diagonal `−b=−N+X/(6N)`. Joining two equal
blocks gives the middle value `m(L+U)` for endpoint values L,U, with
`m=b/(2r)`. Eliminating it replaces `(r,b)` by `(r−bm,bm)`. Repeat to span
the depth. Then `R=r`, `G=b/r` by the constant test in the weak equation,
and `S=N product(m)` by following the leftmost interval. For N=2,4,8 the
final b is nonnegative, yet S becomes negative for `X>6N²`.

**Odd polynomials.** The exact shape expanded in X starts with y and
`X(y³−y)/6`. Successive terms are odd polynomials vanishing at both ends.
Use y alone, then allow `y³−y`, then also `y⁵−y` as free corrections.
Equivalently write `f=Σ a_i y^i` over the odd powers up to degree d, with
`Σ a_i=1`. Stationarity gives

    K_ij = ij/(i+j−1) + X/(i+j+1)
    K a = R 1             S = a₁             ∫₀¹ f dy = Σ a_i/(i+1).

Elimination gives these polynomials for `R=F/D`, `G=P/F`, `S=L/D`.

| d | D | F | L | P |
|---|---|---|---|---|
| 1 | 1 | 1+X/3 | 1 | 1−X/6 |
| 3 | 1+2X/21 | 1+3X/7+X²/105 | 1−X/14 | L+X²/280 |
| 5 | 1+4X/33+X²/495 | 1+5X/11+2X²/99+X³/10395 | 1−X/22+X²/792 | L−X³/33264 |

Nesting reduces the excess in R, which equals the squared energy norm
of the shape error by stationarity of the continuous minimiser. This
explains why phase can improve faster than local quantities. At degree
three the slope changes sign beyond X=14 while pressure stays positive.
At degree five the slope stays positive but the pressure numerator
eventually becomes negative. Both continuum quantities are positive at
every finite κ. A small absolute error can hide a wrong sign.

## Propagation and observations

Factor out each launch amplitude times `sinc(θ) exp(ik(x−12))`. The sinc
integrates over a cell. Write `h=cos(θ)` for the map from faces to the
cell discharge `q=hQ`, `c=sqrt(tanh(k)/k)` for the continuum speed and
`u=1/sqrt(R)`. The prescribed initial cell pair `(1,c)` requires the face
value `Q=c/h`. The eigenvectors `(1,±u)` therefore generally require both
branches. Midpoint maps an eigenvalue λ to `(1+λ Δt/2)/(1−λ Δt/2)` per
step, preserving each eigenvector and giving

    ν = 2 atan(κ u Δt/2)/Δt
    A± = (1 ± c/(hu)) exp(∓iνt)/2
    E = A+ + A−              q = hu (A+ − A−).

Restore the spatial factor. In W add the value at −x for elevation and
pressure and subtract it for discharge. Periodicity supplies the second
wall at 64 m. Split each mode using `(E ± q/c)/2` on these cell fields.
Uniform linear propagation and reflection preserve the launch band,
so summing its real components implements the full zero-mean split here.
At each probe, averaging the adjacent cells multiplies **every** field
by another `cos(θ)`. A left-going diagnostic can arise even in periodic
O through the initial projection and the use of c in the split.

The horizontal control uses `κ=k, h=1`. Both observation factors remain.
The exact-time control uses `ν=κu`. The pressure control replaces G by
`sech(k)` on the same computed E, retaining all propagation error.
The complementary control applies the original discrete gain at κ to
the analytical Airy elevation at every physical k and saved time. These
changes can interact, so differences in error norms need not add.
Uniform modes give no interface law, placement or runtime evidence.
This retrospective calculation cannot qualify a solver or reopen U5.

## Reconstruction of the failed return

The [diagnostic report](../../validation/reports/research/uniform-packet.json)
uses the two uniform orders from the [U4 record](../../validation/reports/research/patch-trial.json).
The [independent verifier](../../scripts/research/check_uniform_packet.py)
integrates the column by quadrature, checks a separate modal evolution
in cell variables and compares with the frozen reference. It rejects
a missing face factor and a pressure sample taken at midstep. All 56
invalid shear inputs were refused.

The recorded run checked 12 original file hashes. For each of the two
orders and each of the two probes it checked all 929 O saves and 1,793 W
saves. The largest absolute differences in elevation, cell discharge
and bed pressure were below `3.8e-16`, `2.8e-16` and `1.6e-16` in
protocol units. The relative L2 history errors of directional elevation
and pressure match the reported uniform passages to within `3.4e-13`.
No local transition appears in this reconstruction.

For uniform four, separate the 224 s phase deficit of each component
by subtracting consecutive frequencies in this order.

1. Replace `k` by `κ` in `sqrt(k tanh k)`.
2. Replace the exact vertical shape at κ by the discrete column.
3. Apply the midpoint frequency map.

At the carrier the contributions are 0.05965, 0.49526 and 0.02763 radians.
The vertical contribution is 66.6% to 89.9% of the deficit over the
29 modes. This fraction describes modal phase in that order of replacement.
It is not a percentage of the packet error.

### History errors on return

These are relative L2 errors at U during 155 to 224 s in W. Each row
holds the launch, saved times and probe filters fixed. Each control in
the first table changes only the named part of the four-interval replay.

| Calculation | Left-going elevation | Bed pressure |
|---|---:|---:|
| Original | 0.55653 | 0.49825 |
| Exact bed gain applied to the computed wave | 0.55653 | 0.50037 |
| Numerical bed gain applied to the exact wave | < 0.00001 | 0.00713 |
| Exact time evolution of the spatial discretisation | 0.53313 | 0.47636 |
| Continuous horizontal operator | 0.50567 | 0.45071 |
| Continuous horizontal operator and exact time | 0.48205 | 0.42867 |
| Exact vertical column at κ | 0.07975 | 0.07347 |

Changing the pressure gain alone does not repair the pressure history.
Conversely, the original four-interval gain on an exactly propagated
wave gives only 0.00713 relative pressure error in this window. The
verifier checks this control using independently integrated gains.
Even with continuous horizontal and time operators the vertical
approximation alone exceeds the 0.35 history limit. Restoring the exact
vertical column brings both errors below it with the original horizontal
and time operators. This identifies a sufficient source of failure on
the uniform grid. An additional transition error remains possible.

### Exploratory alternatives

The following uniform calculations use the original staggered grid and
midpoint step. They use the same known packet. The errors concern only
the two selected histories.

| Column | Left-going elevation | Bed pressure |
|---|---:|---:|
| Two linear intervals | 1.51697 | 1.39480 |
| Four linear intervals | 0.55653 | 0.49825 |
| Eight linear intervals | 0.20263 | 0.18249 |
| Linear polynomial | 1.27745 | 1.34541 |
| Odd cubic | 0.09462 | 0.08580 |
| Odd quintic | 0.07975 | 0.07347 |

The cubic and quintic are worth distinguishing from a simple increase in
interval count. Neither is reliable at arbitrary frequency. At `κ=6`,
outside the packet band, the cubic bed slope is −0.355 against +0.030.
The quintic pressure gain is −0.00838 against +0.00496. A small pressure
amplitude does not make the sign reliable. A future study must first
bound the usable band for each requested quantity and test refusal or
enrichment outside it. Use unseen spectra and propagation distances
before assessing a common pressure operator, bidirectional passage or
cost. These tables provide no evidence for nonlinear or dry conditions.

## Reproduction

From the repository root, with Python 3.11+ and NumPy, set `TRACES` to
the directory containing O and W from the [pinned U4 run](patch-trial.md).
The [driver](../../scripts/research/diagnose_packet.py) writes JSON to
standard output. It does not modify the original experiment.

```sh
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 \
  python3 -I -B scripts/research/diagnose_packet.py --traces "$TRACES"
```

Omitting `--traces` reproduces the mathematical checks and comparison
with the committed history errors only. The raw comparison is then
explicitly skipped. Confirm `raw_digests_checked` is 12 and
`verification.raw_traces.passed` is true for the full check.

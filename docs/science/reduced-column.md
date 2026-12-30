# A fixed two-coefficient wave column

The [Q12-R screen](../plans/adaptive-physics.md#reduced-vertical-space)
keeps one shape correction to the depth average. At a single design
wavenumber this gives the entire quintic profile. At long wavelengths
the restriction costs a term in the dispersion expansion. Both bed
transfers retain their signs through physical `kH = 2.7`.

This technical study assumes linear, inviscid gravity waves in a flat,
fully wet channel at rest, with **known zero background shear**.
Use depth H, gravity g and density as units, with time in units of
`sqrt(H/g)`. Write k for the magnitude of the physical wavenumber times H.
On the uniform staggered mesh let `h = 1/16`, `κ = 2 sin(kh/2)/h`,
`X = κ²` and `dt = 1/32`. The bed is y = 0 and the surface is y = 1.

## One restriction of the kinetic energy

Use the [junction basis and weak balances](wave-junction.md#one-state-and-its-work)
on every face. The cumulative discharge is Q f(y) with

    b₀ = y,   b₁ = (y³ − y)/2,   b₂ = (7y⁵ − 10y³ + 3y)/8
    v = b₁ + λ b₂,               λ = 1287/8870
    f = b₀ + a v,                f(0) = 0,   f(1) = 1.

Thus Q is the total face discharge. The reduction ties the last two
coefficients of the quintic together at every wavenumber. It preserves
the unit discharge constraint. Integration over [0,1] gives

    A = ∫ v′² = 1/5 + λ²/9
    B = ∫ v²  = 2/105 − 2λ/315 + 2λ²/693
    I = ∫ v   = −1/8 + λ/48,       T = v′(0) = −1/2 + 3λ/8
    ∫ y v = −1/15,                 ∫ v′ = 0.

Write D = A + BX. The kinetic form for unit discharge is

    ∫ (f′² + X f²) = 1 + X/3 − 2aX/15 + a² D.

Since D is positive for X ≥ 0, the unique minimiser has
`a = X/(15D)`. Its energy coefficient R and the two bed transfers
use the following unscaled polynomials with common constant A.

    F = (1 + X/3)D − X²/225
    P = F − XD/2 − I X²/15
    L = D + TX/15
    R = F/D,           G = P/F,           S = L/D.

## Dispersion and endpoint pressure

With cell elevation E, the [uniform balances](uniform-packet.md#column-and-pressure)
give `E_t = −iκ Q` and `R Q_t = −iκ E`. The positive frequency before
time discretisation is σ = κ/√R. Implicit midpoint gives the frequency
`ν = 2 atan(σ dt/2)/dt`. Both propagation directions have the same gain.

At a saved endpoint evaluate the acceleration from the balance at that
instant. Integrate the vertical pressure gradient `iκ Q_t f` from the
bed to the surface, where pressure equals E. This gives bed pressure
`G E` with `G = 1 − (X/R)(1/2 + aI)`. The horizontal bed velocity divided
by mean face velocity is `S = f′(0) = 1 + aT`. Recover these transfers
separately. The continuous identity S = R G need not hold here.

## Exact agreement at the anchor

For unrestricted `f = b₀ + a b₁ + b b₂` the two free rows are

    (1/5 + 2X/105) a − (X/315) b = X/15
    −(X/315) a + (1/9 + 2X/693) b = 0.

The design point is `X* = (2.1² + 2.7²)/2 = 117/20`. The original
[band cuts](wave-band.md) were physical k values. Their squared mean
defines X* by convention, without applying the grid sine to the cuts.
At this point the last row gives `b/a = (X*/315)/(1/9 + 2X*/693) = λ`.
The unique full minimiser therefore lies in the reduced space. Its
energy, frequency, pressure and slope agree exactly with the quintic.
The same λ remains fixed away from the anchor. The reduced space and
the cubic are distinct subspaces of the quintic, each with two coefficients.

## Long-wave penalty

Expanding the three rational functions at X = 0 gives

    R = 1 + X/3 − X²/(225A) + O(X³)
    G = 1 − X/2 + (1/6 − I/(15A)) X² + O(X³)
    S = 1 + T X/(15A) + O(X²).

For the cubic the corresponding coefficients of X², X² and X are
−1/45, 5/24 and −1/6. These three coefficients agree with the continuous
column at κ. The reduced space cannot represent the exact first shape
correction `X b₁/3` alone. Its leading extra inertia is `δ X²` with
`δ = 1/45 − 1/(225A) > 0`. Thus the reduced speed 1/√R falls below
the cubic speed by `δ X²/2 + O(X³)`. The additional frequency lag starts
at `δ κ⁵/2` even after the common midpoint map, whose derivative at zero
is one. The gain decreases at order X² and the slope increases at order X
relative to the cubic. These differences isolate the vertical choice at
fixed κ. They give no estimate of the accumulated error at a probe.

## Signs and replay

Since 0 ≤ κ ≤ k in the requested band, it suffices to check
`0 ≤ X ≤ 729/100`. The coefficients of D and F are strictly positive.
L is affine, so its minimum is at an endpoint. Check P at both endpoints
and at its vertex if convex with an interior vertex. The exact minima
are `745020661/6294152000` for L and `31207227091/251766080000` for P.
Hence both S and G are strictly positive throughout. The endpoint at
zero is a continuous extension. This proves transfer signs only.

At **κ = 6**, outside the screen, the reduced slope is negative, as is
the cubic slope. The quintic pressure gain is negative there. The exact
transfers `κ/sinh(κ)` and `sech(κ)` remain positive. The
[rational checks](../../scripts/research/reduced_column.py) retain all
three adverse results, verify the unrestricted rows and compare with
the [original closed forms](uniform-packet.md#column-and-pressure).
Run from the repository root with Python 3.11 or later.

```sh
python3 -I -B scripts/research/reduced_column.py
```

The report separates consistency from the in-band sign verdict. The
column routine accepts only explicit real zero shear. A positive slope
does not qualify a velocity prediction. Any velocity claim needs separate
shear checks. No support for unknown or nonzero shear, adaptive transitions,
nonlinear motion or computational savings follows from this calculation.

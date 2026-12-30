# A continuous band for progressive waves in still water

How short a wave can a uniform column carry for a prescribed time?
For the [two odd polynomial columns](uniform-packet.md#column-and-pressure),
a sufficient wavelength is about three depths with the cubic and 2.33
depths with the quintic. The exact cuts are `λ/H ≥ 2π/K` below. These are
conservative choices made after exploring the symbols. Shorter waves
may also work. The [technical study](../plans/adaptive-physics.md#uniform-wave-bounds)
covers the entire interval between zero and each cut in wavenumber.

Assume small, inviscid gravity waves in a flat, fully wet channel of
constant depth H with **known zero current and zero shear**. Use
`k = |k_physical| H` and `t = t_physical sqrt(g/H)`. The uniform staggered
grid has spacing `H/16` and the midpoint step is `sqrt(H/g)/32`.
Consider a progressive harmonic, either direction, at step endpoints
through `T = 224`. This is 224 seconds when H and g are both one in SI.
Time measures the propagation horizon. The corresponding Airy crest
travels `T sqrt(tanh(k)/k)` depths. A packet has a distinct group velocity.

The [exact calculation](../../validation/reports/research/wave-band.json)
gives the following upper bounds, rounded upward. Phase includes all
completed cycles. The pressure gain error is absolute in units of
`ρg` times the elevation amplitude. Each history error concerns a complex
harmonic normalised by its own exact amplitude.

| Column | Band | Phase (rad) | Pressure gain | Elevation or discharge history | Pressure history |
|---|---|---:|---:|---:|---:|
| Cubic | 0 < k ≤ 2.1 | 0.31542 | 0.020 | 0.31838 | 0.33844 |
| Quintic | 0 < k ≤ 2.7 | 0.31474 | 0.005 | 0.31895 | 0.32397 |

Both columns preserve the signs of the pressure and horizontal velocity
transfers at the bed. We use the [phase and gain requests](vertical-protocol.md#sampling-and-tolerances)
of one eighth cycle and 0.05 at this longer horizon. The separate
0.35 bound on complex harmonic errors is a research diagnostic.
A relative error in a time window at one probe requires its own test.

## Signs and the short-wave limit

Set `θ = k/32`, `a = sin(θ)/θ`, `h = cos(θ)`, `κ = ka` and `X = κ²`.
Take D, F, L and P from the [column derivation](uniform-packet.md#column-and-pressure).
The native pressure transfer at a saved instant is `G = P/F`.
The horizontal velocity at the bed divided by the depth-mean face
velocity is `S = L/D`. The two exact transfers are `sech(k)` and
`k/sinh(k)`. A positive sign here refers to a transfer, without any
claim that the two propagated signals always cross zero simultaneously.

D and F have positive coefficients. For the cubic, P is a positive
quadratic and L vanishes at X = 14. For the quintic, L is a positive
quadratic and P decreases through its only zero at
`29.21693066 < X < 29.21693067`. Indeed `33264 P = 33264 − 1512X + 42X² − X³`.
Its derivative and both positive quadratics have negative discriminants.
The signs follow from their leading terms.

Below Nyquist, `0 < k < 16π`, X increases strictly. At a first zero
`X₀` the limiting wavelength is

    λ₀/H = 2π / (32 asin(sqrt(X₀)/32)).

The cubic loses the velocity sign at a wavelength between 1.6754105
and 1.6754106 depths. The quintic loses the pressure sign between
1.1568455 and 1.1568456 depths. Strict positivity requires a longer
wavelength. These necessary limits alone give no phase or amplitude
guarantee. The program brackets each zero in k by evaluating X with
two consecutive alternating sums for sinc. It bounds π using
`16 atan(1/5) − 4 atan(1/239)` and adjacent alternating sums.

## Propagation through the horizon

Use `C = cosh(k)`, `J = sinh(k)/k`, Airy frequency `ω = sqrt(k tanh k)`,
Airy speed `c = ω/k` and column speed `u = sqrt(D/F)`. We will prove

    1 − e ≤ m = κu/ω = a sqrt(DC/(FJ)) ≤ 1
    |GC − 1| ≤ r                     ω ≤ sqrt(K) ≤ s.

| Degree | K | e | r | s |
|---|---:|---:|---:|---:|
| 3 | 2.1 | 0.00080 | 0.020 | 1.45 |
| 5 | 2.7 | 0.00063 | 0.005 | 1.65 |

Restricting the column energy minimum to a polynomial space gives
`F/D ≥ κ coth(κ)`. Hence `κu ≤ sqrt(κ tanh κ) ≤ ω`, proving the upper
bound on m. Also `|G − 1/C| ≤ r/C ≤ r`.

The [midpoint frequency](uniform-packet.md#propagation-and-observations)
is `ν = 64 atan(κu/64)`. For nonnegative x, integration of
`1 − x² ≤ 1/(1+x²) ≤ 1` bounds the arctangent. Thus at every step
through T the phase deficit satisfies

    0 ≤ t(ω − ν) ≤ δ = T (s e + s³/12288).

For a right-going launch, remove the common spatial phase, launch
amplitude and cell averaging factor a. Initial cell values are
`(E,q) = (1,c)`. The face discharge must start at `c/h`. Both propagation
branches contribute, giving

    z = c/(hu) = a/(hm)
    E   = cos(νt) − i z sin(νt)
    q/c = cos(νt) − i sin(νt)/z.

Here `z ≥ 1` because `tan θ ≥ θ`. Since `a ≤ 1` and `h ≥ 1 − K²/2048`,

    0 ≤ 1 − 1/z ≤ z − 1 ≤ b = 1/((1 − K²/2048)(1 − e)) − 1.

The distance between the unit phasors is bounded by the phase deficit.
With `A = exp(−iωt)` the triangle inequality gives

    max(|E − A|, |q/c − A|) ≤ δ + b
    |GC E − A| ≤ |E − A| + |GC − 1| |E| ≤ δ + b + r(1 + b).

The second line compares native pressure GE to the exact A/C, relative
to 1/C. Reflection of coordinates yields the same estimates for a
left-going launch with reversed discharge. The program requires
`δ ≤ π/4` and `δ + b + r(1 + b) ≤ 0.35`. Both bounds increase with T.

## Rational proof between wavenumbers

The [certificate](../../scripts/research/wave_band.py) uses fractions
throughout. Set `y = k²` on `[0,Y]`, `Y = K²`. Values at zero only
extend the continuous formulas. The alternating series for sinc yields

    a₋ = 1 − y/6144 ≤ a ≤ a₊ = a₋ + y²/(120·32⁴)
    X₋ = y a₋² ≤ X ≤ X₊ = y a₊² ≤ y.

Indeed `0 < a₋ ≤ a₊ ≤ 1` on these intervals. For C and J take the
power series in y through degree eight as lower bounds. Add twice
the first omitted term for upper bounds. The ratio of consecutive
terms from that term onward is below one half. D and F increase on
these intervals. The program checks that both −P′ and −L′ are
positive on `[0,Y]` and that P and L are positive at Y.

Using those monotonicities and clearing positive denominators, it
suffices to prove positivity of three polynomials for each column.

    a₋² D(X₋) C₋ − (1 − e)² F(X₊) J₊
    P(X₊) C₋ − (1 − r) F(X₊)
    (1 + r) F(X₋) − P(X₋) C₊

For `p(y) = Σ pⱼ yʲ` the Bernstein coefficients at degree N = 32 are

    βᵢ = Σⱼ₌₀ⁱ pⱼ Yʲ binom(i,j) / binom(N,j).

Substitution of `y = Yv` and expansion of `(v + (1−v))^(N−j)` gives
`p(Yv) = Σ βᵢ binom(N,i) vⁱ (1−v)^(N−i)`. The weights are nonnegative
and sum to one on the entire unit interval. The report records each
degree, smallest coefficient and its index. All six minima are positive.

## Controls, replay and limits

The certificate runs adverse checks first. For each degree it halves e,
divides r by 100 and increases K by 0.1 in three separate trials.
Each must produce a negative Bernstein coefficient in the specified
test. This means the sufficient proof fails. A negative coefficient
can occur even for a positive polynomial, and the polynomial itself
uses conservative bounds. Neither observation establishes physical failure.

The [independent numerical check](../../scripts/research/check_wave_band.py)
tests individual modes by direct assembly. For the cubic at k = 2.5,
phase and gain meet their respective requests yet the complex elevation
error at T exceeds 0.60. At **κ** = 6 the cubic bed velocity and quintic
bed pressure transfers are negative. These adverse examples demonstrate
actual failures outside the claimed bands. Sampling cannot establish a
continuous interval.

For a periodic superposition travelling one way, Parseval transfers
the bounds to relative spatial L2 errors over the complete grid at
each step. Sum the squared inequalities over steps for a space-time L2
bound. This requires all excited modes in band and a nonzero reference.
Common spatial averaging factors multiply both sides mode by mode.
At one probe, distinct modes can cancel. Opposing waves can also
cancel within the same spatial harmonic. The proof gives no relative
bound for those cases, no peak or arrival-time guarantee and no
evidence for interfaces, variable depth, shear, nonlinear motion,
roundoff in a solver or computational savings.

Run from the repository root with Python 3.11 or later. The first
command uses only the standard library. The second runs the
[combined replay](../../scripts/research/measure_band.py).

```sh
python3 -I -B scripts/research/wave_band.py
python3 -I -B scripts/research/measure_band.py
```

The [combined report](../../validation/reports/research/wave-band.json)
keeps the exact proof and the numerical samples separate. Rational
quantities in the proof are strings to preserve their exact values.

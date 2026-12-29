# Analytical solution implementation notes

Claude Opus wrote these R-B2 notes on 29 December 2026 from the publications, independently of the engine and without accessing the SWASHES software. They record source readings, independent derivations and unresolved points. Independent residual programs must start from the published equations.

## Source

| Item | Details |
|---|---|
| Article | Delestre, Lucas, Ksinant, Darboux, Laguerre, Vo, James and Cordier, “SWASHES: a compilation of Shallow Water Analytic Solutions for Hydraulic and Environmental Studies”, key `delestre2013swashes` |
| Version | arXiv:1110.0288v7, posted 21 January 2016 ([record](https://arxiv.org/abs/1110.0288v7)); version history checked from v1 to v7 |
| PDF | [PDF](https://arxiv.org/pdf/1110.0288v7), 40 pages, SHA-256 `a8db1868177525ce469ac9e3a221f86c4a48ca515c8f9625d8f280a8747c24f4` |
| Reading method | Extracted text, then inspected the images of pages 8, 9, 11, 12, 13, 14, 23, 24 and 27 to resolve formulas whose fractions were garbled in extraction. |
| Thacker (1981), J. Fluid Mech. 107 | Paywalled. The two Thacker solutions were cross-checked symbolically. |

Common gravity is `g = 9.81 m/s²` (section 2.1, p. 3). The Manning law is `Sf = n² Q|Q| / h^(10/3)` (section 2.1, p. 4).

## Symbolic checks

A disposable SymPy script substituted both Thacker solutions into the frictionless 2D Saint-Venant equations and found identically zero mass and momentum residuals. It also checked that `q(t) = q0 / (1 + k q0 t)` solves `dq/dt = -g n² q² / h^(7/3)`. The independent checks are kept in [residuals](../residuals/CONSTATS.md).

## Cell-average method

Split each one-dimensional cell at the locations returned by `DISCONTINUITIES(t)`. Compare Gauss–Legendre quadrature at 10 and 20 points on each piece. Accept agreement within 1e-14 relative to the value or field scale. Otherwise subdivide the piece. The smooth integrands on each piece give accuracy well below 1e-12. Tests compare a cell average to the mean of its two halves to within 1e-12, and check second-order convergence of the difference from a point value in smooth regions. Stoker and Ritter are piecewise polynomial and the quadrature is exact.

For the 2D Thacker solutions, three-point Gauss quadrature in y exactly integrates the wet interval because the integrand is at most cubic in y. Integrate outward in angle using `x = xd + R cos(theta)`, which removes the square-root singularity at the edge of the disk. Split at angles where the shoreline crosses the horizontal cell edges. A test compares a shoreline cut cell against independent nested `scipy.integrate.quad` integration.

## Individual modules

### Stoker wet-bed dam break

- `stoker.py` uses section 4.1.1, pp. 22–23, including the unnumbered piecewise formulas for depth, velocity and the three wave locations, and the equation for intermediate celerity. Parameters are `hl = 0.005 m`, `hr = 0.001 m`, `x0 = 5 m`, `L = 10 m`, `T = 6 s`.
- Bracket the physical root between `sqrt(g hr)` and `sqrt(g hl)`. One root exists in this interval for the parameters above, with `cm = 0.15783248670694990` and `hm = 0.0025393571722833 m`. Return the right state at `xC`.
- Tests check mass and momentum Rankine–Hugoniot relations at the shock to 1e-12, continuity at xA and xB, and mass conservation.

### Ritter dry-bed dam break

- `ritter.py` uses the unnumbered formulas in section 4.1.2, pp. 23–24. Parameters are `hl = 0.005 m`, `x0 = 5 m`, `L = 10 m`, `T = 6 s`.
- Set `u = 0` where `h = 0`. The expression at xB gives `u = 2 sqrt(g hl)` at zero depth, which also gives zero discharge.

### Steady flow over a bump

- `bump.py` uses section 3.1, pp. 6–10, including the bed (p. 8), Bernoulli equation (8), cubics in sections 3.1.3 and 3.1.4, system (10) in section 3.1.5, and critical depth (6). The cases are subcritical (`q0 = 4.42`, `hL = 2`), transcritical (`q0 = 1.53`), and with a jump (`q0 = 0.18`, `hL = 0.33`).
- With `E(h) = q0²/(2gh²) + h`, the identity `E(h) - E(hc) = (h - hc)² (2h + hc) / (2h²)` gives a well-conditioned equation on each branch, including at the critical point x = 10. Tests check the published cubic to within 1e-13.
- The computed jump position is `x_s = 11.665618384315364 m`, with `h1 = 0.0759703 m` and `h2 = 0.2593218 m`. The publication gives no numerical location.
- Section 3.1.4 applies the outlet depth 0.66 m while the outlet is subcritical. The exact final flow is supercritical there, with `h(25) = 0.40578 m`. Bed derivatives jump at x = 8 and x = 12, which are included in `DISCONTINUITIES`.

### MacDonald channel with Manning friction

- `macdonald.py` uses section 3.2 equation (11), section 3.2.1 equations (12) and (13), and the unnumbered cases in 3.2.2. It implements `subcritical_1000` (n = 0.033), `supercritical_1000` (q = 2.5, n = 0.04), `jump_100` (n = 0.0328, jump at 200/3), `supercritical_100` (n = 0.03), and `transcritical_100` (n = 0.0328). The module uses Manning friction.
- On a smooth segment, derive `z(x) = z(b) + E(b) - E(x) + integral from x to b of n² q² / h^(10/3) ds`. Only the friction integral requires quadrature, checked against `scipy.integrate.quad`.
- Set the unspecified elevation constant by `z(L) = 0`. Copy the published `jump_100` polynomial with a1 multiplying both X⁴ and X³ (p. 13). The printed `a4 = 1.4305` yields a relative momentum residual of -4.8e-7 across the jump. Rankine–Hugoniot gives `a4 = 1.4305008740430605`. The module retains the printed value as the option `params("jump_100", use_published_a4=True)`. The unchanged a1, a2 and a3 face no exact jump constraint because the bed is derived from depth.
- The 1000 m supercritical case retains the published factor `(4/g)^(1/3)` at q = 2.5. The module omits the 1000 m subcritical-to-supercritical tanh profile, 1000 m supercritical-to-subcritical profile and 5000 m periodic case.
- CSV files contain `x_center,h,q`. The point bed elevation comes from `bed(x, case)`. Each case specifies whether it samples that function or averages it.

### Uniform flow

- `uniform_flow.py` derives `S = n² q² / h^(10/3)` from equation (11) at constant depth and discharge, giving `h = (n q / sqrt(S))^(3/5)`.
- The project chose `q = 1 m²/s`, `n = 0.03`, `S = 1e-3`, `L = 100 m` and `z = S (L - x)`. This gives normal depth 0.96889 m. A09 supplies the test setup.

### Frictional decay

- `friction_decay.py` derives the uniform flat-bed solution from system (2) and the Manning law. Depth is constant and `dq/dt = -k q|q|` with `k = g n² / h^(7/3)`, giving `q(t) = q0 / (1 + k |q0| t)`. An independent DOP853 integration agrees at 1e-9.
- The project chose `h = 0.05 m`, `q0 = 0.05 m²/s`, `n = 0.03`, `L = 10 m` and `T = 10 s`. Use a periodic domain or boundary traces consistent with uniform discharge. Impermeable end walls conflict with the nonzero uniform discharge. A10 uses free outflow, which copies the uniform state at both ends.

### Planar Thacker surface

- `thacker_planar.py) follows section 4.2.2, p. 27, and bed equation (17). Parameters are `a = 1 m`, `h0 = 0.1 m`, `eta = 0.5`, `L = 4 m`. The article uses three periods. The one-period reference is at `t = 2π/ω = 4.4857014654663736 s`.
- Truncate depth and both velocity components to zero outside the wet region. The equivalent depth expression is `h = (h0/a²)(a² - (X - eta cos(ωt))² - (Y - eta sin(ωt))²)`. The wet disk has radius a and volume `π h0 a² / 2`. The point solution uses the original formula and the cell average uses the expanded form. A test compares them.
- `DISCONTINUITIES(t)` represents the shoreline with `[("circle", xc, yc, R)]`.

### Radial Thacker solution

- `thacker_radial.py` follows section 4.2.2, p. 27, and figure 4. Parameters are `a = 1 m`, `r0 = 0.8 m`, `h0 = 0.1 m`, `L = 4 m`. Three periods are the default reference time.
- Derive `h = h0 (alpha - beta r²/a²)`, a wet radius `R = a sqrt(alpha/beta)`, and a constant volume.
- The text describes r0 as the initial shoreline distance from the center. With the published `A = (a² - r0²)/(a² + r0²)`, the initial wet radius equals `sqrt(a r0) = 0.894 m`. The module follows the printed formula and a test fixes this convention.

### Smooth simple wave

- `simple_wave.py` uses the eigenvalues `u ∓ sqrt(gh)` (section 2.2) and the Riemann invariants. It fixes `u - 2c = -2c0` everywhere, giving straight characteristics `x = x0 + (3c(x0) - 2c0)t` and breaking time `t_b = -1/min λ'(x0)`.
- The parameters are `h0 = 1 m`, `a = 0.2`, `xc = 7 m`, `w = 1 m` and `L = 20 m`, chosen to leave the boundaries at rest to machine precision. The breaking time is `1.3128564681901336 s` and the reference time is half that value.
- Tests check the constant invariant, characteristic paths, mass conservation, and rejection of `t >= t_b`.

## Data regeneration

Run modules from `validation/references/`. Run `sha256sum -c SHA256SUMS` from `analytic/data/`. Each brace list below denotes separate invocations with the corresponding case name in the output path.

```text
python -m analytic.stoker --cells 400 --time 6 --out analytic/data/stoker.csv
python -m analytic.ritter --cells 400 --time 6 --out analytic/data/ritter.csv
python -m analytic.bump --case {subcritical,transcritical,shock} --cells 400 --out analytic/data/bump_<case>.csv
python -m analytic.macdonald --case {subcritical_1000,supercritical_1000,jump_100,supercritical_100,transcritical_100} --cells 400 --out analytic/data/macdonald_<case>.csv
python -m analytic.uniform_flow --cells 400 --out analytic/data/uniform_flow.csv
python -m analytic.friction_decay --cells 400 --time 10 --out analytic/data/friction_decay.csv
python -m analytic.simple_wave --cells 400 --out analytic/data/simple_wave.csv          # half the breaking time
python -m analytic.thacker_planar --cells 100 --out analytic/data/thacker_planar.csv    # one period
python -m analytic.thacker_radial --cells 100 --out analytic/data/thacker_radial.csv    # three periods
```

Two successive generations with NumPy 2.6.0 and SciPy 1.18.1 produced identical hashes. Other dependency versions can change the last digits and the resulting hashes.

# Frozen test for vertical wave resolution

Can a column approximation predict both the travel of a crest and the pressure it exerts on the bed when wavelength and signed shear vary independently? This protocol freezes a U3 verification experiment before prototyping. The [machine inputs](../../validation/references/vertical-modes.toml) identify the repository baseline, orders and cutoffs. The study covers infinitesimal two-dimensional gravity waves over a flat impermeable bed in inviscid, incompressible, constant-density water with atmospheric surface pressure and zero surface tension.

## Inputs and reference observables

Scale length by depth `H`, time by `sqrt(H/g)` and velocity by `sqrt(gH)`. Below, `g=H=1`, `k` denotes dimensional wavenumber times `H`, and `s` denotes dimensional velocity gradient times `sqrt(H/g)`. Keep the positive horizontal direction fixed. Use one periodic wavelength `2π/k` and the zero-discharge base profile `U(z)=s(z+1/2)` for `-1 ≤ z ≤ 0`.

Use the Fourier convention `exp(i(kx-ωt))`. The experiment follows the free-surface gravity branch that has positive intrinsic frequency `d=ω-ks/2` and continues from the positive still-water frequency. Identify the candidate branch by continuation from still water, before scoring. The free-surface condition gives `d²+s a d-k a=0`, with `a=tanh(k)`. The reference frequency in the bed frame is `ω=ks/2-sa/2+sqrt(ka+(sa/2)²)`. [Ellingsen and Brevik, equations 19 to 27](https://arxiv.org/pdf/1311.1073).

Score the complex bed-pressure transfer `B=p̂(-1)/(ρgη̂)` of that same mode. Here `p̂` is the perturbation about the base hydrostatic pressure and `η̂` is the surface-elevation coefficient. A common shift of the phase origin leaves the ratio invariant. Set `η̂=1` as a normalization in the linear equations. Bed impermeability, the free-surface kinematic condition and horizontal momentum at the bed yield `B=(ω+ks/2)d/[k sinh(k)]`. Still water gives `ω²=k tanh(k)` and `B=1/cosh(k)`. [Ellingsen and Brevik, equations 6 to 10 and 16](https://arxiv.org/pdf/1311.1073).

Check the reference independently by integrating vertical momentum from the mean surface, where `p̂/(ρgη̂)=1`. With elevation normalized to one, `ŵ=-i d sinh(k(z+1))/sinh(k)` and `∂z(p̂/ρ)=i(ω-kU)ŵ`. Use the given shear in this residual, including when testing a prediction made with the wrong sign. Compare both routes to bed pressure and check the dispersion residual. In these scaled equations use absolute residuals on the frozen finite domain, or divide by `max(1, sum of absolute terms)` when testing cancellation of a balance. State which scaling is used for each residual. The `1e-10` reference cutoff allows floating-point roundoff and sufficiently converged quadrature. Document a quadrature bound or use an analytic integral. The numerical cutoff applies to evaluations of identities, separately from the two output requests below.

## Reference replay

Run the [independent generator](../../scripts/research/vertical_reference.py)
from the root on Python 3.11 or later. Each altered control must exit 1
with `expected_failure_observed` true. The normal invocation must exit zero
with `accepted` true and include all controls and all 15 reference rows.

```sh
python3 -I -B scripts/research/vertical_reference.py --control erase-sign
python3 -I -B scripts/research/vertical_reference.py --control hydrostatic
python3 -I -B scripts/research/vertical_reference.py --control shared-bias
python3 -I -B scripts/research/vertical_reference.py
```

Compare the input and generator digests with the [frozen reference
record](../../validation/reports/research/vertical-reference.json).
The baseline identifies the starting tree before the new apparatus.
Verify the residuals and control verdicts even when floating-point
library differences prevent an exact replay of the last decimal.
U2 only evaluates reference solutions and deliberately corrupted values.
The first candidate run, including the missing-sign refusal, belongs to U3.

The closure document uses `B` for an upward bed reaction in inverse metres.
Here `B` denotes the **dimensionless pressure transfer** computed from that
reaction. Pass the transfer, never the reaction, to the scorer.

## Sampling and tolerances

| Set | `k` | `s` | Use |
|---|---|---|---|
| Development | 0.25, 1, 2 | -0.5, 0, 0.5 | Nine Cartesian pairs, from long to dispersive waves, including the U1 reversal |
| Reserved | 0.75, 1.5 | -0.25, 0, 0.25 | Six Cartesian pairs at intermediate wavelengths, including unseen shear magnitudes |

These are public reserved combinations. Freeze and identify the U3 candidate, coefficients, reconstruction, branch selector and run settings before its first replay on them. Archive all development and reserved rows, including failures. A subsequent change informed by a reserved result requires new independent cases for a new claim.

At `x=0`, impose common initial crest phase at `t=0`. For the indexed eigenmode accumulate phase analytically to `T=8π` with its own bed-frame frequency. Sample its pressure transfer at the bed. The independent targets per row are

| Output | Error | Inclusive limit and purpose |
|---|---|---|
| Travel phase | `abs(Re(ω_candidate)-ω_ref) T/(2π)` cycles | `1/8` cycle, the [U1 request](signed-shear.md), equivalent to one eighth of a wavelength at the specified time. Keep all completed cycles. |
| Bed pressure | `abs(B_candidate-B_ref)` | `0.05`, an absolute pressure-amplitude budget of `0.05 ρg abs(η̂)`. It resolves a five-percentage-point change on the surface-pressure scale even when bed pressure is small. This is a synthetic research request. |

Take the complex modulus **after** subtracting the transfers. Supply the candidate's pressure from its declared pressure variable or reconstruction. Inserting a candidate frequency into the exact transfer formula does not test its pressure closure. Use maxima over individual rows. A missing output, incorrect branch, nonfinite value or unexplained growing mode disqualifies that configuration. For the undamped modal trial, require `abs(Im ω) ≤ 1e-10 max(1,abs(Re ω))` for the selected mode and investigate any unstable root of the admissible spectrum. These tests use no measured data and give no accuracy guarantee outside the frozen inputs.

## Comparisons and decision

1. Run each available candidate uniformly at orders 1, 2, 4 and 8. Use continuous horizontal Fourier and temporal symbols first to isolate the vertical approximation. For a separate discrete sensitivity table use one periodic wavelength, 128 horizontal cells at each vertical order, then 32, 64 and 128 cells at fixed order 8. Declare the spatial operator before replay and use the exact-in-time semidiscrete frequency throughout this comparison. Report both tables against the same physical `k` and `T`. An identical Fourier symbol across grids gives zero horizontal sensitivity for that resolved mode. Distinguish such a result from evidence about a finite-volume update.
2. Compare the explicit D1 hydrostatic, depth-uniform reduction at zero discharge (`ω=k`, `B=1`) and the depth-averaged linear Serre-Green-Naghdi control (`ω=k/sqrt(1+k²/3)`). For its pressure use the linear vertical velocity `ŵ=-iω(z+1)` and integrate vertical momentum to give `B=1-ω²/2`. Both depth averages receive the same zero mean current for either sign. Label their signed-shear rows as missing-profile controls. For an explicit hydrostatic reduction of a candidate with depth-uniform velocity at rest, verify `ω=k` and `B=1` to the algebraic cutoff using continuous horizontal space. A non-hydrostatic order-one run is a separate comparison. [R0 dispersion experiment](precision-adaptable.md#3-wave-dispersion-experiment).
3. Run three adverse controls before accepting the independent references. (i) At `(1,-0.5)` predict both outputs using `abs(s)` and score against the true signed inputs. The phase request must fail. (ii) At `(1,0)` retain the exact frequency and force `B=1`. Phase must pass and pressure must fail. (iii) At `(1,0)` add `1/16` to both coarse and fine exact frequencies, leaving pressure exact. A grid-difference check sees zero cycles and accepts. Independent scoring must reject the `1/4`-cycle error. This last injection follows the [D1 shared-bias experiment](../../validation/reports/gates/d1/evidence/adaptive.md). Also run an unspecified-sign input at `k=1`, `abs(s)=0.5`. Require an explicit refusal of the point phase claim unless independent profile information resolves the sign. [U1 information bound](signed-shear.md#reproducible-counterexample).
4. Report, by case, the lowest measured order meeting both requests, including “none”. For each candidate record the lowest **fixed** order meeting both limits on every development and reserved row in both the continuous and 128-cell tables. The grid sweep reports sensitivity. Record time to produce both outputs, pressure iterations or direct solves, storage, transfers and estimation costs. On one CPU and thread, record machine, precision, solver tolerances, one warm-up, batch size and the median of five equal batches with setup included per solve. Count absent operations as zero with the reason. Compare cost only for configurations meeting the same requests. Include the uniform order-eight result even if it fails.
5. Advance at most one candidate with a qualifying fixed order, a verified hydrostatic reduction, an explicit missing-information response, accounted-for stable modes, and passing reference and adverse checks. If several qualify, take the least median batch time for their qualifying fixed orders on the full 128-cell suite. Use lower memory on a time tie. If no candidate qualifies, or verification or cost evidence is missing at the cap, retain D1 and archive the failed or inconclusive result. U4 tests propagation across a shared interface separately. [Trial sequence](../plans/adaptive-physics.md#u3-test-vertical-resolution-before-specialising-the-gpu).

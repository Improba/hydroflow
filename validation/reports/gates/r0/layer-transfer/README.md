# When does a vertical transfer lose momentum flux?

**R0 research, Q12.** Retain every jump in horizontal velocity if the transfer must
preserve the full hydrostatic momentum flux exactly. Adjacent layers with identical
velocities can be merged. Even adding layers can lose information if an old jump
falls inside a new layer. A second check below allows a specified absolute flux
error and detects a failure from repeated changes in an evolving flow.

This extends the [single column identity](../column-limit/README.md) to changes of
partition at a given instant. The [research question](../../../../../docs/science/precision-adaptable.md)
remains open for general evolution. This is a calculation with synthetic inputs,
outside solver acceptance and independent of any proposed default for users.

## Transfer and rejection rule

Assume one contiguous column, constant density, a fixed bed and surface during
transfer, and piecewise constant horizontal velocity vectors. Use quantities per
unit density. For source layer i and destination layer j let wᵢⱼ be their vertical
overlap in metres. Reject negative thicknesses and unequal total depths. Integrate
overlaps from the bed upwards.

    d'ⱼ = Σᵢ wᵢⱼ
    d'ⱼ U'ⱼ = Σᵢ wᵢⱼ Uᵢ
    D = Σᵢⱼ wᵢⱼ (Uᵢ − U'ⱼ) ⊗ (Uᵢ − U'ⱼ)

An empty layer contributes nothing. Give it zero output velocity without division.
Summing the first two equations preserves depth H and both discharges. Within
each wet destination the weighted deviations sum to zero. Expanding D therefore
gives the old advective tensor minus the new one. Hydrostatic pressure contributes
the same gH²/2 to both diagonals before and after transfer. D is positive
semidefinite, and half its trace is the loss of resolved horizontal kinetic
energy per unit horizontal area and density. This numerical loss has no physical
dissipation model here. It vanishes exactly when all velocities contributing
positive thickness to each destination agree. Removing empty layers and merging
equal neighbours thus constructs the coarsest lossless partition of this profile.

For unit face normal n the lost momentum flux vector is Dn. Its largest Euclidean
norm over all n is the largest eigenvalue of D. For an absolute allowance B
in m³/s², reject the proposed transfer if any of these conditions fails.

    B ≥ Dxx               B ≥ Dyy
    (B − Dxx)(B − Dyy) ≥ Dxy²

These are the positive semidefinite conditions on BI − D. They are necessary and
sufficient under hydrostatic pressure. If a separate bound P on the absolute
change in integrated pressure per density is available, use B − P in place of
B. The triangle inequality makes this sufficient even with unknown sign. If the
pressure change is unknown, withhold certification. The test addresses an
instantaneous **physical flux of the represented profile**. An unresolved
profile, a numerical interface flux, vertical momentum, wave reflection and
errors in arrival time require separate evidence.

## Evolution with a moving dry front

Use the frictionless flat-bed hydrostatic equations in the
[2D model](../../../../../docs/science/models/shallow-water-2d.md) for longitudinal
motion. Allow passive transverse velocity in the hydrostatic limit of the
[layer equations](../../../../../docs/science/local-models.md). All fields are
independent of y. Set g = 10 m/s² and initial upstream depth 5/2 m, hence wave
speed 5 m/s. In SI units the Ritter expansion into dry ground is

    ξ = x/t,     c = (10 − ξ)/3,     H = c²/g,     u = 2(5 + ξ)/3
    −5 < ξ < 10,     t > 0.

The upstream state has zero longitudinal velocity. At ξ ≥ 10 the depth is zero.
In the fan u − ξ = c and ∂ₓu = 2/(3t). Along dx/dt = u this gives
dc/dt = −c/(3t), dH/dt = −H ∂ₓu and du/dt = 2c/(3t) = −g ∂ₓH.
Incompressibility gives vertical velocity −z ∂ₓu at height z above the bed,
so z/H is material. Each fixed fraction of depth satisfies continuity.
The transverse equation reduces to dv/dt = 0 in each layer. With no y gradients,
a defect solely in the yy tensor entry cannot change this fan's depth or speed.
That special property isolates the transfer error.

Start with v = +1 m/s in the bottom half and −1 m/s in the top half. Sample
a material path with t = a³ and x = 10a³ − 6a² for a = 1 through 8.
Differentiation gives dx/dt = 10 − 4/a = u and substitution gives H = 2/(5a²).
At these times force the partition across the flow to alternate between cuts at
1/3 and 1/2 of H. Carry the resulting velocities to the next time. A pair
(+b, −b) becomes (+b, −b/2) at the first cut and (+b/2, −b/2) on return.
Each switch halves the remaining transverse variance.

Against the original unswitched fan the exact total yy flux defect divided by
the current H is 1 − 2⁻ʲ m²/s² after switch j. Equivalently, sum each step's
Dyy divided by its **own** H along this trajectory. This works because the
specific transverse variance stays constant between switches. Simply summing
dimensional flux losses would ignore the thinning column. General forcing,
mixing or interaction between columns would need another propagation argument.

## Reproduce the checks

From the repository root, using Python 3 and the standard library, compare the
complete output with the [recorded results](results.json). Rational strings are
exact. Tensor entries are ordered xx, xy, yy.

```sh
dir=validation/reports/gates/r0/layer-transfer
python3 -I -B "$dir/check.py" | cmp - "$dir/results.json"
```

- **Partitions.** Enumerate all 1,365 ordered pairs of partitions on one through
  six unit slots, with distinct source velocities. Compare each destination mean
  to an independent sum over slots. All 364 cases retaining every source cut
  have zero loss. Every other case loses energy. Direct integration checks the
  full tensor, conserved state, energy and idempotence. Separate cases exercise
  empty layers, equal neighbours, misaligned refinement and invalid geometry.
- **Moving front.** At x = 4 m test times before, at and after wetting at 2/5 s.
  Reverse time order and both velocity signs for the corresponding drying states.
  Dry placeholders have no effect. The wet switch gives Dyy = H/2 in SI units.
  The fan supplies each station snapshot. Transfer alone cannot fill a dry cell.
  No finite precision dry threshold or shoreline scheme is being validated.
- **False acceptance by component.** The two-layer shear example from the
  single column test preserves (H, qx, qy) = (2, 4, −2). Both diagonal losses
  fit an allowance of 8. The defect (2, 4, 8) has eigenvalue 10 along (1, 2),
  so the full test rejects at 8 and accepts at 10. The separate pressure
  example exercises a bound of 6 and refusal when no bound is supplied.
- **False acceptance by resetting the budget.** Use the first step's exact
  specific defect, 1/2 m²/s², as a synthetic total allowance. Checking only
  the latest switch accepts all eight. Comparing with the unswitched fan rejects
  the second at 3/4. The experiment forces the remaining switches to expose
  the failure. They leave just 1/256 of the original transverse shear energy
  per mass. These test inputs carry no engineering tolerance.

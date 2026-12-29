# Can one multilayer column recover the 2D horizontal flux?

**R0 result.** A single column with any vertical partition gives the Saint-Venant conserved state and horizontal momentum flux exactly if we impose hydrostatic pressure and assign all its wet layers the same horizontal velocity. This gives a concrete test for the coarse member of a proposed family. It addresses the shared-model question in [Choosing study accuracy, sections 1 and 2](../../../../../docs/science/precision-adaptable.md) using the assumptions of the [2D model sheet, sections 2 and 3](../../../../../docs/science/models/shallow-water-2d.md) and the [multilayer candidate, section 2.3](../../../../../docs/science/local-models.md).

## Column identity

Use one contiguous water interval, constant density, vertical layer thicknesses and zero gauge pressure at the free surface. Let layer k have thickness dₖ ≥ 0 and piecewise constant horizontal velocity uₖ. The depth H = Σ dₖ and discharge vector q = Σ dₖ uₖ give the conserved state (H, qₓ, qᵧ). Let s be depth below the surface and let π(s) be gauge pressure divided by density. The depth-integrated horizontal momentum flux per unit density is

    T = Σ dₖ uₖ ⊗ uₖ + I ∫₀ᴴ π(s) ds.

For H > 0 write U = q/H. Expanding uₖ = U + (uₖ − U) eliminates both cross terms because Σ dₖ (uₖ − U) = 0. Hydrostatic pressure π(s) = g s integrates to g H²/2. With I the 2D identity tensor, the residual from the shallow-water flux is therefore

    T − [q ⊗ q/H + (g H²/2) I]
      = Σ dₖ (uₖ − U) ⊗ (uₖ − U) + I ∫₀ᴴ [π(s) − g s] ds.

Uniform velocity and hydrostatic pressure annul both terms separately. Under hydrostatic pressure alone, the trace of the first term is Σ dₖ |uₖ − U|², so exact tensor agreement requires uniform velocity in every wet layer. A dry column has H = 0, q = 0 and T = 0 directly by integration.

## Reproduce the five checks

Run from the repository root with Python 3 and its standard library.

```sh
python3 validation/reports/gates/r0/column-limit/check.py
```

All five checks passed with rational arithmetic. The wet reference uses H = 2 m, U = (2, −1) m/s and synthetic g = 10 m/s². Tensor entries below are ordered (xx, xy, yy) in m³/s².

| Check | Exact observation |
|---|---|
| Vertical partition | One layer, two equal layers and three unequal layers yield (H, qₓ, qᵧ) = (2, 4, −2) and T = (28, −4, 22). |
| Independent oblique face | For unit normal (3/5, 4/5), discharge is 4/5. Advection carries momentum (4/5)U and pressure contributes 20 times the normal. Their sum (68/5, 76/5) matches the layer tensor projected on that face. |
| Dry state | Two zero-thickness layers with different velocity placeholders yield zero depth, discharge and flux. |
| Shear alone | Two 1 m layers with velocities (3, 1) and (1, −3) preserve (2, 4, −2) and add (2, 4, 8) to T. |
| Excess pressure alone | One uniform layer with π(s) = (g + 3 m/s²)s preserves (2, 4, −2) and adds (6, 0, 6) to T. The gauge pressure still vanishes at the surface. |

The last two columns of water refute the claim that matching depth and both discharges suffices for flux agreement. These instantaneous profiles test an algebraic identity. Evolution of vertical modes, bed sources, shoreline motion and accuracy when changing representation remain open. The [dispersion experiment](../dispersion.json) addresses a separate frequency and phase criterion.

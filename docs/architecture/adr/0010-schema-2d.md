# 0010. Numerical scheme for the 2D model

**Status** Accepted for D1 reference trials (O1).

## Proposed decision

The [2D model specification](../../science/models/shallow-water-2d.md) gives the equations. The [bibliography](../../science/bibliography.md) records the status of each source. Evidence paths below are relative to the [scheme directory](../../../validation/reports/gates/r0/schema-2d/LISEZMOI.md).

- Use first-order finite volumes on a uniform Cartesian grid, one cell per pixel, with cell-centered `h`, `qx` and `qy` in double precision on the CPU.
- Use HLLC flux with HLL as a control. Take the extreme values of `u ± c` over the two reconstructed states, including zero in the bounds. Use the surface reconstruction of Xia et al. (`xia2017srm`), expressed in elevation differences.
- Take a forward Euler step, then solve the implicit Manning friction update in closed form (`xia2018friction`). At or below the dry threshold, set discharge to zero and retain depth. The default of 1e-6 m is a convention to investigate in D1.
- Compute `dt = C / (ax/dx + ay/dy)` from the current state. Take `ax` and `ay` as the maxima of `abs(u) + c` and `abs(v) + c` over all cell centers and boundary traces. Require `0 < C < 1`, with 0.9 as the default. Check the outflow budget. Stop on any negative depth.
- Mirror the state at walls. At open boundaries, use the physical flux and slope correction in section 6 of the specification. Use an outgoing invariant only for prescribed subcritical stage or discharge when both active states are subcritical. Otherwise copy the interior state at a free outflow or specify the full trace at a declared supercritical inflow. Reject incompatible prescribed conditions before stepping.

## Rationale and tests

- On a plane with uniform depth above the dry threshold, both Audusse’s reconstruction and that of Chen and Noelle capture only `1 - r/2` of the slope force for `r <= 1`, where `r` is the absolute bed step divided by depth. Above that limit they capture `1/(2r)` and `1 - 1/(2r)` respectively (`chen2017reconstruction`, `essais-du-fil-science/uniforme_frottement.txt`). The chosen reconstruction preserves the full force. See the eight ratios and thin-layer convergence in `depart-reconstruction/DEPARTAGE.md`, T2 and T3, and `essais-du-fil-science/recoupement.txt`.
- At a dry front the real-arithmetic bound `C = 1` is sharp. The interior HLL argument in `relecture-equations/RELECTURE.md`, D1, was checked on 60,000 configurations per mode in `relecture-equations/resultats.txt`. The 400,000 cross-shaped stencils and separate optimization are in `relecture-fiches/resultats.txt`. Roundoff can produce negative depths at the limit, hence the margin (`relecture-fiches/resultats-2.txt`).
- Dry-bed wave speeds of `2c` invalidate this cell-centered time step (D1d). T10 compares depth errors for four dam breaks at 6 s with HLL. Improvement on those tests does not establish the accuracy of the future engine.
- An HLLC ghost state cannot guarantee the prescribed discharge. A physical boundary flux can drain the cell without an interior check and disrupt uniform equilibrium without a bed-slope source term. Section 5.6 proves the outflow bound only for the allowed branches. See the controls in `relecture-fiches/resultats-2.txt` and `bords-et-positivite/results.json`.
- Preprocessing reads up to four cell centers per face and extends the bed linearly at the ends. Each update uses the cell and its immediate neighbors. Solve the discharge equation at the boundary. GPU execution and single precision still require measurements on the engine (O9).

## Alternatives and limitations

Keep Audusse as a control. Set aside augmented Roe (additional proof required), local inertia (it fails to recover the jump conditions of the full system) and a globally implicit scheme. Defer second order to the D1 accuracy versus cost study (O8). Follow V14 for the mesh.
In D1, test boundary regimes, stability, positivity and symmetries. See the [limitations](../../science/limits.md), including discharge over under-resolved terrain (T6) and Thacker oscillations (T8, total variation and L1 depth error compared with Audusse using wave speeds (b) and the Lu threshold).

The independent reviewer withheld approval twice (Codex, GPT-6, 29 December 2026). Codex addressed the [latest objections](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt). No second provider was available for that revision (V4). The [independent review](../../../validation/reports/gates/r0/scheme-review/README.md) accepts the revised equations as a D1 starting point. Engine tests and physical applicability remain open.

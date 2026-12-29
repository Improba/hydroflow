# Saint-Venant 1D model and one-way nesting

| Item | Specification |
|---|---|
| Model | Hydrostatic free-surface flow along a single reach with arbitrary cross-sections |
| Product scope | F-1D-001 and F-1D-002 ([product reference](../../PRODUCT.md), section 4.3). F-1D-003 (networks with junctions) is unscheduled. F-1D-004 and F-1D-005 are excluded. |
| Phase | D3, after the 2D and GPU work ([D3 plan](../../plans/d3.md)) |
| Numerical scheme | Section 5 sets the direction. D3-1 selects the scheme at the start of D3. |
| Status | R0 specification, written before implementation. The properties below define what the engine must demonstrate. |
| Related documents | [2D model](shallow-water-2d.md), [limits](../limits.md), [validation matrix](../validation.md) and [protocol](../protocol.md) |

This specification defines the 1D model and the conditions under which one-way nesting between a 1D reach and a 2D domain gives the same result as reciprocal coupling. Section 9 records sources outside the [bibliography](../bibliography.md).

## 1. What the model computes

The unknowns determine the water-surface elevation, uniform across each cross-section, and the discharge through that section at every time. The model derives depth at the lowest point, wetted area, section-averaged velocity, Froude number, maxima and arrival times.

Cross-sectional velocity variation, transverse surface slope, floodplain inundation, channel networks, hydraulic structures and pressurized flow lie outside this model.

## 2. Equations

The conserved variables are wetted area `A` (m²) and discharge `Q` (m³/s). At station `x`, let `zb(x)` denote the lowest bed elevation. The section data give width `sigma(x, zeta)` at height `zeta` above `zb(x)`, and wetted perimeter `P`. Compute `P` from the full surveyed profile or use a separate table, since width alone does not give the bank lengths. At water depth `h`, the width at the free surface is `B = sigma(x, h)` and the water-surface elevation is `eta = zb + h`. The Cunge–Liggett conservative form is given by Hodges (2019), equations 4–7, and Morales-Hernández et al. (2016), equations 1–6.

```text
d(A)/dt + d(Q)/dx = 0
d(Q)/dt + d(Q²/A + g I1)/dx = g I2 + g A (S0 - Sf)

I1 = integral from 0 to h of (h - zeta) sigma(x, zeta) d(zeta)           (m³)
I2 = integral from 0 to h of (h - zeta) d(sigma)/dx (x, zeta) d(zeta)    (m², at fixed zeta)
S0 = - d(zb)/dx      Sf = n² Q |Q| / (A² R^(4/3))      R = A / P
```

`g I1` is the hydrostatic thrust divided by density (m⁴/s²). `g I2` accounts for the force from narrowing or widening banks, `g A S0` for the weight projected along the reach, and `g A Sf` for Manning friction. Here `n` has units s/m^(1/3) and `R` is hydraulic radius in meters. Every term in the momentum equation has units m³/s². The Boussinesq momentum correction factor `beta` multiplying `Q²/A` in Hodges is 1 (H3).

When the section width uses absolute elevation `z`, take the derivative in `I2` at fixed `z`. The geometric source becomes `g I2 - g sigma_b h d(zb)/dx`, where `sigma_b` is the width at the lowest point, and the friction source remains `-g A Sf`. Balbás and Hernández-Dueñas, equations 1 and 2, absorb `g` into their integrals. Differentiation under the integral establishes the equivalence of the elevation conventions, also checked independently by symbolic calculation. The separate closure `R = A / B` uses hydraulic depth. Morales-Hernández et al. (2016) use it to give Manning `n` the same meaning in 1D and 2D.

The free-surface form follows from `d(I1)/dx = A d(h)/dx + I2`, independently checked symbolically. It gives `d(Q)/dt + d(Q²/A)/dx = -g A d(eta)/dx - g A Sf` (Hodges, equation 3). For `Q = 0` and smooth geometry, the Cunge–Liggett rest condition `d(I1)/dx = I2 + A S0` is equivalent to constant `eta` wherever `A > 0` (Hodges, equations 12 and 13). Shorelines and discontinuous sections require their own numerical treatment. The free-surface pressure term vanishes directly at constant `eta`. The Cunge–Liggett form requires a discretization that preserves the rest-state identity at any elevation. The free-surface form places pressure in the nonconservative product `A d(eta)/dx`, which requires a jump-compatible discretization, and loses the rectangular flux form shared with 2D. Section 5 leaves the choice open.

Wave celerity is `c = sqrt(g A / B)` and the Froude number is `Fr = |Q| / (A c)`. Where `A > 0` and `B > 0`, the characteristic speeds are `u - c` and `u + c`, with `u = Q / A` (Balbás and Hernández-Dueñas, equations 3 and 4, and Morales-Hernández et al., equation 40). A section is critical at `Fr = 1`, or `Q² B = g A³`.

**Constant-width rectangular section.** For constant `sigma = b`, `A = b h`, `I1 = b h²/2` and `I2 = 0`. Use `R = h` through the bed-only wetted perimeter or hydraulic depth `A / B`. Dividing by `b` and setting `q = Q / b` gives

```text
d(h)/dt + d(q)/dx = 0
d(q)/dt + d(q²/h + g h²/2)/dx = - g h dz/dx - g n² q |q| / h^(7/3)
```

These are the continuous [2D equations](shallow-water-2d.md) for `qy = 0` and no variation in `y`. Including the sidewalls gives `P = b + 2h`. At `b = 2h`, this gives `R = h/2` and Manning friction scales by `2^(4/3)`, about 2.52 relative to 2D. The [D3 cross-check](../../plans/d3.md) requires the 1D rectangular channel to reproduce the 2D one-row strip with sidewalls to roundoff. Discrete equality also requires the same flux, reconstruction, dry-state treatment, compatible boundaries, time step and update order. The 2D rule `dt = C / (ax/dx + ay/dy)` accounts for wave speeds in both directions even with zero lateral mass flux. At rest with `h = 1 m` and `dx = dy = 1 m`, the 2D time step is half the 1D step. Use the 2D strip time step in both runs.

## 3. Assumptions

| ID | Assumption | Consequence |
|---|---|---|
| H1 | Incompressible water of constant density and hydrostatic pressure | See H1 and H2 in the 2D model. |
| H2 | Unidirectional flow along a moderately sloped axis | Excludes tight meanders, transverse currents and recirculation. |
| H3 | Uniform velocity across the section, with Boussinesq momentum coefficient 1 | Excludes compound channels with different velocities in the main channel and on the floodplain. |
| H4 | Horizontal free surface across each section | Excludes bend superelevation and one-sided overbank flow. |
| H5 | Width versus elevation and wetted perimeter come from a surveyed profile or separate tables and are interpolated between stations | The description between surveys depends on the interpolant. |
| H6 | One reach without junctions or bifurcations | Channel networks (F-1D-003) remain unscheduled. |
| H7 | No weirs, gates or bridges | Local head losses require a structure law. |
| H8 | Single active flow area, without compound sections or storage cells | Excludes exchange with floodplains and offline storage. |
| H9 | Free surface throughout | Excludes pressurized culverts, submerged bridges and tunnels. |
| H10 | Fixed impermeable bed, constant Manning coefficient, no lateral inputs | Excludes erosion, infiltration, rainfall and point tributaries. |

## 4. Applicability

| Situation | Applicability |
|---|---|
| Flood confined to one channel with closely surveyed sections, or a prismatic canal | Within scope. |
| Overbank flooding | Outside scope once overtopping starts (H3, H4, H8). Use 2D or a nested domain for the floodplain. |
| Tight bend or junction | Qualitative only or outside scope (H2, H4, H6). |
| Weir, bridge or gate | Outside scope at the structure (H1, H7). D3 has no structure law. |
| Hydraulic jump or dam-break wave away from abrupt geometry changes | Conjugate depths and wave speed follow from mass and momentum jumps. The internal structure is unresolved. |
| Hydraulic jump at an abrupt section change | Location depends on the source discretization. |
| Survey spacing exceeds the length scale of bed variation | Interpolation controls the available volume and `I2` (H5). |

## 5. Numerical scheme

D3-1 will choose an explicit finite-volume scheme from the family selected for 2D in [ADR 0010](../../architecture/adr/0010-schema-2d.md), using the same numerical flux between cross-sections. The rectangular cross-check in section 2 constrains that choice. D3 excludes implicit schemes.

Well-balancing in nonprismatic channels is an open choice (Hodges 2019, section 3.3).

| Option | Principle | Evidence |
|---|---|---|
| Express `I2 + A S0` as a difference of `I1` at horizontal stage | Requires consistent hydrostatic pressure in flux and source and consistent dry treatment (Schippa and Pavan, 2008) | Indirect via Hodges |
| Use free-surface elevation and total area with piecewise-linear geometry | Positive and well-balanced central scheme with wetting and drying (Balbás and Hernández-Dueñas, equation 12, section 2.2) | Source consulted |
| Use piezometric-pressure finite-volume formulations without `S0` | Hodges 2019, sections 4 and 5 | Source consulted |
| Use an upwind source treatment in irregular geometry | Vázquez-Cendón, 1999 | Indirect |
| Extend hydrostatic reconstruction to arbitrary sections | Generalization of `audusse2004hydrostatic` | Hypothesis. The sources consulted provide no proof for arbitrary sections. |

## 6. Boundary conditions

Along `dx/dt = u ± c`, the characteristic relation is `du ± (g/c) dh = [g (S0 - Sf) ∓ (u c / A) d(A)/dx] dt`, with the derivative at fixed `h`. Independent review checked the signs using left eigenvectors. Freeze the geometry over the last half cell and neglect the right-hand side. Then `u ± Phi(h)` with `Phi(h) = integral from 0 to h of sqrt(g B / A) d(zeta)` uses the same reference section for the cell and face depths. In variable geometry the total derivative adds `± (u ± c) d(Phi)/dx` at fixed `h` to the right-hand side. For a rectangular section `Phi(h) = 2 sqrt(g h)`.

Apply the physical flux of the face state directly at the boundary. The 2D counterexample used a ghost state prescribing 1 m²/s against a still 1 m-deep cell and obtained 1.065 m²/s with HLLC. Assign the prescribed signed discharge directly to the mass flux. The geometric boundary source still needs a discretization, which must recover the 2D slope correction in the rectangular test. Prescribed subcritical conditions based on an invariant require both the cell and face states to be active and subcritical.

| Boundary | Data | Face state | Regime |
|---|---|---|---|
| Upstream | `Q_b > 0` | Solve `Q_b / A(h_b) - Phi(h_b) = u_i - Phi(h_i)`, then set `u_b = Q_b / A(h_b)`. | Subcritical |
| Upstream | Discharge and stage | Both prescribed | Incoming supercritical |
| Downstream | `eta_b`, giving `h_b > 0` | `u_b = u_i + Phi(h_i) - Phi(h_b)` | Subcritical |
| Downstream | Rating curve `Q = T(eta)` | Solve `T(zb + h_b) / A(h_b) + Phi(h_b) = u_i + Phi(h_i)`. | Subcritical |
| Downstream | Free outflow | Copy the interior state | Outgoing supercritical, with both characteristic families leaving |

The inlet function has derivative `-Q_b B / A² - g / c < 0` and tends to positive infinity as `A` tends to zero. A root, if it exists, is unique and must lie in the tabulated subcritical branch with `A > 0` and `B > 0`. For a rating curve, the derivative of `T / A + Phi` is `T' / A + (B / A) (c - u)`. A continuous nondecreasing `T` gives at most one root per connected subcritical branch, including across continuous increasing joins.

The [review counterexample](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/resultats-2.txt) uses `g = 1`, a width jump from 1 to 100 at `h = 1`, and `T = 0.5`. The function is `0.5/h + 2 sqrt(h)` below the jump and `0.5/A + 1.8 + 0.2 sqrt(A)` above it, with `A = 1 + 100(h - 1)`. The invariant 2.45 gives two subcritical roots separated by a supercritical region. This geometry tests the argument independently of D3 assumptions H3 and H8. Partition the table at geometry breaks and critical points, check joins and bracket each admissible component. Reject an absent root and report multiple roots unless the case specifies a branch. A decreasing rating curve can give multiple roots even in a rectangular section. With `g = b = 1`, `T(1) = 0.4` and `T(1.21) = 0.242` give invariant 2.4 at Froude numbers 0.4 and 0.182. Verify the computed root's regime. Inlet backflow, critical transitions and dry boundary states remain explicit open branches for D3.

## 7. One-way nesting

The upstream model runs first. Its boundary history drives the downstream model. Either direction, 1D to 2D or 2D to 1D, is allowed under F-1D-002. In D3 the connection is frontal, between the end of a reach and a line of cells. Lateral overbank connections lie outside this specification.

At a subcritical interface the downstream model accepts one acoustic datum because `u + c` enters and `u - c` leaves. An arbitrary pair of stage and discharge overdetermines that boundary. If the downstream model receives only discharge, it computes a stage that may differ from the stage produced by the separately chosen upstream outlet condition. Downstream backwater therefore remains a source of model error. At an incoming supercritical interface both acoustic characteristics enter the downstream model. A 2D inlet also needs the tangential mode at the normal advection speed, bringing the incoming data count to two for subcritical flow and three for supercritical flow. D3 imposes normal flow at the interface.

Local characteristic directions describe smooth infinitesimal disturbances. A finite change can still propagate upstream. The reviewer used upstream `h = 1 m`, `u = 8 m/s` (`Fr` about 2.55), and downstream `h = 4 m`, `u = 0.572 m/s`. Rankine–Hugoniot gives a jump traveling upstream at 1.905 m/s.

One-way transfer is equivalent to reciprocal coupling only if all four conditions hold for the entire calculation.

1. Every wet face has `un - c > m c` in the transfer direction, with the margin `m >= 0` still open.
2. No hydraulic jump or backwater reaches the interface from downstream.
3. After projection both sides have compatible stage, wetted section, velocity distribution and integrated fluxes.
4. The closure for tangential flow is explicit. D3 uses normal flow.

A represented critical control `Q² B = g A³` can isolate the upstream model if it stays unsubmerged and the interface lies on the downstream supercritical branch. The critical section itself fails the strict characteristic condition. A gradual contraction may fit D3. A built weir or a drop with a detached nappe lies outside H1 and H7.

**(a) Time checks.** Split each downstream step at every upstream trace change and every downstream state change used by the scheme. Check each wet face on each nonempty common interval, including both limits at a change. One value per interval suffices for piecewise-constant traces. For interpolation, bound each interval or split it at criterion crossings. Missing traces, unreliable bounds or a dry state on one side leave compatibility unestablished. The checks cover the discrete history. They cannot rule out a wave between physical observations. Two equal-width faces at depth 1 m and speeds 1 and 7 m/s have Froude numbers 0.319 and 2.235. Their mean, 1.277, conceals the subcritical face.

| Diagnostic | Definition and decision |
|---|---|
| Face causality | Test `un - c > m c` at every wet 2D face and at the 1D section. |
| Flow direction | Flag any outward normal discharge against the transfer direction. |
| Upstream-traveling jump | Diagnose a regime change in the neighboring downstream cells. The detector remains open. |
| Control section | Confirm the section exists in the geometry, the upstream solution reaches critical flow there, and the downstream stage leaves it unsubmerged. The submergence criterion remains open. |
| Stage difference | Publish the series from the two sets of adjacent cells even if the face traces share a stage. |
| Violation duration | Publish cumulative duration, longest continuous interval and the fraction of total volume transferred during violations. The practical alert threshold remains open. |

**(b) Transfer balance and discrete equivalence.** Use the volume that the upstream numerical flux actually removes, weighted by the exact overlap of the two time grids. Integrate the flux over the common duration and face width before converting it to the downstream time step. A sampled instantaneous discharge or a ghost state cannot guarantee the balance. The interface-balance case compares upstream volume leaving the boundary with downstream volume entering the faces to roundoff, relative to the upstream volume, with an absolute check when it is zero.

The mathematical comparator uses the same 1D/2D pair with reciprocal exchange and the same initial states, grids, projection, substeps, flux law, source discretization and operation order. To prove equal updates by induction, check that the comparator's upstream flux is independent of the actual downstream state. Every update must also receive the same contributions to mass, pressure and momentum fluxes, interface sources and the tangential component. A Froude check alone is insufficient.

At `h = 1 m`, using `q = 4` and `8 m²/s` on successive half-intervals transports the same volume as constant `q = 6 m²/s`. The mean momentum flux `q²/h + g h²/2` exceeds its value at the mean discharge by `(8 - 4)²/(4 h)`. The [transfer test](../../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json) exercises this difference and a subcritical interval between supercritical states.

The [D3 full-2D comparator](../../plans/d3.md) measures the combined difference from model reduction and nesting. Publish that difference, momentum flux residuals and detected violations. Report loss of applicability without silently changing the model. Any violation invalidates a claim of equivalence, regardless of the practical alert threshold.

**(c) Section-to-face projection.** Use normalized weights that account for wet face widths to distribute 1D `Q` over the 2D faces. Open choices for unit-width discharge are uniform over wet width, proportional to `h` for uniform velocity, or proportional to `h^(5/3)` for normal Manning flow with common roughness, energy slope and `R = h`. The reviewer checked the last relationship. In reverse, sum width-integrated normal fluxes to get `Q`. Stage weighting, if needed, remains open. Matching stage-area curves improves volume and interface-state consistency. Different curves alone do not disturb still water if both domains share a stage and have zero flux. The interface rest case checks this.

Published 1D–2D couplings found in the project's review exchange information both ways. Morales-Hernández et al. (2016) select mass-only or mass-and-momentum exchange from a mean coupling-zone Froude number (equation 40). Their mass-only strategy imposes a common stage with stage–volume tables (equation 27) in frontal and lateral configurations. The mean gives no face-by-face regime guarantee. The review found no publication testing one-way nesting with a published validity check. One-way nesting loses feedback from downstream backwater but gives two independent runs, a direct volume balance and a reusable upstream result. F-1D-004 continues to exclude reciprocal coupling from the product.

## 8. Open decisions

| Topic | Decision point |
|---|---|
| Flux, reconstruction, equation form, dry treatment, banks and discontinuous sections | Start of D3, D3-1, in the ADR 0010 family |
| General friction closure `A / P` or `A / B`, wetted perimeter source and surveyed-section interpolation | Start of D3, D3-1 |
| Boundary backflow, critical transitions, dry states and rating-curve root existence | Start of D3, D3-1, with independent review |
| Margin `m`, upstream-traveling jump detector, practical violation duration and submergence criterion | D3-2 before coupling code |
| Subcritical transfer datum, with discharge preferred for exact volume balance | D3-2 |
| Distribution over wet faces, 2D-to-1D stage weighting and absolute balance tolerance | D3-2 |
| Lateral interface | When refining the D3 plan, section 11 |
| Thresholds for the ten cases and benefit criterion | D3-2 |

## 9. Sources outside the bibliography

| Reference | Status |
|---|---|
| Hodges B. R., “Conservative finite-volume forms of the Saint-Venant equations for hydrology and urban drainage”, Hydrol. Earth Syst. Sci. 23, 1281–1304, 2019 | Consulted, equations 2–8, 12 and 13, section 3.3 |
| Balbás J., Hernández-Dueñas G., “A positivity preserving central scheme for shallow water flows in channels with wet-dry states”, ESAIM: M2AN, DOI 10.1051/m2an/2013106 | Consulted the 4 June 2012 preprint (equations 1–4 and 12). The reviewer read the published version (section 2, equations 2.1–2.3). |
| Morales-Hernández M., Petaccia G., Brufau P., García-Navarro P., “Conservative 1D-2D coupled numerical strategies applied to river flooding: The Tiber (Rome)”, Appl. Math. Model., DOI 10.1016/j.apm.2015.08.016 | Consulted the accepted manuscript, equations 1–6, 26, 27 and 40, sections 3 and 4 |
| Morales-Hernández M. et al., “A conservative strategy to couple 1D and 2D models for shallow water flow simulation”, Computers & Fluids 81, 26–44, 2013 | Indirect |
| Schippa L. and Pavan S., 2008, and Vázquez-Cendón M. E., “Improved treatment of source terms in upwind schemes for the shallow water equations in channels with irregular geometry”, J. Comput. Phys., 1999 | Indirect, cited by Hodges 2019 |

Verification: Claude Opus drafted the specification. Codex (GPT-6) reviewed it twice on 29 December 2026. The [second review](../../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt) withheld approval. Codex revised the rating-curve and time-overlap checks and reran the witnesses. Second provider unavailable for that revision (V4). Independent acceptance is pending.

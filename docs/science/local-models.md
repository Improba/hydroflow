# Local models and the two-branch roadmap

| Item | Value |
|---|---|
| Work package | R0, R-A2, step 4 |
| Catalogue entries | F-LOC-001 to F-LOC-004 (`under consideration`). F-LOC-005, F-1D-004 and F-1D-005 (`excluded`). |
| Phases | D4a for branch A, a non-hydrostatic extension of 2D. D4b for branch B, a bounded 3D CFD research trial. |
| Status | Technical assessment. The entry trials for D4a and D4b will choose the model families, codes and cases. |

Scope follows `docs/PRODUCT.md`, sections 1.5, 4.4 and 5. Material claims point to the source table in section 7, which records their evidence status. The equations use text notation. `d/dt` and `d/dx` denote partial derivatives, `div` denotes divergence and `grad` denotes the gradient.

## 1. Scope and limits of the local models

The product's 2D model solves the Saint-Venant equations. It assumes that pressure increases with depth as it would in still water (hydrostatic pressure) and that velocity is uniform over the water column. Both assumptions are appropriate in shallow flows whose streamlines remain nearly parallel to the bed. They break down when the flow accelerates appreciably in the vertical direction.

Situations where the hydrostatic 2D model gives an incorrect result or cannot represent the flow include the following.

- **Spillways and weirs.** Streamlines curve over the crest. Bed pressure departs from its hydrostatic value and the stage-discharge relationship changes. The 2D model requires an empirical structure law to recover that relationship (F-2D-005).
- **Undular hydraulic jumps.** Near critical flow, a jump can take the form of a stationary wave train. The pressure under these waves is non-hydrostatic. Its gradient is steeper beneath troughs and shallower beneath crests [S3]. A hydrostatic 2D model either misses these waves or produces spurious numerical oscillations.
- **Strong streamline curvature.** Examples include flow over a prominent obstacle, an abrupt change in bed slope or the entrance to a structure.
- **Jets, detached nappes and under-gate flow.** The free surface can separate, overturn or become multivalued, with several vertical positions at a single point in plan. Models with a single free-surface elevation per horizontal point cannot represent those configurations. They fall within branch B [S1, S2].

**Two scale estimates help identify these situations.** Each is an indicator. The first comes from the vertical Euler momentum equation, d/dz(p - p_hydro) = -rho Dw/Dt, where Dw/Dt is the vertical acceleration of a fluid particle. Along a nearly horizontal trajectory in quasi-steady flow, when the normal acceleration has a substantial vertical component, Dw/Dt is of order U^2 / R. Here R is the trajectory's radius of curvature in the vertical plane, or that of the streamline in quasi-steady flow. Over a depth h, the departure from hydrostatic pressure relative to rho g h is then of order U^2 / (g R) = Fr^2 h / R, where Fr = U / sqrt(g h) [S26]. A ratio much smaller than 1 supports the hydrostatic assumption. A ratio of order 1, for example when curvature is on the depth scale and flow is near critical, invalidates the assumption. This estimate covers cases with substantial vertical curvature and omits the local acceleration in unsteady flows.

The second estimate concerns wave dispersion. Dispersion is negligible when k h = 2 pi h / lambda is much smaller than 1, where lambda is the wavelength. The exact linear-wave relation, omega^2 = g k tanh(k h), departs from the non-dispersive relation omega^2 = g h k^2 by a leading relative correction of order (k h)^2 / 3 [S26]. The reviewed sources give no numerical thresholds for these indicators. A trial would need to establish them.

For the undular jump, the source illustrates cases at Fr = 1.2 and 1.6 and terms flows with 0.3 < Fr < 3 near-critical [S3]. The onset and disappearance of undulations depend on geometry, including the width-to-critical-depth ratio, wall friction and upstream flow conditions. One study reports that undulations disappeared at Fr between 1.5 and 2.9 across its tests [S27, indirect evidence].

**Product scope.** The models serve local areas around structures or bed features. Set the extent from the structure's length of influence. The 2D model covers the valley. The product excludes automatic model selection (F-1D-005), two-way coupling (F-1D-004) and general-purpose 3D CFD (F-LOC-005). Branch B is a research trial on one structure case.

## 2. Branch A, a non-hydrostatic extension of 2D (D4a)

Three families are candidates. Each retains a single-valued free surface and the 2D horizontal mesh. They represent the vertical dimension in different ways.

### 2.1. Serre-Green-Naghdi (depth-averaged)

**Equations** (one horizontal dimension, flat bed, classical form, reproduced from [S5]):

    d/dt(h) + d/dx(h u) = 0
    d/dt(h u) + d/dx(h u^2 + g h^2 / 2 + p_nh) = 0
    p_nh = -(1/3) * ( h^3 * d/dx(u') - 2 h^3 * (d/dx u)^2 ),  with u' = d/dt(u) + u d/dx(u)

Here h is water depth, u is depth-averaged velocity, and p_nh is the depth-integrated non-hydrostatic pressure divided by rho. Its units are those of momentum flux per unit width. The independent reviewer recovered this expression, including the sign, by integrating -rho Dw/Dt with w = -z' d/dx(u), where z' is measured from the bed, and zero non-hydrostatic pressure at the free surface [S26]. Time stepping requires inversion of the elliptic operator T(v) = h v - (1/3) d/dx(h^3 d/dx(v)) [S5]. With boundary conditions that cancel the boundary term, such as periodicity, the associated quadratic form is the integral of h v^2 + h^3 (d/dx v)^2 / 3. A uniform lower bound h >= h_min > 0 gives the usual coercivity, so dry zones require further attention [S26]. Take the variable-bed and two-horizontal-dimension formulations from the papers and submit them for independent review.

**Property verified by symbolic calculation.** Linearizing about h = H, u = 0 gives d/dt(h') + H d/dx(u') = 0 and d/dt(u') + g d/dx(h') - (H^2/3) d/dt(d2/dx2(u')) = 0, hence the dispersion relation omega^2 = g H k^2 / (1 + (k H)^2 / 3). The control without non-hydrostatic pressure recovers omega^2 = g H k^2 [S26]. Its expansion agrees with the exact relation omega^2 = g k tanh(k H) through the first-order term in (k H)^2.

**Relaxed form.** The hyperbolic relaxation replaces the elliptic inversion with two evolution equations for h w and h eta, where w and eta are auxiliary variables, with relaxation source terms controlled by lambda. The momentum flux includes (lambda / 3) eta (1 - eta / h). The system recovers the classical form as lambda tends to infinity [S5]. It permits fully explicit time stepping. Wave speed increases with lambda, however, since c^2 = g h + lambda eta^2 / h^2, which reduces the time step [S5].

**Assumptions.** Shallow, weakly dispersive and strongly nonlinear flow, horizontal velocity uniform with depth, and a quadratic non-hydrostatic pressure profile (a family assumption to check against [S4]). **Scope.** Dispersive waves, undular jumps and moderate curvature. Its limits include vertical velocity profiles, breaking without an external criterion and multivalued surfaces. The VAM authors report difficulties with wave breaking in dam-break flows at low downstream depths [S7]. **Cost relative to 2D.** The sources give no figures. The elliptic form can be substantially more expensive than Saint-Venant [S6, indirect evidence].

### 2.2. Vertically averaged and moment models (VAM)

**Equations** (vertical plane, flat bed, from [S7]). With chi = (z - z_b) / h, the assumed profiles are:

    u = u0 + u1 * (2 chi - 1)                               linear horizontal velocity
    w = w_b (1 - chi) + w2 * 4 chi (1 - chi) + w_s * chi    parabolic vertical velocity
    p = (rho g h + p1 + 4 chi p2) * (1 - chi)

w_b and w_s are the vertical velocities at the bed and free surface. p1 is the excess bed pressure relative to the hydrostatic value, and p2 is the mid-depth departure from a linear pressure profile [S7]. The resulting mean vertical velocity, w_b / 2 + 2 w2 / 3 + w_s / 2, matches the expression after equation (6) in the paper. The mean pressure includes p1 / 2 + 2 p2 / 3 [S7, S26]. The independent reviewer noticed that an earlier version of this note wrote w = w_b + ... + w_s chi, which incorrectly gives w(1) = w_b + w_s [S26]. The system includes mass conservation d/dt(h) + d/dx(q) = 0, horizontal momentum (with terms u1^2 h / 3, h p1 / (2 rho) and 2 h p2 / (3 rho)), vertically averaged vertical momentum, and three moment equations for continuity, horizontal momentum and vertical momentum. These are six equations for six unknowns (h, u0, u1, w2, p1, p2) [S7]. The moment of u^2 adds u1^2 / 3 to u0^2 [S26]. Use equations (4) through (9) of the paper for the exact form of each term.

**Assumptions.** Prescribed polynomial profiles in the vertical, negligible normal stresses and shear stress linear through the water column in [S7]. **Scope.** Non-hydrostatic flows, and broken waves in dam-break flows with acceptable agreement with experiments as assessed by the authors [S7]. The vertical profile of horizontal velocity is linear. The family has a single-valued surface. Without u1 or w2, the model corresponds to Serre-Green-Naghdi (equation 21 of the paper) [S7, S26]. **Cost relative to 2D.** More expensive than Saint-Venant, with five hyperbolic equations instead of two and a global implicit system of six algebraic equations per cell. The paper gives no ratio [S7]. **Cost relative to Serre-Green-Naghdi.** The abstract of a 2024 study reports similar computational effort and physical accuracy comparable to a two-layer model in its comparisons. The abstract reports no timings at comparable resolution and error targets [S8]. VAMONOS is a project and a spillway dataset (section 2.6).

### 2.3. Non-hydrostatic multilayer models (SWASH, Basilisk, NHWAVE)

**Equations** (from the Basilisk non-hydrostatic module [S9], for each layer k of thickness h_k):

    d/dt(h_k) + div(h u)_k = 0
    d/dt(h u)_k + div(h u u)_k = -g h_k grad(eta) - grad(h phi)_k + [phi grad(z)]_k
    d/dt(h w)_k + div(h w u)_k = -[phi]_k
    div(h u)_k + [w - u . grad(z)]_k = 0

eta is the free-surface elevation, w the vertical velocity, and phi the non-hydrostatic pressure per unit mass (phi = p_nh / rho if p_nh is in pascals). (h phi)_k is h_k times the layer mean of phi. For any quantity f, [f]_k = f(k+1/2) - f(k-1/2) is its value at the upper interface minus its value at the lower interface of layer k. Integrating grad(phi) between moving interfaces gives -grad(h phi)_k + [phi grad(z)]_k [S10, S26]. **Hydrostatic limit.** Set phi to zero and remove the evolution equation for w [S9, S26]. Deleting w from the incompressibility constraint would impose an artificial condition on horizontal velocities. Use the constraint to diagnose w, or omit it from the horizontal system if w is no longer needed [S26]. **Vertical conditions.** A solver must specify an impermeable bed (zero normal velocity at the lower interface of the first layer over a fixed bed), zero non-hydrostatic pressure at the free surface, and the vertical projection used to compute phi. Use [S10] and [S24] for the exact formulation.

SWASH solves the nonlinear Saint-Venant equations with non-hydrostatic pressure on terrain-following layers. It splits pressure into hydrostatic and non-hydrostatic parts, uses projection time stepping and solves the pressure equation with BiCGSTAB. The manual suggests considering ILU preconditioning, particularly with more than 20 layers, high or very short waves, or steep beds [S11]. NHWAVE solves the incompressible Navier-Stokes equations in sigma coordinates. Ma et al. give the equations [S25, indirect evidence].

**Assumptions.** Single-valued free surface and a fixed layer count (SWASH) or vertically Lagrangian layers (Basilisk). SWASH provides a vertical k-epsilon turbulence closure [S11]. **Scope.** Vertical velocity profiles, dispersive waves, flows around small hydraulic structures and river flood waves [S11]. Table 5.1 of the SWASH manual gives a relative error in normalized phase speed of at most 1% for k d <= 7.7 with two equally spaced layers and k d <= 16.4 with three. With one layer, the error is at most 1% up to k d = 0.5 and 3% up to 2.9 [S11]. The single-valued free surface excludes jets, detached nappes and overturning. **Cost relative to 2D.** The reviewed sources give no figures. Cost rises with layer count and with the cost of the pressure solve [S12, hypothesis]. A preprint reports about 40% lower computational cost in tsunami-like scenarios when its non-hydrostatic correction runs only where it matters, relative to its own non-hydrostatic model run across the whole domain [S13]. This is one route to lower cost. The study does not report a ratio to the hydrostatic 2D model.

### 2.4. What the pressure solver changes

The product's 2D model is explicit on a uniform grid. Each cell update uses neighbouring cells, which lends itself to parallel and GPU execution. D5 still needs to measure the performance. The classical forms of all three families add a global elliptic linear system for pressure or velocity at each time step. This calls for a sparse linear algebra library, a stopping criterion and evidence that results are independent of thread count (D4a plan, risks). An iterative global solver is harder to port efficiently to a GPU than a local scheme [hypothesis]. The reviewed sources provide no measured overhead for these families. Two approaches may reduce the cost. The hyperbolic relaxation of Serre-Green-Naghdi removes the global solve [S5]. Basilisk's column-wise relaxations with multigrid acceleration solve the coupled problem [S10, indirect evidence]. The projection still couples columns, so the multilayer scheme remains nonlocal [S26]. A 2018 GPU implementation uses a projection-correction scheme for the depth-averaged non-hydrostatic model of Yamazaki et al. [S23]. Its scope excludes the VAM model in section 2.2. Relative cost still has to be measured at comparable accuracy.

### 2.5. Branch A summary

| Family | Vertical representation | Global system per step | Cost relative to 2D | Open reference code | Uniform-grid compatibility |
|---|---|---|---|---|---|
| Serre-Green-Naghdi | Uniform velocity | Classical form only. The hyperbolic relaxation is explicit. | Unquantified | None identified in this note | Yes [hypothesis] |
| VAM | Linear velocity, two pressure parameters | Yes (implicit step) | Unquantified relative to either 2D or Serre-Green-Naghdi | None identified in this note | Yes [hypothesis] |
| Multilayer | N layers | Yes (projection) | Unquantified, increases with N | SWASH (GNU GPL [S11]), Basilisk (GPL v3, licence file reviewed), NHWAVE (licence unverified) | Yes [hypothesis]. The survey did not record the grids used by each code. |

### 2.6. Published laboratory datasets

| Dataset | Contents | Licence and size | Status |
|---|---|---|---|
| Hydraulic jumps over an uneven bed, Zenodo 10581318 | 15 m by 0.405 m flume with a Gaussian obstacle, 8 steady tests and 8 transient tests. All tests measured the free surface and steady tests measured bed pressure with piezometers. The dataset has been used with a Boussinesq-type model and a variational VAM model [S14]. | CC BY 4.0, one 2.5 GB file [S14] | Source consulted |
| VAMONOS spillways, Zenodo 5062775 | 15 m flume, 0.5 m by 0.5 m cross-section, nine spillway geometries, each with two regimes (free and partially submerged flow according to the record), a discharge near 30 L/s and water levels at about 125 points. No velocities [S15]. | CC BY 4.0, 1.3 GB including 1.4 MB of processed data [S15] | Source consulted |
| Obstacle series, Zenodo 16210418 | Turbulent flows over series of obstacles (Gaussian, lognormal and dune forms) [S16] | CC BY 4.0, listed total of 2.5 GB [S16] | Indirect evidence |

Bed pressure measured over the Gaussian obstacle most directly tests the assumption that branch A relaxes. It distinguishes a hydrostatic model from a non-hydrostatic one in addition to the free-surface comparison.

## 3. Branch B, bounded free-surface 3D CFD research trial (D4b)

### 3.1. Eulerian volume of fluid with projection (VOF)

**Equations** (general incompressible water-air form, standard notation for review):

    div(u) = 0
    d/dt(rho u) + div(rho u u) = -grad(p) + div(mu_eff (grad u + grad u^T)) + rho g
    d/dt(alpha) + div(alpha u) = 0
    rho = alpha rho_water + (1 - alpha) rho_air,  likewise for mu

alpha is the water volume fraction in the cell. mu_eff includes turbulent viscosity from a Reynolds-averaged model (RANS). With div(u) = 0, advection of alpha conserves mixture mass, d/dt(rho) + div(rho u) = 0 [S26]. The D4b research specification still needs to define the mixture viscosity law (linearity in alpha is an assumption here) and the RANS closure, including model and wall laws. The equations omit surface tension at structure scale [hypothesis]. A projection method solves a pressure Poisson equation at each time step. In OpenFOAM, interFoam handles two immiscible incompressible phases with the PIMPLE algorithm and p_rgh, pressure with the hydrostatic component subtracted [S17]. The interface treatment using a MULES limiter and compression term comes from indirect evidence.

**Assumptions.** Incompressible fluid, averaged turbulence model and a 3D mesh that resolves the region of interest. **Scope.** Arbitrary geometry, jets, detached nappes, under-gate flows and multivalued free surfaces. Fine-scale air entrainment and cavitation would require additional models and fall outside product scope (`PRODUCT.md`, section 5.2). **Cost relative to 2D.** Unquantified. The range of 10^6 to 10^8 cells sometimes cited for a structure has no specified case, geometry or resolution criterion [S12, hypothesis]. Relate it to the pre-registered D4b case and a resolution criterion (D4b-1). Each time step requires a 3D Poisson solve and a turbulence model. **Compatibility.** The explicit 2D scheme and the VOF method could share the sparse linear algebra library chosen in D4a (D4b plan, D4b-2). **Reference code.** OpenFOAM interFoam [S17].

### 3.2. Smoothed particle hydrodynamics (SPH)

**Equations** (general weakly compressible form, to check against the selected code's documentation). For each particle, Dv/Dt = -grad(p)/rho + g + viscous terms and Drho/Dt = -rho div(v). An equation of state links p and rho, which removes the need for a Poisson solve. DualSPHysics is open-source under the LGPL. It runs on CPU and on one or more NVIDIA GPUs, and offers density-diffusion formulations, Verlet and symplectic integrators, and inlet and outlet boundary conditions [S18].

The continuum model is a sound starting point [S26]. Before comparing performance, specify the pressure convention in the equation of state, the numerical wave speed that limits the time step and controls acceptable compressibility, and the domain boundary conditions. **Scope.** Violent free-surface flows and impacts. **Known limitations.** Long steady runs, inlet and outlet conditions, and pressure noise [S12, hypothesis, and D4b plan]. **Cost relative to 2D.** Unquantified. **Compatibility.** Explicit stepping lends itself to GPU execution. The method shares no data structure with the uniform 2D grid.

### 3.3. Why the product limits this branch

General-purpose 3D CFD would be a project of much larger scope and is excluded (F-LOC-005). The product reserves one structure case (spillway or under-gate flow) for the most distant milestone, with quantitative objectives to follow proof of local refinement (`PRODUCT.md`, section 1.5). Branch B shares neither the 2D numerical scheme nor its tests. A useful case approaches the limits of the existing workstation (D4b plan, risks). Product invariant 3 requires output to identify its research status. D4b therefore specifies a single question, one published laboratory case, pre-registered criteria, a fixed time budget and a research label on every output.

## 4. One-way forcing from the 2D model

**Fields to reconstruct.** The 2D model provides water depth and depth-integrated discharge at the local domain inlet. These quantities leave the vertical velocity profile and pressure distribution undetermined. Any additional detail is an interface assumption [S26]. For each formulation, distinguish boundary data from variables the solver computes. Pressure variables computed by a projection or a closure (p_nh in Serre-Green-Naghdi, p1 and p2 in VAM, phi in multilayer models, p in VOF) may depend on the solution. The appropriate pressure or normal pressure-gradient boundary condition forms part of the formulation. Kinematic reconstruction depends on incoming modes and the closure. Candidates include u1 and w2 for VAM, a velocity per layer for multilayer models, and a velocity profile and any required turbulence quantities such as energy and dissipation for VOF. A mean admits multiple reconstructions, including uniform, logarithmic and power-law profiles calibrated to the 2D flow resistance. Measure how this choice affects the result [S19, hypothesis, and D4a plan, D4a-5].

**Interface validity.** In subcritical Saint-Venant flow, one characteristic travels upstream. Inlet level therefore depends on conditions downstream, including effects of the structure represented in the local model. Prescribing both water level and discharge from the 2D model then gives an ill-posed problem [S19]. The hydrostatic characteristic count (u_n plus or minus c) applies to Saint-Venant. A dispersive model or a VOF model with elliptic pressure propagates information differently [S26]. For Saint-Venant, section 7 of the [1D model sheet](models/saint-venant-1d.md) proposes a supercritical interface, possibly downstream of an unsubmerged control. It also calls for checks on upstream propagation of disturbances and flux compatibility. For local models, these are **candidate placements to test**. Determine the incoming modes of the selected system, close the pressure conditions and measure how reflected waves and reconstructed profiles affect the solution. An interface placed at a distance from the structure, even when the 2D model already accounts for it through a structure law, requires a sensitivity test. Move the interface or compare with a reference solution to quantify the error [S26].

**Findings from the literature.** The scope of the 29 December 2026 survey was general-purpose solvers, with no paid databases and several unavailable repositories [S2]. Each positive finding gives a lead to check for the chosen solver. The identified 2D to 3D couplings are two-way. FLOW-3D HYDRO defines adjacent or nested shallow-water and 3D blocks within a simulation. The 3D block sends information back to 2D [S20]. Mintgen and Manhart (2018) couple 2D Saint-Venant and 3D RANS in both directions and validate against standalone calculations [S21]. They combine Dirichlet and Neumann conditions according to the flow regime at the interface [S21, indirect evidence]. The shallowInterFoamOL model adds cell-by-cell overlap because the original coupling kept an upstream-moving hydraulic jump from crossing a supercritical interface [S22, indirect evidence]. The survey found no source for a multilayer non-hydrostatic model fed one way by a 2D flood simulation. In the 2023–2026 window covered, it also found no source for one-way 2D to VOF coupling on a spillway [S2, final list, items 3 and 4]. Both findings are limited to that search.

**Consequences of one-way coupling.** Backwater from the local structure cannot feed back to 2D. If the 2D model already omits the backwater effect, the solutions diverge at the interface. A wave reflected by the structure leaves the local domain without returning. Check the interface volume balance, flow regime, sensitivity to interface placement and the effects of reconstruction. Two-way coupling is excluded (F-1D-004) pending proof of one-way coupling.

## 5. How the families would be compared

Each measurable criterion belongs to a bounded trial. Set and freeze the thresholds before writing the first solver code (D4a-3 and D4b-1).

| No. | Criterion | Measure | Trial |
|---|---|---|---|
| K1 | Spillway free-surface error | Water-level error at measurement points under submerged and free-flow conditions [S15] | D4a-1 (prototype), then D4a-7 |
| K2 | Bed-pressure error over the Gaussian obstacle | Error at the piezometers in steady tests [S14] | D4a-1, then D4a-7 |
| K3 | Error in jump position and shape | Free surface in steady and transient tests [S14] | D4a-7 |
| K4 | Cost per cell per time step relative to 2D on the same grid | Time on the reference machine, including the share in the linear solver | D4a-1 and D4a-2 |
| K5 | Determinism | Identical results across thread counts at the fixed residual tolerance | D4a-2 |
| K6 | Wetting and drying robustness | Drying case without negative depth or divergence | D4a-1 |
| K7 | Interface sensitivity | Difference in K1 to K3 across two reconstructed profiles and two interface locations | D4a-5 |
| K8 | Executed reference available | An open third-party code from the same family reproduces one of its authors' cases | D4a-3 (branch A), D4b-3 (branch B) |
| K9 | GPU portability | Fraction of runtime in the global system, iterations at the fixed residual tolerance | Later trial, after D5 |
| K10 | Branch B case fits on the reference workstation | Cells or particles needed to resolve the pre-registered observables | D4b-1 and D4b-2 |

## 6. Open questions and when they will be decided

| No. | Question | When |
|---|---|---|
| L1 | Branch A family (Serre-Green-Naghdi, VAM or multilayer) and formulation (elliptic or relaxed) | D4a entry, trial D4a-1 and architecture decision |
| L2 | Pure Rust sparse linear algebra library for the pressure system | D4a entry, trial D4a-2 |
| L3 | Reference third-party code for the selected family. The survey identified no open Serre-Green-Naghdi or VAM reference code. | D4a entry, D4a-3 |
| L4 | Corpus and thresholds. Read the internal dataset documentation for the exact count of VAMONOS tests and the pressure files in dataset 10581318 (section 2.6). | D4a entry, D4a-3, before the first solver code |
| L5 | Reconstruction of vertical profiles and turbulence quantities at the interface | D4a entry, D4a-5 |
| L6 | Quantitative criterion for detecting non-hydrostatic regions (section 1), as guidance for the engineer without automatic switching | Unscheduled. Reopen if a trial justifies it. |
| L7 | Branch B family (VOF or SPH), turbulence model and configuration (jet, nappe or gate) | D4b entry, D4b-1 and D4b-2 |
| L8 | Published open-file laboratory case for D4b. The survey identified none. | D4b entry, D4b-1 |
| L9 | NHWAVE licence (Basilisk is GPL v3) and execution in a pinned image without reading the code | D4a entry, D4a-3 |

## 7. Sources

The [bibliography](bibliography.md) gives full references. **Source consulted** means a page opened for this note or during the literature survey of 29 December 2026. **Indirect evidence** means a search excerpt, catalogue entry or secondary source. **Hypothesis** means reasoning from this note or the design analysis that needs verification.

| Ref. | Claim | Source | Status |
|---|---|---|---|
| S1 | Jets and nappes outside the scope of a single-valued surface model | `docs/plans/d4a.md`, section 2 | Source consulted (repository) |
| S2 | Model families, codes and gaps in the evidence | [Coupling literature survey](couplages-etat-de-l-art.md), sections 2 and 5 and final list | Source consulted (repository). Retains the survey's evidence status. |
| S3 | Undular jump pressure gradients below troughs and crests, examples at Fr = 1.2 and 1.6, near-critical family for 0.3 < Fr < 3 | https://staff.civil.uq.edu.au/h.chanson/undular.html | Source consulted |
| S4 | Complete Serre-Green-Naghdi assumptions | Bonneton et al., J. Comput. Phys. 230, 2011, arXiv:1005.1586 | Indirect evidence |
| S5 | Classical equations and hyperbolic relaxation of Serre-Green-Naghdi | Ranocha and Ricchiuto, arXiv:2408.02665 | Source consulted (flat-bed form only) |
| S6 | Cost of the elliptic form relative to Saint-Venant | Macca, Boscheri, Ricchiuto, arXiv:2510.07539 | Indirect evidence |
| S7 | VAM profiles, equations and qualitative cost | Cantero-Chinchilla et al., Water 12(11):3232, 2020, https://www.mdpi.com/2073-4441/12/11/3232 | Source consulted |
| S8 | VAM physical accuracy comparable to a two-layer model, and computational effort reported similar to Serre-Green-Naghdi without figures in the abstract | Escalante et al., J. Comput. Phys. 504:112882, 2024, https://www.sciencedirect.com/science/article/pii/S0021999124001311 | Indirect evidence (abstract read by the independent reviewer and search excerpt) |
| S9 | Basilisk multilayer equations | https://basilisk.fr/src/layered/README | Source consulted |
| S10 | Approximate vertical projection and multigrid-accelerated column relaxations | Popinet, J. Comput. Phys. 418:109609, 2020 (abstract, hal-02365730) | Indirect evidence |
| S11 | SWASH equations, projection, BiCGSTAB, ILU beyond 20 layers (SOLVER command), dispersion table 5.1, applications, GNU GPL | https://swash.sourceforge.io/online_doc/swashuse/swashuse.html | Source consulted |
| S12 | Cost estimates, SPH limits and grid sizes of 10^6 to 10^8 cells | Project design analysis (outside the repository), unsourced | Hypothesis |
| S13 | Local non-hydrostatic correction about 40% less costly on tsunami-like scenarios than non-hydrostatic correction throughout the domain | Firdaus and Behrens, arXiv:2606.27562, https://arxiv.org/abs/2606.27562 | Source consulted (abstract) |
| S14 | Hydraulic jump dataset over a Gaussian obstacle | https://zenodo.org/records/10581318 and Scientific Data 11:313, 2024, DOI 10.1038/s41597-024-03135-0 | Source consulted (data repository). Indirect evidence for the article. |
| S15 | VAMONOS spillway dataset | https://zenodo.org/records/5062775 | Source consulted |
| S16 | Obstacle series dataset | Zenodo 16210418 (record consulted, no associated article identified) | Indirect evidence |
| S17 | interFoam two-phase flow, PIMPLE and p_rgh | https://doc.openfoam.com/2312/tools/processing/solvers/rtm/multiphase/interFoam/ | Source consulted |
| S18 | DualSPHysics LGPL, GPUs, inlets and outlets | https://dual.sphysics.org/ | Source consulted |
| S19 | Validity of a one-way interface and non-unique reconstruction | Characteristic reasoning in section 7 of the [1D model sheet](models/saint-venant-1d.md) | Hypothesis (project reasoning for independent review) |
| S20 | FLOW-3D HYDRO two-way 2D and 3D blocks | https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/ | Source consulted (during the survey) |
| S21 | Mintgen and Manhart 2018 two-way coupling, J. Hydraul. Res. 56(6) | http://www.iahr.org/library/infor?pid=4079 | Source consulted (abstract). Indirect evidence for the method. |
| S22 | shallowInterFoamOL overlap | TUM thesis, mediaTUM 1546649 | Indirect evidence |
| S23 | 2018 GPU implementation of Yamazaki et al.'s depth-averaged non-hydrostatic model using projection and correction | Escalante, Morales de Luna, Castro, arXiv:1706.04551, https://arxiv.org/abs/1706.04551, DOI 10.1016/j.amc.2018.06.035 | Source consulted (abstract) |
| S24 | Multilayer conditions and vertical integration | Hayward et al., NHESS 22, 617, 2022, https://nhess.copernicus.org/articles/22/617/2022/nhess-22-617-2022.html, equations 12–16 | Indirect evidence (cited by the independent reviewer without opening the source) |
| S25 | NHWAVE equations in sigma coordinates | Ma, Shi, Kirby, Ocean Modelling, 2012, https://www1.udel.edu/kirby/landslide/models/ma-etal-om12.pdf | Indirect evidence (cited by the independent reviewer without opening the source) |
| S26 | Independent review checks for curvature scale, (k h)^2 / 3 correction, sign of p_nh, coercivity and symbolic SGN dispersion relation, VAM profiles, jump terms and hydrostatic limit of multilayer equations, conservation of the VOF mixture, and interface conditions | Review of R-A1 and R-A2 (outside the repository, `conception/essais/science/relecture-fiches/RELECTURE-FICHES.md`, section 5) | Source consulted (review report). The independent reviewer repeated the calculations. |
| S27 | Undulations disappear between Fr = 1.5 and 2.9 across tests | Chanson and Montes, 1995 | Indirect evidence (search excerpt) |

Verification. Claude Opus wrote the initial draft. Codex (GPT-6) reviewed it twice on 29 December 2026 and revised the scope of the causality criterion after the [second review](../../validation/reports/gates/r0/schema-2d/relecture-fiches/RELECTURE-FICHES-2.txt). Second provider unavailable for that revision (V4). A further independent review is pending.

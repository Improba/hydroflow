# Literature survey of multiscale and multimodel coupling in free-surface hydraulics

| Item | Value |
|---|---|
| Survey date | 29 December 2026 |
| Method | An agent searched the web in English using a general-purpose search engine and reviewed results without access to subscription bibliographic databases. |
| Scope | Findings and their evidence status. The survey makes no novelty claim. |
| References | The bibliographic keys appear in `docs/science/bibliography.md`, section 1.7. |

The evidence covers openly accessible sources. Several repositories were blocked, so search gaps carry no conclusion about whether a method exists.

## Evidence status

- **Source consulted.** The survey opened and read the cited page, usually an abstract, product page or documentation. It reviewed the full text only where indicated.
- **Indirect evidence.** The finding comes from a search excerpt, bibliographic record or secondary source. The survey did not reach the primary source because of denied access, robot protection, a missing page or time constraints.
- **Unverified.** Prior knowledge that the survey could not confirm through an open source. This corresponds to **hypothesis** in `docs/science/bibliography.md`.

## Access limits

During the survey, the Technical University of Munich's mediaTUM repository, theses.hal.science, portal.fis.tum.de and PubMed Central returned robot protection pages. ascelibrary.com, esaim-m2an.org and core.ac.uk returned HTTP 403. sedhyd.org/2023Program/1/285.pdf returned HTTP 404. Findings that depend on these pages are graded no higher than indirect evidence.

## Components of the HydroFlow approach

The survey compares the literature against six components of the approach in `docs/PRODUCT.md`, sections 1.5, 4.2 to 4.4 and 5.

1. **Uniform 2D computation on a GPU.** Valley-scale 2D Saint-Venant equations on a uniform grid running on a GPU.
2. **Nested local refinement.** A 2D area with at least four times finer resolution, fed by the domain-wide simulation, with a quantified transfer balance.
3. **Nested 1D reach.** One-way coupling between a 1D reach and a 2D area, with an interface validity check.
4. **Local models forced by 2D.** One-way forcing of a local multilayer non-hydrostatic model, followed by a bounded 3D CFD trial.
5. **Product exclusions.** Two-way coupling and automatic model-level selection.
6. **Provenance and replay.** Provenance and evidence attached to each result, with replay through the interface, CLI, API or an AI agent.

---

## 1. Industrial products

### FLOW-3D HYDRO (Flow Science, commercial)

- **Coupling.** The same simulation uses 2D Saint-Venant and 3D RANS blocks, marked shallow water or 3D. The Saint-Venant block provides boundary conditions to the 3D block, and the 3D block sends updated information back to Saint-Venant, making the coupling **two-way**. The blocks can be adjacent, or the Saint-Venant block can encompass the entire 3D block. Source consulted: https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/
- **Vendor validation.** A coastal-shelf tsunami case reproduces a NOAA laboratory benchmark. The vendor reports close agreement in maximum run-up and arrival times. The cited page gives no numerical errors. Same source consulted.
- **History.** The hybrid model appears to have been introduced in version 10.1 (2012–2013). Its Saint-Venant blocks have two vertical cells. Indirect evidence from CFD Online, a Digital Engineering 24/7 release note and a Taylor & Francis chapter. https://www.cfd-online.com/Forums/flow-3d/107071-hybrid-shallow-water-3d-flow-model.html
- **Third-party comparison.** Jazayei, Pilechi and Mohammadian (2024), “Comparative analysis of fully 3D and hybrid 2D/3D simulations in Flow-3D: a case study of Springbank Off-Stream Reservoir, Canada,” Canadian Dam Safety Conference. The abstract compares hybrid and fully 3D simulations of laboratory-tested scenarios and gives no numerical errors or speedups. Source consulted: https://nrc-publications.canada.ca/eng/view/object/?id=bd4cbb29-268d-409c-bc36-3fdb9ac09341
- **Garrison Dam (SEDHYD 2023).** Brian Fox's Flow Science presentation “3D CFD modeling with FLOW-3D HYDRO” presents the Garrison spillway and lists combined 2D/3D domains as a capability. This comes from search excerpts. The PDF at sedhyd.org/2023Program/1/285.pdf and the page s285.html returned HTTP 404. The survey found no consulted source confirming hybrid simulation of Garrison itself. Colorado State University's Garrison project is described as a 3D CFD model compared with the US Army Corps of Engineers' 2D model. Indirect evidence from the site record. Its certificate was invalid, so the survey did not open it. https://hydraulicslab.engr.colostate.edu/numerical-model-for-garrison

### TELEMAC-MASCARET (openTELEMAC consortium, open source)

- **TELEMAC-2D and TELEMAC-3D** share an unstructured horizontal mesh. TELEMAC-3D solves the Navier-Stokes equations with a hydrostatic or non-hydrostatic option. Indirect evidence from Wikipedia and an EDF brochure.
- **2D–3D coupling.** A conference paper on the Scheldt estuary describes preliminary **two-way** multiplicative Schwarz coupling using the TELEMAC API. TELEMAC-2D advances one or more substeps before TELEMAC-3D. The scope was one 2D and one 3D model sharing a time step. Indirect evidence. The PDF at core.ac.uk/download/477676405.pdf returned HTTP 403.
- **MASCARET-TELEMAC (1D–2D).** Barthélémy et al. (2014) describe overlap in which 1D supplies boundary conditions to a restricted 2D area. During floods, a source term feeds lateral inflows from 2D back into 1D, activating two-way coupling. Indirect evidence. The TelApy Python API cites multidimensional coupling as one use. Indirect evidence: https://arxiv.org/abs/2012.09112
- **TELEMAC-3D and MASCARET** also couple through OpenPALM (3D–1D). Indirect evidence.
- **Validation.** The software ships a validation suite and the developers rerun the cases for each release. Indirect evidence from the TELEMAC-2D manual and Wikipedia. The survey found no consulted source for a user replay through one command.

### MIKE (DHI, commercial)

- **MIKE FLOOD** couples 1D (MIKE 11, MIKE+, MOUSE) and 2D (MIKE 21). A standard link joins a reach end to 2D cells. A lateral link joins a chain of cells along the reach and uses a structure law for discharge. An explicit side-structure link handles breaches and pumping. Indirect evidence from MIKE OPERATIONS 2026 documentation excerpts. Opening the page returned HTTP 404.
- The survey found no source for nested 2D–3D coupling between MIKE 21 and MIKE 3.

### Delft3D FM and D-HYDRO (Deltares, open-source engine)

- D-Flow FM combines curvilinear grids, unstructured cells and 1D networks in one mesh. Deltares says this facilitates coupling between 1D, 2D and 3D regions. Indirect evidence from Deltares presentations, the TU Delft repository and the HYDROLIB glossary.
- The survey could not confirm or rule out using 3D on only part of the domain.

### HEC-RAS (US Army Corps of Engineers, free of charge, proprietary)

- 1D and 2D couple through lateral structures, storage-area to 2D-area connections, and direct connections. Indirect evidence from the CivilGEO knowledge base.
- **GPU computing.** HEC-RAS 6.6 runs on the CPU. RAS 2025 introduces an explicit solver presented as easier to port to a GPU. An HEC Q&A says a recent NVIDIA card will be required once the GPU solver is implemented. Indirect evidence from a CWEMF 2024 presentation, a Substack post and a Q&A report. The survey found no consulted source confirming shipment of a GPU version.

### TUFLOW (BMT, commercial)

- **TUFLOW HPC** runs on CPU or GPU and dynamically couples 1D ESTRY to 2D. It supports sub-grid sampling and quadtrees. Indirect evidence from 2025–2026 manual excerpts.
- **2D domains with different cell sizes.** TUFLOW Classic can combine any number of 2D domains of different sizes and orientations through hidden 1D nodes. TUFLOW HPC uses a single 2D domain with quadtree sizing, which has superseded multiple domains as the recommended approach. The page reports reduced accuracy with multiple domains in complex flows. It gives no coupling direction or mass balance specific to the link. Source consulted: https://docs.tuflow.com/classic-hpc/manual/2026.0/TwoD2DLinking-2.html
- In the quadtree, cells share the same orientation and adjacent cells have a size ratio of 2. Indirect evidence.

### InfoWorks ICM (Autodesk, commercial)

- Parallel execution on NVIDIA accelerates the 2D engine, with some features unsupported on GPU. Autodesk reports speedups of 12 times or more on large models. Indirect evidence from Autodesk help (2024) and blog (2022).

### Iber and BASEMENT

- **Iber.** R-Iber is a CUDA Fortran GPU version of Iber's 2D Saint-Venant module, with stated speedups of one to two orders of magnitude. Indirect evidence. Echeverribar, Morales-Hernández, Brufau and García-Navarro (2020, J. Hydroinformatics) published hybrid CPU 1D and GPU 2D coupling. The survey found no established connection to Iber. Indirect evidence: https://zaguan.unizar.es/record/106750
- **BASEMENT** (ETH Zurich). The survey found no source for 1D–2D coupling or a GPU version.

### OpenFOAM coupling research

See section 2 for shallowInterFoam, shallowInterFoamOL and coupling through preCICE.

### ANSYS Fluent and STAR-CCM+

The survey found no source for native coupling with 2D Saint-Venant. The search was limited.

---

## 2. Research on 2D–3D coupling

### Mintgen and Manhart 2018, Technical University of Munich

- **Reference.** F. Mintgen and M. Manhart, “A bi-directional coupling of 2D shallow water and 3D Reynolds-averaged Navier–Stokes models,” J. Hydraul. Res. 56(6), 771–785, 2018, DOI 10.1080/00221686.2017.1419989. Source consulted (IAHR abstract): http://www.iahr.org/library/infor?pid=4079
- **Coupling.** Parallel **two-way** 2D Saint-Venant and 3D RANS with exchange of variables at the interfaces. Validation compared the coupled solution with standalone Saint-Venant and standalone RANS. Waves crossed the interface without appreciable distortion. An example models a flood wave striking an obstacle. Same abstract consulted.
- **Method.** Combined Dirichlet-Neumann conditions according to the interface flow regime (2014 conference version). The open-source OpenFOAM solver shallowInterFoam combines shallowFoam and interFoam. Indirect evidence.
- **Mintgen's thesis.** “Coupling of Shallow and Non-Shallow Flow Solvers – An Open Source Framework,” TUM 2018, mediaTUM 1369622. Indirect evidence.

### Two documents from the mediaTUM repository

- **mediaTUM 1546649.** TUM doctoral thesis accepted for defence on 4 November 2020, with M. Manhart as lead reviewer. The recorded title is “An Open Source 2D-3D Coupled Model for flood simulations.” Excerpts attribute it to Hao Zeng. The **shallowInterFoamOL** model combines shallowFoam and interFoam in OpenFOAM using a cell-by-cell **overlap** algorithm. Indirect evidence because of robot protection.
- **Why the overlap matters (IAHR 2019).** Under the original Dirichlet-Neumann coupling, an upstream-moving hydraulic jump in supercritical flow cannot cross the 2D–3D interface. Overlap allows a downstream Dirichlet condition even under supercritical flow. An upstream-moving jump served as the proof of concept. Indirect evidence.
- **mediaTUM 1577072.** F. J. Espinosa Pelaez's master's thesis, “A flexible approach to 2D-3D coupling of a Shallow-Water Equation solver to OpenFOAM.” It couples the SCCS C++ Saint-Venant solver to interFoam through preCICE in dam-break and channel cases. Errors depend on coupling direction and on subcritical or supercritical flow. Indirect evidence.

### Choudhary et al., J. Hydraul. Eng. (DOI 10.1061/JHEND8.HYENG-13631)

- **Monolithic (strong) coupling** at the interface between **2D and 3D Saint-Venant models** in AdH (Adaptive Hydraulics). The 3D component is hydrostatic shallow-water flow with transport. The method conserves mass and momentum at the interface and is described as conservative, stable, convergent and less costly than a fully 3D calculation. Comparisons used standalone 2D and 3D calculations. Indirect evidence from a search excerpt and an Oden Institute group presentation. ASCE returned HTTP 403. **The survey could not confirm volume 151(1) or the year 2025.** The scope is hydrostatic 3D, outside non-hydrostatic Navier-Stokes and free-surface CFD.

### Miglio, Perotto and Saleri 2005

- “Model coupling techniques for free-surface flow problems,” parts I and II, and “A multiphysics strategy for free surface flows” (Domain Decomposition Methods, 2005). Part I couples hydrostatic 1D and 2D models with regions assigned in advance. Part II couples a hierarchy of 2D Saint-Venant-type models with different physics. Indirect evidence from Politecnico di Milano and Springer records. The survey found no consulted source for coupling to 3D Navier-Stokes in these works.

### SPH and Saint-Venant coupling

- 1D–2D coupling of Saint-Venant SPH models through a buffer zone (Adv. Water Resour. 2018). The authors report finding no earlier study coupling SPH with Saint-Venant. Indirect evidence.
- Two-way hybrid SPH Navier-Stokes and Boussinesq model (J. Hydrol. 2024), with exchange through an open boundary. Indirect evidence.
- Coupling of finite-difference Saint-Venant with 2D SPH Navier-Stokes for waves (ISCS 2015). Indirect evidence.
- The survey found no source for one-way forcing of 3D SPH by a 2D flood simulation.

### Saint-Venant to VOF coupling for spillways

- Related examples include FLOW-3D HYDRO and the shallowInterFoam research on upstream-moving jumps. The survey found no 2023–2026 publication on one-way coupling of 2D Saint-Venant to 3D VOF for a spillway.
- Earlier studies include “Coupling of 2DH-3D hydrodynamic numerical models for simulating flow around river hydraulic structures” (2D Saint-Venant and 3D free-surface RANS around bridge piers and groynes) and the 2012 Cardiff thesis “Integrated 2D-3D free surface hydro-environmental modelling” (iterative exchange at each step). Indirect evidence.

### Studies found for 2023–2026

- Springbank (FLOW-3D, 2024), above. Source consulted.
- Choudhary et al. (J. Hydraul. Eng.), above. Indirect evidence.
- The search queries found no further publications from 2023–2026 on coupling 2D Saint-Venant and 3D Navier-Stokes for river hydraulics.

---

## 3. Research on 1D–2D coupling

| Work | Coupling | Direction | Method | Validation | Status |
|---|---|---|---|---|---|
| Fernández-Nieto, Marin, Monnier, Computers & Fluids 39(6), 2010 | **Overlapping** global 1D and local 2D | Two-way (source terms in 1D) | Independent finite-volume solvers (Roe, HLL, Rusanov), with a coupling term that makes the overall scheme well-balanced | Numerical cases | Indirect evidence (HAL hal-00908275) |
| Bladé, Gómez-Valentín, Dolz et al., Adv. Water Resour. 42, 17–29, 2012 | 1D main channel, 2D floodplain | Two-way | Fully conservative coupling by numerical fluxes, with momentum exchange | Not recorded | Indirect evidence |
| Morales-Hernández, García-Navarro, Burguete, Brufau, Computers & Fluids 81, 26–44, 2013 | 1D cross-sections, 2D triangles | Two-way | Conservative upwind finite volumes, coupling adapted to flow regime | Academic cases and later application to the Tiber (Appl. Math. Model. 40(3), 2016) | Indirect evidence |
| Nwaigwe, Dedner, arXiv:1701.02577, 2017, “Horizontal Coupling Method” | 1D channel, 2D floodplain | Two-way (inferred from the text) | Finite volumes, hydrostatic reconstruction, two lateral discharges per cross-section, well-balanced scheme without numerical flooding | Three numerical cases | Source consulted: https://arxiv.org/abs/1701.02577 |
| Echeverribar et al., J. Hydroinformatics 2020 | CPU 1D, GPU 2D | Two-way | Shared time step to monitor | Real flood cases | Indirect evidence |

- The search returned a companion paper, “A two-layer approach for coupling 1D/2D shallow water flow models” (arXiv:1701.04476), which the survey did not open.
- **One-way interface validity.** The survey found no study of one-way coupling from 1D to 2D with a published interface validity check. The works reviewed all used two-way coupling.

---

## 4. Multiresolution and 2D nesting

### GeoClaw (Clawpack, BSD open source, licence unverified in this survey)

- Block-structured adaptive mesh refinement (AMR) with automatic wetting and drying, for tsunamis and dam breaks. Indirect evidence (arXiv:1008.0455).
- GPU version (Qin, LeVeque, Motley 2019). One GPU was 3.6 to 6.4 times faster than 16 CPU cores. Validation used the 2011 tsunami and a hypothetical Seattle Fault earthquake. Indirect evidence: https://arxiv.org/abs/1901.06798
- The refinement is **two-way by construction**, with fine and coarse grids updated together. The survey did not verify this in a consulted source.

### Basilisk and Gerris (S. Popinet, GPL open source, licence unverified in this survey)

- “Quadtree-adaptive tsunami modelling” (Ocean Dynamics 2011) extends Audusse's well-balanced, positivity-preserving scheme to adaptive quadtrees in Gerris. Validation used an analytical parabolic basin, the Monai case and the 2004 Indian Ocean tsunami. Indirect evidence. The 2011 Tohoku application used adaptive resolution from 250 m to 250 km (NHESS 2012). Indirect evidence.
- Its successor Basilisk also solves adaptive Saint-Venant and Green-Naghdi models. Indirect evidence.

### LISFLOOD-FP (Universities of Sheffield and Bristol, GPL v3 open source)

- Version 8.0 (Shaw et al., GMD 14, 3577–3602, 2021). DG2 and FV1 solvers on multicore CPUs and NVIDIA GPUs. Indirect evidence.
- Version 8.1. **Static** (multi)wavelet adaptivity. Indirect evidence.
- Version 8.2 (Chowdhury and Kesserwani, GMD 18, 9827–9854, 2025). **Dynamic** MWDG2 adaptivity on a GPU. Dyadic refinement starts from one cell, uses a single error threshold ε and adapts at every global time step. The largest initial uniform grid was 4096 × 4096 cells (about 16.8 million) on an 80 GB A100. L ≥ 13 was infeasible. Speedups ranged from 1.2 to 4.5. Validation used four measured tsunami cases (Monai, Seaside, Oregon, Tauranga and Hilo). The article describes a single adaptive grid and gives GPL v3 as the licence. Source consulted: https://gmd.copernicus.org/articles/18/9827/2025/

### Nested-grid tsunami models

- **COMCOT.** Hierarchy of nested grids, up to 12 subgrids per level and uniform spacing within each region. Indirect evidence from a Scribd copy of the v1.7 manual. **PCOMCOT**, a parallel version that includes a depth-averaged non-hydrostatic model, advertises one-way and two-way nesting. Indirect evidence (JpGU 2023 abstract).
- **FUNWAVE-TVD** (Choi, Shi, Malej, Smith, Kirby, Grilli, GMD 15, 5441–5459, 2022). **Two-way** block nesting. The authors report that earlier one-way workflows required substantial post-processing and could cause inconsistencies through boundary reflection. They argue for conservation by construction through conservative forms, linear interpolation and linear averaging for restriction. The article gives no numerical mass or volume error at transfer. It reports coarse-grid damping and spurious diffraction near nesting boundaries. Validation included a rectangular bump (internal consistency), Berkhoff's shoal (laboratory, at 46.5% of the cost of a single fine grid), run-up around an island (laboratory) and Crescent City 2011 (tide gauge observations). Source consulted: https://gmd.copernicus.org/articles/15/5441/2022/
- **MOST** (NOAA) uses three nested grids. The survey did not verify this in a consulted source.

### Nesting for inundation

- **MSN_Flood** (Comer, Olbert, Nash, Hartnett, NHESS 17, 205–224, 2017). Four dynamically linked models at 90 m, 30 m, 6 m and 2 m in Cork. The nested boundary uses ghost cells and interpolation that adapts to drying. The abstract gives no transfer direction or numerical mass loss. Source consulted: https://nhess.copernicus.org/articles/17/205/2017/
- A full-text excerpt attributes nesting boundary errors principally to losses of mass and momentum in non-conservative boundary schemes and to poor boundary placement. Ghost cells substantially reduce these errors. Indirect evidence.
- **TUFLOW Classic multiple domains.** See section 1 for the hidden 1D-node link that the quadtree superseded. Source consulted.
- “New nested grids technique for 2D shallow water equations,” University of Côte d'Azur doctoral thesis, 2018, tel-02271260. Indirect evidence. Robot protection prevented review of the contents.
- Shamkhalchian and de Almeida (J. Hydraul. Res. 2019 and follow-up) upscale Saint-Venant over two nested meshes. Indirect evidence.

### HiPIMS, SERGHEI and TRITON (uniform grids, multiple GPUs)

- See section 8. The survey found no source for one-way nesting with a transfer balance in any of these codes.

### Published one-way nesting with a transfer balance

The survey found no publication of one-way nesting for a 2D inundation model supported by a **quantified transfer balance**, such as inlet volume compared with outflow from the domain-wide simulation or a measured interface mass error. The reviewed material on FUNWAVE-TVD, MSN_Flood and TUFLOW either uses two-way nesting or gives no quantitative transfer balance in the part reviewed. This finding applies to the sources consulted.

---

## 5. From hydrostatic to non-hydrostatic flow in one framework

- **SWASH** (Zijlema, Stelling, Smit, Coastal Engineering 2011, TU Delft). Nonlinear Saint-Venant equations extended to non-hydrostatic pressure through multiple layers, in one or two horizontal dimensions. Open source through SourceForge. Indirect evidence: https://swash.sourceforge.io/
- **NHWAVE** (Ma, Shi, Kirby, Ocean Modelling 2012). Incompressible Navier-Stokes in sigma coordinates with a Godunov scheme, for wave breaking and landslide-generated tsunamis. Licence unverified. Indirect evidence.
- **Basilisk multilayer** (Popinet, J. Comput. Phys. 418:109609, 2020). Modules build on each other from hydrostatic Saint-Venant to a non-hydrostatic extension with vertical momentum and non-hydrostatic pressure. Source code is provided to reproduce all results in the paper. The module page gives no mention of a quadtree or GPU support. Source consulted: https://basilisk.fr/src/layered/README
- **Vertically averaged and moment models (VAM).** Escalante-Sánchez, Morales-de-Luna, Cantero-Chinchilla and Castro-Orgaz (J. Comput. Phys. 504:112882, 2024) report cost comparable to Serre-Green-Naghdi. Cantero-Chinchilla, Bergillos, Gamero, Castro-Orgaz, Cea and Hager (Water 2020) apply VAM to dam breaks with what the authors consider acceptable experimental agreement. Indirect evidence. **This survey did not find the name VAMONOS.** The closest family found was VAM.
- **Coupling Serre-Green-Naghdi and Saint-Venant.** Asymptotic interface operators (linear, Galaz, Kazolea, Rousseau), a thick interface with a region indicator and mechanical-energy conservation (ESAIM: M2AN 2024), and a University of Mons 2024 thesis on coupling error. Indirect evidence.
- **Local switching.** Firdaus and Behrens, “Two-Dimensional Locally Adaptive Non-Hydrostatic Extension of Shallow Water Equations,” arXiv:2606.27562, June 2026. Two indicators control local application of the non-hydrostatic correction (ratio of total depth to surface elevation and magnitude of horizontal velocity). The authors report about 40% lower computational cost without loss of accuracy in tsunami-like cases. Validation covers waves over a semicircular shoal and tsunami propagation. The source gives no code link. Source consulted: https://arxiv.org/abs/2606.27562
- **PCOMCOT** combines Saint-Venant and a depth-averaged non-hydrostatic model in one code. Indirect evidence.
- The survey found no source for one-way forcing of a non-hydrostatic multilayer model by a 2D inundation simulation.

---

## 6. Model adaptivity

- **Perotto 2006.** “Adaptive modeling for free-surface flows,” ESAIM: M2AN 40(3), 469–499. The paper extends the goal-oriented (dual) a posteriori model-error estimator of Braack and Ern (2003) to unsteady problems. It **automatically** identifies regions where the coarse model meets the tolerance on a chosen functional and can replace the finer model. Source consulted: https://www.numdam.org/item/M2AN_2006__40_3_469_0. A search excerpt lists the hierarchy as Boussinesq, Serre and 2D Saint-Venant with their 1D counterparts. Indirect evidence.
- **Micheletti and Perotto** (MOX report 20/2008). Joint model and mesh adaptation for unsteady Saint-Venant. Indirect evidence.
- **Wallwork et al.** (SN Applied Sciences 2020). Goal-oriented error estimation for nonlinear Saint-Venant with metric-based mesh adaptation. The study adapts the mesh while retaining the same model. Indirect evidence.
- **Firdaus and Behrens 2026** (section 5). Local activation by physical indicators. The abstract gives no formal model-error estimator. Source consulted.
- **Region indicator for Green-Naghdi and Saint-Venant** (ESAIM: M2AN 2024). Indirect evidence.
- The sources found address mathematical methods with estimators and academic cases. The survey found no operational inundation code that selects a model level using model-error estimation.

---

## 7. Evidence, provenance and AI agents

### Two recent preprints

- **Inunda** (arXiv:2607.09614, Zhi Li, 10 July 2026). “A GPU-Native, Agent-enabled, Differentiable Solver for High-Resolution Flood Inundation Modeling.” The 2D Saint-Venant solver uses a conservative **local-inertia** scheme and differentiable PyTorch code with gradient calibration. The largest reported case used **1.2 million cells at 10 m** for six days of Hurricane Harvey in the Brays Bayou sub-basin. It ran in 254 s on an A100 and 82.5 s on a B200. Validation included Harvey 2017 (0.67 m mean absolute error against high-water marks), the July 2025 Central Texas flash flood and the Rio Ruidoso burn scar. Provenance includes public input data, HydroShare archives, identical integration on the tested GPUs, CF-compliant outputs and a declared software environment. The authors acknowledge incomplete control over the cross-model comparison. **The HTML text reviewed contains no passage on agents, language models or MCP.** It does not define the title's “agent-enabled.” The survey found no software licence. inunda.ai provided no readable content. Sources consulted: https://arxiv.org/abs/2607.09614 and https://arxiv.org/html/2607.09614
- Zhi Li also co-authored **AQUAH** (arXiv:2508.02936, August 2025, ICCV 2025 workshop). Its vision-language-model agent retrieves terrain, forcings and stations from a natural-language request, configures a **hydrological** model, runs the calculation and generates a standalone PDF report. The authors call for more calibration and validation before operational use. The survey found no evidence connecting AQUAH to the “agent-enabled” wording in Inunda. Source consulted: https://arxiv.org/abs/2508.02936
- **DiffSWE2d** (arXiv:2609.11426, Zhonghou Xu, 10 September 2026). Open-source differentiable Saint-Venant solver in PyTorch for inundation and tsunamis, validated against two benchmarks with a demonstration of tsunami shape inversion. The authors announce code on GitHub but give no licence. The abstract gives no hardware or cell count. Source consulted: https://arxiv.org/abs/2609.11426

### AI agent interfaces (MCP) for hydraulic codes

- **Agentic HEC-RAS** (Zhonghao Zhang, University of Victoria, MIT licence, 2026, experimental pre-release). MCP server and skills for Claude Code, Codex, Hermes and OpenClaw. Ten tools can edit hydrographs and plans on a copy, run HEC-RAS without its GUI, plot, compare, extract and write a **SHA-256 provenance manifest**. The manifest lists the project, plan, inputs, outputs and figures with their hashes, run quality checks, edits and tool calls. Verified end-to-end on the official Muncie 2D example with HEC-RAS 7.0.1. It operates on existing models and requires Windows and an installed HEC-RAS. Sources consulted: https://github.com/Zhonghao1995/Agentic-HEC-RAS and https://glama.ai/mcp/servers/be4q97n2d2
- **ras-commander-mcp** (CLB Engineering, MIT licence, versions 0.3.x in 2025, 0.4.0 in October 2026). **Read-only** MCP server for HEC-RAS project text files, without compute execution. Source consulted: https://pypi.org/project/ras-commander-mcp/
- **Hydrata MCP Server** (MIT licence). 80 tools for building, pricing, running and reviewing **ANUGA** models on the hosted Hydrata service. Cloud computation requires an account. Source consulted: https://glama.ai/mcp/servers/l18jgtu6fk
- **SWMM-MCP** and **Agentic SWMM** provide MCP servers for the SWMM drainage model. Indirect evidence.
- **pyHMT2D** (Penn State) states its aim of exposing SRH-2D and HEC-RAS over MCP. Indirect evidence.
- **Flood Modeller.** The MCP endpoint in its llms.txt file serves website content via Wix tools. Source consulted: https://www.floodmodeller.com/llms.txt
- **HydroAgent** (arXiv:2605.17792, May 2026). Reinforcement-learning agent for hydrological calibration (CREST). Indirect evidence.
- An LLM generates flood scenarios in a loop with SWMM and CA-ffé (NeurIPS 2026). Indirect evidence.
- The survey found no MCP server for TUFLOW, LISFLOOD-FP or TELEMAC.

### Replayable validation and run records

- **ANUGA.** Run the validation suite with `python run_auto_validation_tests.py` from `validation_tests/`, then produce a PDF per algorithm with `validations_produce_results.py` (requires LaTeX). Categories include analytical and laboratory cases (Okushiri). The standard run excludes long real-world cases. Users can replay validation in two commands. Source consulted: https://anuga.readthedocs.io/en/latest/reference/validation.html
- **WarpFlow v1.0** (Backhaus and Stamm, TU Dresden, GMD preprint, 2026, AGPLv3). Test and reproducibility bundle archived on Zenodo (10.5281/zenodo.22276867). CPU and GPU reproducibility, regression tests across versions, scripting API and plugin layer. Source consulted: https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/
- **Basilisk** (Popinet 2020) supplies source code to reproduce every result and figure in the article. Indirect evidence.
- **LISFLOOD-FP 8.2** publishes case files, data, a video tutorial and documentation. Source consulted (GMD article).
- **TELEMAC** ships a validation suite that developers replay for each release. Indirect evidence.
- **SWASHES** is a C++ library of analytical Saint-Venant solutions for testing a solver. Indirect evidence: https://arxiv.org/abs/1110.0288
- The survey found no hydraulic code combining one-command validation replay, a provenance-bearing run record for every result and a native engine MCP interface. ANUGA supplies replayable validation. Agentic HEC-RAS provides manifest-based provenance and MCP over a closed third-party engine.

---

## 8. Performance at ten million cells or more on a GPU

| Code | Physics | Published figure | Hardware | Status |
|---|---|---|---|---|
| WarpFlow v1.0 (2026 preprint) | Full Saint-Venant with advection, staggered C-grid, semi-implicit momentum | Dresden at 2 m, about **166 million cells** (91 million terrain cells), **14.4 min** for a 2 h event (one hour of 100-year rainfall). At 5 m, 51.7 s. | One consumer GPU (16 GB RTX 4080 according to reviewers) | Source consulted. Awaiting peer review. A reviewer notes the lack of comparison to urban observations. |
| LISFLOOD-FP 8.2 (2025) | Full Saint-Venant with adaptive DG2 | Initial uniform grid up to 16.8 million cells, speedups of 1.2 to 4.5 from adaptation | One 80 GB A100 | Source consulted. No absolute times recorded. |
| SERGHEI-SWE (GMD 2023, BSD) | Full Saint-Venant, first order | 552 million cells in 95.4 s on 128 GPUs (circular dam break). Malpasset on one A100 ran 6.5 times faster than a full CPU node. | Multiple GPUs | Source consulted. No absolute time on one GPU in the portion reviewed. |
| SERGHEI (SBAC-PAD 2025) | Same | Strong scaling to 1024 GPUs at over 90% efficiency | Frontier, JUWELS, JEDI, Aurora | Source consulted (abstract) |
| Inunda (2026) | **Local inertia** | 1.2 million cells, six days in 254 s | One A100 | Source consulted |
| RIM2D (GFZ Potsdam) | **Local inertia** | No cell count in the abstracts reviewed. Version 0.2 supports one GPU. | CUDA Fortran | Source consulted (Frontiers 2024 abstract) and indirect evidence (NHESS 2024) |
| TRITON (ORNL, Environ. Model. Softw. 141, 2021, open source) | 2D Saint-Venant, first order, local implicit friction | The abstract describes promising runtimes without figures. | One or more GPUs, Summit | Source consulted (OSTI abstract). The survey did not extract full-text figures because of file size. |
| HiPIMS (Loughborough, Newcastle) | Full Saint-Venant, Godunov | No cell count recorded. A national study covering England uses several GPUs (EGU 2026). | Multiple GPUs | Indirect evidence |
| Buttinger-Kreuzhuber et al. 2022 (Austria, regional scale) | Saint-Venant (authors' code, unconfirmed) | Tile with 50 million wet cells, three simulated days in under three days. Memory limit near 150 million cells. | One Titan RTX | Indirect evidence (PubMed Central blocked) |
| TUFLOW HPC | 2D Saint-Venant | Reported up to 100 times faster than Classic | GPU | Indirect evidence (manual) |
| InfoWorks ICM | 2D Saint-Venant | Reported speedup of 12 times or more | NVIDIA GPU | Indirect evidence |
| HEC-RAS 6.6 | Implicit 2D Saint-Venant or diffusion wave | CPU computation. RAS 2025's explicit solver was designed for future GPU porting. | CPU | Indirect evidence |

Full-text performance figures for TRITON, HiPIMS and LISFLOOD-FP 8.3 reviewed for the numerical-scheme decision are in `docs/science/bibliography.md`, section 2.7.

---

## List 1. Closest published sources for each existing component

- **Component 1, valley-scale 2D on a uniform GPU grid.** WarpFlow v1.0 is closest by size on one GPU (166 million cells at 2 m, 14.4 min for a 2 h simulation, consumer GPU, AGPLv3). Other examples include SERGHEI (BSD), TRITON, LISFLOOD-FP 8.x (GPL v3), TUFLOW HPC and ICM. Source consulted for WarpFlow: https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/
- **Component 2, nested local refinement driven by the domain-wide simulation.** MSN_Flood cascades 90, 30, 6 and 2 m domains with ghost cells in Cork. FUNWAVE-TVD uses block nesting with two-way coupling. TUFLOW Classic uses multiple domains. All three sources were consulted. COMCOT and PCOMCOT advertise one- and two-way nesting (indirect evidence). LISFLOOD-FP 8.2, GeoClaw and Basilisk adapt a single grid. https://nhess.copernicus.org/articles/17/205/2017/ and https://gmd.copernicus.org/articles/15/5441/2022/
- **Component 3, a 1D reach nested with a 2D area.** MIKE FLOOD, HEC-RAS, TUFLOW (ESTRY), MASCARET-TELEMAC and D-Flow FM (indirect evidence). Studies include Fernández-Nieto, Marin and Monnier 2010 (overlapping 1D and 2D), Bladé et al. 2012, Morales-Hernández et al. 2013, and Nwaigwe and Dedner 2017 (source consulted). All entries identified use two-way coupling. https://arxiv.org/abs/1701.02577
- **Component 4, local multilayer non-hydrostatic flow and 3D CFD driven by 2D.** Multilayer models in one framework include Basilisk (source consulted), SWASH and NHWAVE. Firdaus and Behrens 2026 implement local switching (source consulted). For 2D to 3D, examples are FLOW-3D HYDRO and Mintgen and Manhart 2018 (both two-way, sources consulted), shallowInterFoamOL (overlap), preCICE coupling (TUM master's thesis), and Choudhary et al. (monolithic hydrostatic 2D–3D coupling). https://basilisk.fr/src/layered/README
- **Component 5, two-way coupling and automatic model selection, excluded by the product.** Two-way coupling is the prevailing approach in the surveyed sources (FLOW-3D, Mintgen and Manhart, FUNWAVE-TVD, TELEMAC 2D–3D and 1D–2D). Applied mathematics publications on automatic model selection using error estimation include Perotto 2006 (source consulted) and Micheletti and Perotto 2008. Firdaus and Behrens 2026 implement local activation using indicators. https://www.numdam.org/item/M2AN_2006__40_3_469_0
- **Component 6, provenance, evidence, replay and agents.** ANUGA supports user-replayable validation. WarpFlow offers an archived reproducibility bundle. Agentic HEC-RAS adds hashed provenance manifests and MCP over a third-party engine in a pre-release. Hydrata provides an MCP interface for hosted ANUGA. AQUAH runs hydrological workflows end to end and generates a PDF report. Sources consulted for all five.

## List 2. Questions for which the search found no source

The survey used English queries on a general-purpose search engine, without access to subscription bibliographic databases, and hit several repository blocks. The results describe gaps in this search.

1. **One-way 2D–2D inundation nesting with a published quantitative transfer balance.** Queries: “one-way nested grid flood inundation model mass conservation interface error assessment shallow water”, “"one-way" nesting coarse fine shallow water flood model boundary conditions transferred "volume" error river urban fine resolution downscaling hydrodynamic” (expanded search), “COMCOT nested grid one-way two-way coupling tsunami model”, and “TUFLOW multiple 2D domains 2D/2D link different cell size nested domain”.
2. **One-way coupling from a 1D reach to a 2D area with a published interface validity check.** The queries in section 3 included “Morales-Hernández 2013 conservative 1D-2D…”, “Fernández-Nieto Marin Monnier 2010…” and “Bladé… 2012…”. All works found used two-way coupling.
3. **One-way forcing of a non-hydrostatic multilayer model by a 2D inundation simulation.** Queries: “Popinet 2020 vertically-Lagrangian non-hydrostatic multilayer solver Basilisk…”, “coupling Serre Green-Naghdi and nonlinear shallow water domain decomposition interface switching breaking”, and “SWASH non-hydrostatic wave-flow model layers… NHWAVE…”.
4. **One-way 2D Saint-Venant to 3D VOF coupling on a spillway, published in 2023–2026.** Queries: “coupled 2D shallow water 3D VOF spillway OpenFOAM one-way boundary condition 2023 2024 2025” and “2D-3D hybrid hydrodynamic model river shallow water coupled 3D Navier-Stokes preCICE 2024 2025 2026 hydraulic structure” (expanded search).
5. **Confirmation that the FLOW-3D Garrison Dam study (SEDHYD 2023) used the hybrid model.** Query: “FLOW-3D HYDRO Garrison Dam spillway hybrid shallow water 3D SEDHYD 2023”. The PDF returned HTTP 404.
6. **The name VAMONOS.** Query: “VAMONOS depth-averaged non-hydrostatic vertical moments Cea Fernández-Nieto shallow water”. The search found the VAM family.
7. **An operational inundation code that selects a model level through model-error estimation.** Query: “model adaptivity a posteriori modeling error estimation shallow water hierarchical models goal-oriented”.
8. **One workflow with 2D, nested refinement, 1D and a local model in one study file, using one-way coupling and transfer balances.** No dedicated query yielded a result and no source reviewed describes this combination.
9. **A hydraulic code with native engine MCP and validation that users can replay in one command.** Queries: “LLM agent hydraulic modelling HEC-RAS MCP server”, “agentic flood simulation large language model autonomous hydrodynamic model setup 2025 2026 arXiv”, “MCP server flood model TUFLOW OR LISFLOOD OR TELEMAC OR "shallow water" agent tools”, and “hydraulic model validation suite reproducible "one command" benchmark shallow water verification report open source”.
10. **The meaning of “agent-enabled” in Inunda.** The abstract and HTML of arXiv:2607.09614 and inunda.ai contained no passage on agents, language models or MCP.
11. **Facts unconfirmed because of access limits.** Choudhary et al., volume 151(1) and publication year 2025. Contents of mediaTUM 1546649 and 1577072 beyond excerpts. Single-GPU figures for TRITON and HiPIMS. A 2D and 3D partition in one D-Flow FM mesh. BASEMENT 1D–2D coupling and GPU support. Native ANSYS or STAR-CCM+ coupling with Saint-Venant.

Verification. Claude Opus ran the web survey on 29 December 2026. No human review had taken place, and the survey records the evidence status of each finding.

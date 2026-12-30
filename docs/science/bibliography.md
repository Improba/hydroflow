# Scientific bibliography

This record covers the publications, codes and datasets underlying the R0 2D scheme
decision (R-A1) and model specifications (R-A2). It lists the version read, its
location and its relevance, then maps the claims behind the scheme decision to their
evidence. The model specifications and architecture decision cite individual keys.

Agents reviewed these sources on 29 December 2026. Work included the 2D scheme,
multiscale coupling and third-party codes, plus readings and checks by an independent
reviewer from another model provider. No human reviewer participated.

## Evidence status

Every entry in part 1 and claim in part 2 uses one of four labels.

- **source consulted** means an agent opened the text and read the passage. The record identifies the address and location (equation, section or page) in the version actually read.
- **cross-checked derivation** means the project derived the result and verified it with a program (symbolic calculation, sampling or optimisation) or a different model in an independent review. The record points to that check.
- **indirect evidence** means an accessible source cites the fact or a listing supplies it (publisher page, bibliographic database, search snippet or archive metadata). The original text was unread.
- **hypothesis** means the fact was neither read nor cross-checked. Examples include a single agent's deduction, unopened text and unconfirmed prior knowledge.

Assign the weakest status on which a fact relies. Indirect evidence stays indirect
until the original text has been read. When two statuses apply, for example to a
published formula and a derived consequence, record both.

Keys follow the lowercase pattern `authorYEARword`. Use `sd` when the records supply
no year. An unrecorded title means that agents noted the journal, volume or DOI and
left the title blank. Never fill it from memory. Equation numbers refer to the
specified edition. Where the initial agent read a preprint and the reviewer read
the published version, give both sets of numbers. The original survey recorded
reviewer programs and output outside the repository as “reviewer's experiment of
29 December 2026, to be filed under `validation/reports/gates/r0/`”.

---

## Part 1. References

### 1.1. Hydrostatic reconstruction, well-balancing and positivity

#### `audusse2004hydrostatic`

- **Reference**: Audusse, Bouchut, Bristeau, Klein, Perthame, SIAM J. Sci. Comput. 25(6), 2050-2065, 2004, DOI 10.1137/S1064827503431090 (verified in OpenAlex). The research notes do not record the title.
- **Versions consulted**: (1) NTNU preprint 2003-044, converted from PostScript to text, https://www.math.ntnu.no/conservation/2003/044.ps.gz (landing page https://www.math.ntnu.no/conservation/2003/044.html), read for the 2D scheme survey. (2) Published version, copy hosted by UC Santa Cruz, https://creativecoding.soe.ucsc.edu/courses/cs488/finalprojects/shallow/Reference%20Papers/file_2004_siam.pdf, and indexed copy from Freie Universität Berlin, https://publications.imp.fu-berlin.de/478/1/file_2004_siam.pdf#page=7, both read by the independent reviewer.
- **Status**: source consulted
- **Use in HydroFlow**: First-order hydrostatic reconstruction and pressure corrections, well-balancing, positivity and a semidiscrete entropy theorem, and an interface CFL condition without a factor 1/2. Preprint numbering: reconstruction equations (2.8) and (2.13), interface elevation equation (2.9), states equation (2.12), corrected fluxes equations (2.14)–(2.16), theorem 2.1, proposition 2.2 equations (2.29)–(2.32), second order in theorem 3.1, and 2D extension in section 4.2. Published numbering: system equation (1.1), reconstruction and corrections equations (2.9)–(2.16), explicit Euler equation (2.28), and proposition 2.2 equations (2.29)–(2.33).

#### `audusse2005bristeau`

- **Reference**: Audusse and Bristeau, J. Comput. Phys. 206(1), 311-333, 2005, DOI 10.1016/j.jcp.2004.12.016. The research notes do not record the title.
- **Version consulted**: None. Bot protection blocked access to HAL inria-00070738.
- **Status**: hypothesis
- **Use in HydroFlow**: None so far. The agent recorded the reference without opening the text. See part 3.

#### `bouchut2004book`

- **Reference**: Bouchut's 2004 book. The research notes do not record the title or publisher.
- **Version consulted**: None. The book was inaccessible.
- **Status**: hypothesis
- **Use in HydroFlow**: None so far. See part 3.

#### `chen2017reconstruction`

- **Reference**: Chen and Noelle, “A New Hydrostatic Reconstruction Scheme Based on Subcell Reconstructions”, SIAM J. Numer. Anal. 55(2), 758-784, 2017, DOI 10.1137/15M1053074 (title and pages checked in OpenAlex). The title changed between the preprint and publication.
- **Versions consulted**: (1) IGPM Report 440, RWTH Aachen, December 2015, “A new hydrostatic reconstruction scheme motivated by the wet-dry front”, https://www.igpm.rwth-aachen.de/Download/reports/pdf/IGPM440.pdf, read for the 2D scheme survey. (2) Published version, read by the independent reviewer. LECTURES cites the Tsinghua archive copy, https://archive.ymsc.tsinghua.edu.cn/pacm_download/601/11911-SINUM-2017-Chen.pdf#page=1, accessed via its indexed copy. RELECTURE cites the RWTH Aachen PDF, https://www.igpm.rwth-aachen.de/Download/reports/noelle/2017.ChenNoelle_SINUM_M105307_newHR.pdf, and notes that direct access to the Tsinghua copy failed.
- **Status**: source consulted
- **Use in HydroFlow**: New interface elevation and source terms, the fraction of gravity recovered on a uniform slope by the Audusse, Morales de Luna, and Chen and Noelle schemes, and HLL wave speeds bounded by zero. IGPM 440 numbering: interfaces equations (2.2) and (2.3), Audusse review equations (2.5)–(2.8), reconstruction equations (2.15)–(2.18), positivity theorem 4.2, well-balancing theorem 4.5, entropy theorem 4.8 and equation (4.43), HLL in the entropy proof in remark 4.9 equations (4.60) and (4.61), CFL `dt/dx max(|u_i| + a_i) < 1/2` in section 5, gravity fractions equations (5.5)–(5.8) and figure 6 (section 5.2), and Malpasset in section 5.6. Published numbering: interfaces and states equations (2.2)–(2.4), reconstruction and sources equations (2.15)–(2.18), HLL, wave speeds and direction of mass flux next to vacuum equations (2.19)–(2.21), equality of depths with Audusse equation (3.36) (read with (3.37) and (3.38)), semidiscrete positivity under (2.21) in theorem 4.1, well-balancing theorem 4.3, semidiscrete entropy theorem 4.6, CFL in section 5.1, and thin-layer flow down a slope in section 5.3 and figures 5–7.

#### `delestre2012limitation`

- **Reference**: Delestre, Cordier, Darboux, James, C. R. Math. Acad. Sci. Paris 350(13-14), 677-681, 2012, DOI 10.1016/j.crma.2012.08.004 (verified in OpenAlex). The research notes do not record the title.
- **Versions consulted**: arXiv:1206.4986v2, 12 August 2012, https://arxiv.org/pdf/1206.4986v2 (survey and independent review), and the published Numdam edition, https://www.numdam.org/item/CRMATH_2012__350_13-14_677_0.pdf#page=1 (independent review). Both versions use the same numbering.
- **Status**: source consulted
- **Use in HydroFlow**: Alternative form of the reconstruction (equation 8), failure criterion in proposition 2.1 (equation 9), the mechanism that underestimates apparent slope (section 2.2, figure 1), and the sloping-plane case with its steady profile (section 3, equation 10).

#### `moralesdeluna2013reliability`

- **Reference**: Morales de Luna, Castro Díaz, Parés, 2013. Chen and Noelle give the year. The research notes do not record the journal or title.
- **Versions consulted**: arXiv:1210.6265 preprint, https://arxiv.org/pdf/1210.6265, sections 2.1 and 3.3, equations (2.6)–(2.12) and (3.7)–(3.12), proposition 3.1 and Appendix A (independent review). Chen and Noelle also summarize the modification in IGPM Report 440, section 2.2, equations (2.11)–(2.14).
- **Status**: source consulted
- **Use in HydroFlow**: Energy-based modification of hydrostatic reconstruction, which recovers a gravity fraction of `1/2` beyond `r = 1`. The upwind-source Roe variant balances a fully wet resting lake, but its unmodified formulas admit negative depths (independent calculation, part 2).

#### `bouchut2010subsonic`

- **Reference**: Bouchut and Morales de Luna, 2010, SIAM page https://epubs.siam.org/doi/10.1137/090758416 (public abstract). The research notes do not record the journal or title.
- **Version consulted**: Author copy, https://perso.math.u-pem.fr/bouchut.francois/publications/subsonic.pdf#page=1, sections 3.1–3.4, equations (3.1), (3.18), (3.28), (3.45), (3.46), and theorem 3.12. The reviewer used the indexed pages after direct access failed.
- **Status**: source consulted
- **Use in HydroFlow**: A subcritical reconstruction that balances steady Bernoulli states. The independent reviewer calculated its gravity fraction (part 2).

#### `berthon2012upwind`

- **Reference**: Berthon and Foucher, J. Comput. Phys. 231(15), 4993-5015, 2012. The publication citation is indirect, via Delestre et al. (2012). The notes do not record its title.
- **Versions consulted**: Two open author PDFs whose correspondence to the published article remains unconfirmed. (1) https://www.math.sciences.univ-nantes.fr/~berthon/articles/upwind_hydro.pdf, read for the survey: 1D condition equation (2.11), lemma 3 (convex combination of 1D schemes), theorem 4 and equations (5.12) and (5.13) on unstructured meshes, figures 12 and 13. (2) https://www.math.sciences.univ-nantes.fr/~berthon/articles/hydrostatic_upwind.pdf, read by the independent reviewer: equations (5)–(7), theorem 1, section 4. That version omits the positivity proof.
- **Status**: source consulted
- **Use in HydroFlow**: A sufficient positivity condition on unstructured grids with factor 1/2. The “hydrostatic upwind” scheme preserves positivity and avoids the defect identified by Delestre et al. in the sloping-plane test.

#### `xing2010positivity`

- **Reference**: Xing, Zhang, Shu, Adv. Water Resour. 33, 2010. The research notes do not record the title or page range.
- **Version consulted**: Preprint, https://www.math.purdue.edu/~zhan1966/research/paper/XZS2010.pdf.
- **Status**: source consulted
- **Use in HydroFlow**: First-order positivity with hydrostatic reconstruction and Lax–Friedrichs flux under `lambda alpha <= 1` in 1D (lemma 3.1, equation 3.4), and a 2D condition summing over directions on rectangles (proposition 5.1, equation 5.8).

#### `castro2007pares`

- **Reference**: Castro, Pardo, Parés, 2007. The research notes do not record the journal or title.
- **Version consulted**: None. Delestre et al. (2012) cite it in their conclusion.
- **Status**: indirect evidence
- **Use in HydroFlow**: Delestre et al. report that the scheme avoids the hydrostatic-reconstruction defect. Positivity is unproven.

### 1.2. Riemann solvers and wave speeds

#### `toro2001shock`

- **Reference**: Toro's 2001 Wiley book. The publisher's listing gives the title “Shock-Capturing Methods for Free-Surface Shallow Flows” and includes ISBN 978-0-471-98766-6 in its URL.
- **Version consulted**: Publisher listing, https://www.wiley-vch.de/en/areas-interest/engineering/mechanical-engineering-10me/fluid-mechanics-10me3/shock-capturing-methods-for-free-surface-shallow-flows-978-0-471-98766-6, including the table of contents (independent reviewer). The chapters were unavailable and the reviewer did not open the book.
- **Status**: indirect evidence
- **Use in HydroFlow**: The HLLC formulation comes from Xia et al. (2017), which cites the book. Its presentation in the book remains unchecked.

#### `toro1994hllc`

- **Reference**: Toro, Spruce, Speares, Shock Waves 4(1), 25-34, 1994 (original HLLC paper). The research notes do not record the title.
- **Version consulted**: None. Reference [24] in the DiffSWE2d bibliography, https://arxiv.org/pdf/2609.11426.
- **Status**: indirect evidence
- **Use in HydroFlow**: Origin of HLLC, cited by FullSWOF for upwinding the transverse velocity.

#### `toro2019hllc`

- **Reference**: Toro, Shock Waves 29(8), 1065-1082, 2019 (HLLC review). The research notes do not record the title.
- **Version consulted**: None. Reference [25] in the DiffSWE2d bibliography.
- **Status**: indirect evidence
- **Use in HydroFlow**: Bibliographic reference only.

#### `liang2004quadtree`

- **Reference**: Liang, Borthwick, Stelling, “Simulation of dam and dyke break hydrodynamics on dynamically adaptive quadtree grids”, 2004. The research notes do not record the journal.
- **Version consulted**: Public transcription, https://www.academia.edu/115962444/Simulation_of_dam_and_dyke_break_hydrodynamics_on_dynamically_adaptive_quadtree_grids, equations (11)–(17). The independent reviewer checked against Xia's thesis because the transcription loses some square-root notation.
- **Status**: source consulted
- **Use in HydroFlow**: HLLC with a contact wave and a dry bed, compared with the project formulation (review finding D4).

#### `lai2012dg`

- **Reference**: Lai, “Modeling one and two dimensional shallow water flows with discontinuous Galerkin method”, PhD thesis, Clemson, 2012 (record https://open.clemson.edu/all_dissertations/910/).
- **Version consulted**: Public transcription, https://www.academia.edu/84989448/Modeling_one_and_two_dimensional_shallow_water_flows_with_discontinuous_Galerkin_method, equations (4.17), (4.20) and (4.21) (independent reviewer).
- **Status**: source consulted
- **Use in HydroFlow**: Both complete wave-speed pairs at a dry bed.

### 1.3. Xia et al. scheme and friction

#### `xia2017srm`

- **Reference**: Xia, Liang, Ming, Hou, Water Resour. Res. 53(5), 3730-3759, 2017, DOI 10.1002/2016WR020055. The research notes do not record the title.
- **Versions consulted**: CC BY publisher PDF deposited at Loughborough, https://ndownloader.figshare.com/files/17072888 (scheme survey). Extraction corrupted signs. The survey restored the signs it could, but lost the sign of equation (29). Full publisher HTML, https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2016WR020055, sections 2 and 4.2 (independent reviewer), with equation images checked against Xia's thesis.
- **Status**: source consulted
- **Use in HydroFlow**: Surface reconstruction method (SRM), equations (24)–(34); bed-slope source, equation (32); implicit friction solved by Newton–Raphson, equations (35)–(41); analysis of earlier friction treatments, equations (13)–(17); time step, equation (42); HLLC in Appendix A1, equations (A1)–(A8); and tests in sections 5.1–5.6. Both versions use the same numbering in section 4.2.

#### `xia2017these`

- **Reference**: Xia, PhD thesis, Newcastle University, 2017, https://theses.ncl.ac.uk/jspui/bitstream/10443/3798/1/Xia%20X.%202017.pdf.
- **Version consulted**: Thesis PDF (independent reviewer), section 4.4.2, equations (4.23)–(4.41), including HLLC in (4.31)–(4.38).
- **Status**: source consulted
- **Use in HydroFlow**: Legible SRM and HLLC equations for checking the journal article.

#### `xia2018friction`

- **Reference**: Xia and Liang, Adv. Water Resour. 117, 87-97, 2018, DOI 10.1016/j.advwatres.2018.05.004. The research notes do not record the title.
- **Version consulted**: Deposited publisher PDF, https://ndownloader.figshare.com/files/17071943.
- **Status**: source consulted
- **Use in HydroFlow**: Closed-form implicit friction, section 3.3 equations (21)–(37), including (34); the `dt -> infinity` limit in section 3.4; reformulated SRM in equations (10)–(18); and CFL = 1.0 using the center-to-face distance, equation (40).

#### `lu2018comment`

- **Reference**: Lu et al., comment on Xia et al. (2017), Water Resour. Res., DOI 10.1002/2017WR021563, 2018.
- **Version consulted**: Publisher HTML, https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2017WR021563, section 3 (independent reviewer).
- **Status**: source consulted
- **Use in HydroFlow**: The authors report transient oscillations with SRM.

#### `xia2018reply`

- **Reference**: Xia et al., reply to Lu et al., Water Resour. Res., DOI 10.1002/2017WR021696, 2018.
- **Version consulted**: Publisher HTML, https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2017WR021696 (independent reviewer).
- **Status**: source consulted
- **Use in HydroFlow**: The authors' discussion of the observed effects of the oscillations.

#### `bristeau2001rr4282`

- **Reference**: Bristeau and Coussin, INRIA report RR-4282, 2001. The research notes do not record the title.
- **Version consulted**: None. Bot protection blocked HAL. The survey read the semi-implicit friction formula in the FullSWOF publication.
- **Status**: indirect evidence
- **Use in HydroFlow**: Origin of the FullSWOF semi-implicit friction treatment.

#### `liang2009marche`

- **Reference**: Liang and Marche, 2009. The research notes do not record the journal or title.
- **Version consulted**: None. Xia et al. (2017) cite and analyze it in equations (16) and (17), and Xia and Liang (2018) in section 1.
- **Status**: indirect evidence
- **Use in HydroFlow**: Xia et al. report an incorrect equilibrium velocity `u_inf = u*/2` from the friction splitting, and a limiter that drives velocity toward zero.

#### `burguete2008friction`

- **Reference**: Burguete et al., 2008. The research notes do not record the journal or title.
- **Version consulted**: None. Xia et al. (2017), section 3, cite it.
- **Status**: indirect evidence
- **Use in HydroFlow**: Xia et al. report that the friction limiter relaxes toward zero rather than the equilibrium state.

#### `song2011friction`

- **Reference**: Song et al., 2011. The research notes do not record the journal or title.
- **Version consulted**: None. Xia et al. (2017) cite it in equations (13)–(15).
- **Status**: indirect evidence
- **Use in HydroFlow**: The older implicit treatment recast as an explicit update, with incorrect equilibrium velocity according to Xia et al.

### 1.4. Convergence, analytical solutions and reference software

#### `banks2008convergence`

- **Reference**: Banks, Aslam, Rider, J. Comput. Phys. 227(14), 6985-7002, 2008. The research notes do not record the title.
- **Version consulted**: LLNL-JRNL-402386, https://www.osti.gov/servlets/purl/945128.
- **Status**: source consulted
- **Use in HydroFlow**: First-order L1 convergence at shocks. For a moving contact with nonzero numerical diffusion, order `p/(p+1)` for a scheme of order p, hence 1/2 for first order (abstract, section 2). The measured rates were 0.49–0.515 (table 1). A corner gives first-order L1 convergence (Appendix A).

#### `delestre2013swashes`

- **Reference**: Delestre et al., SWASHES, Int. J. Numer. Methods Fluids 72, 269-300, 2013, DOI 10.1002/fld.3741. arXiv gives the DOI and FullSWOF 2014 cites the page numbers, so the published version is indirect evidence.
- **Version consulted**: arXiv:1110.0288v7, 21 January 2016, record https://arxiv.org/abs/1110.0288v7 and PDF https://arxiv.org/pdf/1110.0288v7 (survey and independent reviewer). The record says the published version has errors and v7 fixes them. It does not list the corrections.
- **Status**: source consulted
- **Use in HydroFlow**: The analytical solution inventory (tables 1 and 3), `g = 9.81` m/s² (section 2.1), Stoker and Ritter (sections 4.1.1 and 4.1.2, printed pp. 22–24, unnumbered formulas), the approximate Dressler solution (section 4.1.3), and typos in the MacDonald source (remark 2, section 3.5).

#### `swashes2025pypi`

- **Reference**: Python package `swashes` 1.5.0, 25 April 2025, declared license CECILL-2.0, archive `swashes-1.5.0.tar.gz`, SHA-256 `dac39c32073b20d451e6bc88d8fb69e757d1bb947c91165e7247b7cd8c3ce62c`. A third party packages it in github.com/lrntct/swashes-python and conda-forge distributes it.
- **Version consulted**: Metadata https://pypi.org/pypi/swashes/json and feedstock https://github.com/conda-forge/swashes-feedstock (`recipe/meta.yaml`). The official site https://www.idpoisson.fr/swashes/ returned HTTP 503 on 29 December 2026.
- **Status**: source consulted
- **Use in HydroFlow**: Identifies a downloadable SWASHES distribution. HydroFlow does not depend on it.

#### `delestre2014fullswof`

- **Reference**: Delestre et al., “FullSWOF: A free software package for the simulation of shallow water flows”, arXiv:1401.4125, v3, 13 February 2025.
- **Version consulted**: https://arxiv.org/pdf/1401.4125v3.
- **Status**: source consulted
- **Use in HydroFlow**: CFL coefficients by dimension and order (section 4.2, equation 12), HLL with extremal eigenvalues (equation 11), upwinding of transverse velocity in 2D (end of section 4), semi-implicit Manning and Darcy–Weisbach friction (section 4.3.2), CeCILL-V2 license (section 5) and the cases in section 6.

#### `fullswof2012arxiv`

- **Reference**: 2012 FullSWOF article, arXiv:1204.3210v2. The research notes do not record the authors or title.
- **Version consulted**: https://arxiv.org/pdf/1204.3210v2.
- **Status**: source consulted
- **Use in HydroFlow**: `n_CFL = 0.5` at second order and 1 at first order in the 1D formulation (section III.3, equation 18), and semi-implicit Darcy–Weisbach friction (equation 14).

#### `fullswof2020code`

- **Reference**: FullSWOF_2D, latest known official release 1.09.02, dated 9 July 2020 (Software Heritage search excerpt). The 2014 article specifies CeCILL-V2.
- **Version consulted**: No source code. On 29 December 2026, https://www.idpoisson.fr/fullswof/ returned HTTP 503, https://sourcesup.renater.fr/projects/fullswof-2d/ did not respond, the previous University of Orléans address returned 404, and Software Heritage rejected automated access.
- **Status**: indirect evidence
- **Use in HydroFlow**: Rejected as an oracle candidate because the official source could not be downloaded. The license was read in `delestre2014fullswof` only. The LICENSE file remains unread.

### 1.5. GPU codes and published performance

#### `caviedes2023serghei`

- **Reference**: Caviedes-Voullième et al., SERGHEI-SWE v1.0, Geosci. Model Dev. 16, 977-1008, 2023, DOI 10.5194/gmd-16-977-2023. The research notes do not record the title.
- **Version consulted**: https://gmd.copernicus.org/articles/16/977/2023/gmd-16-977-2023.pdf (fraction bars lost during extraction, with a consistent reading from a second tool).
- **Status**: source consulted
- **Use in HydroFlow**: First-order finite volumes, forward Euler, augmented Roe and off-centred friction. Time step based on the directional maximum, CFL <= 0.5 (section 2, eq. 4). Double precision. Performance in section 7. Tables 2, 3, A1 and A2 give numerical errors using the unweighted norm in eq. (A3). SWASHES version 1.03 (section 4). The code availability statement specifies the BSD 3-Clause licence. Table 1 lists a BSD licence for LISFLOOD-FP 8.0 and TRITON.

#### `serghei2025code`

- **Reference**: SERGHEI-SWE code, tag `v2.1.0` (commit dated 14 February 2025). Zenodo archives v1.0 (7041423, MD5 `a974cc21475fe3eaf89a0e174ffadcf2`), v1.2.0 (8159947, MD5 `7383983422d62ae296e41f19af39a6b8`), v2.0.0 (13166466, MD5 `abfabfeabede7802ec0c152c33b6c5fc`) and v1.0 case archive (Zenodo 7041392, CC-BY-4.0, MD5 `3adb4855d67123ccf254a4372e9f9815`).
- **Version consulted**: The file `https://gitlab.com/serghei-model/serghei/-/raw/master/LICENSE`, README, GitLab tags API, Zenodo API and `serghei-model/serghei_testcases` repository tree at commit `3e009188b35708d67159c2024a09305413575cd7`.
- **Status**: source consulted
- **Use in HydroFlow**: The licence file specifies BSD 3-Clause. First choice of third-party oracle (R-B3).

#### `sbacpad2025serghei`

- **Reference**: SERGHEI paper presented at SBAC-PAD 2025. The research notes do not record the authors or title.
- **Version consulted**: Abstract (coupling survey).
- **Status**: source consulted (abstract)
- **Use in HydroFlow**: Strong scaling to 1024 GPUs at over 90% efficiency (Frontier, JUWELS, JEDI, Aurora).

#### `moraleshernandez2021triton`

- **Reference**: Morales-Hernández et al., TRITON, Environ. Model. Softw. 141, 105034, 2021. The research notes do not record the title.
- **Version consulted**: Accepted manuscript, https://www.osti.gov/servlets/purl/1783054 (section 2, frictionless test). The coupling survey used only the OSTI abstract.
- **Status**: source consulted
- **Use in HydroFlow**: Augmented Roe, CFL <= 0.5 based on the directional maximum, one test at 0.45. Harvey (Harris County) at 10 m, about 68 million cells, 10 days in under 30 min on multiple Summit V100 GPUs. The manuscript consulted does not specify floating-point precision.

#### `triton2026code`

- **Reference**: TRITON 2.1.1 code dated 14 August 2026, archive `triton-2.1.1.tar.gz` with a `.sha256` file, Kokkos and yaml-cpp submodules, and a `Dockerfile`.
- **Version consulted**: https://github.com/triton-hydro/triton/blob/2.1.1/LICENSE, README, `doc/introduction.rst` and `doc/papers.rst`.
- **Status**: source consulted
- **Use in HydroFlow**: The licence file specifies BSD 3-Clause. Ruled out because it shares SERGHEI's lineage and no documented figures were verified.

#### `shaw2021lisflood`

- **Reference**: Shaw et al., LISFLOOD-FP 8.0, Geosci. Model Dev. 14, 3577-3602, 2021. The research notes do not record the title.
- **Version consulted**: https://gmd.copernicus.org/articles/14/3577/2021/gmd-14-3577-2021.pdf.
- **Status**: source consulted
- **Use in HydroFlow**: FV1 (HLL, maximum Courant number 0.5 imposed by the well-balanced wetting and drying treatment) and DG2 (Courant number 0.33) in sections 2.1 and 2.2. Double precision. Above one million elements, a V100 GPU is 2.5 to 4 times as fast as 16 CPU cores. DG2 on a grid 2 to 4 times coarser competes with FV1 and ACC (abstract and conclusion). GPL v3.

#### `lisfloodfp2023v81`

- **Reference**: LISFLOOD-FP 8.1, Geosci. Model Dev. 16, 2391-2413, 2023. The research notes do not record the authors or title.
- **Version consulted**: Abstract (2D scheme survey).
- **Status**: source consulted (abstract)
- **Use in HydroFlow**: GPU ACC (local inertia) on uniform and multiwavelet-based nonuniform grids. GPU ACC is 2 to 28 times as fast as the CPU version, with speedups up to 320 times on nonuniform grids. Version 8.1 is not an FV2 release. GPL v3. The coupling survey describes static (multi)wavelet adaptivity in 8.1 (indirect evidence).

#### `chowdhury2025lisflood82`

- **Reference**: Chowdhury and Kesserwani, LISFLOOD-FP 8.2, Geosci. Model Dev. 18, 9827-9854, 2025. The research notes do not record the title.
- **Version consulted**: https://gmd.copernicus.org/articles/18/9827/2025/ (coupling survey). The 2D scheme survey only cites it (indirect evidence).
- **Status**: source consulted
- **Use in HydroFlow**: Dynamic MWDG2 adaptivity on GPU with a single error threshold. The largest initial uniform grid had 4096 x 4096 cells (about 16.8 million) on an 80 GB A100. Speedups of 1.2 to 4.5. A single adaptive grid without nesting or one-way coupling. GPL v3.

#### `rehman2026lisflood83`

- **Reference**: Rehman, Teferle, Kesserwani, LISFLOOD-FP 8.3, EGUsphere preprint egusphere-2026-6299. Discussion opened 9 December 2026. The research notes do not record the title.
- **Version consulted**: https://egusphere.copernicus.org/preprints/2026/egusphere-2026-6299/egusphere-2026-6299.pdf (abstract, sections 2.4 and 4, code availability).
- **Status**: source consulted
- **Use in HydroFlow**: Shaw et al.'s FV1 remains unchanged (HLL, well-balanced topography, implicit Manning friction). Performance gains come from memory improvements with no scheme changes. Single precision. Alzette and EA test 4 performance figures appear in part 2. GPL v3.

#### `lisfloodfp2026zenodo`

- **Reference**: Zenodo record 13121119, “LISFLOOD-FP 8.3 hydrodynamic model”, dated 13 October 2026, `LISFLOOD-FP-8.3.zip`, MD5 `abaa2e41b58f6c7df4443274bf130d4a`, declared licence GPL-2.0.
- **Version consulted**: https://zenodo.org/api/records/13121119 (metadata only, LICENSE file unread).
- **Status**: source consulted (metadata)
- **Use in HydroFlow**: The record mentions FV1, FV2 and DG2 solvers and a CUDA engine. The declared licence conflicts with the papers (part 2).

#### `xia2019hipims`

- **Reference**: Xia et al., HiPIMS, Adv. Water Resour. 132, 103392, 2019. The research notes do not record the title.
- **Version consulted**: R1 manuscript, https://ndownloader.figshare.com/files/17232146 (section 5.3, table 5), and manuscript from figshare record 9592013 (line stating that SRM is implemented).
- **Status**: source consulted
- **Use in HydroFlow**: First-order Godunov, HLLC, SRM, implicit friction, multiple GPUs. At 5 m, the Eden case (2500 km²) used 100 million cells and simulated 96 h in 37.5 h on 8 Tesla K80 GPUs. At 10 m, 25 million cells took 4.5 h. Precision and licence were not recorded.

#### `rim2d2024frontiers`

- **Reference**: RIM2D, Frontiers in Water 2024, DOI 10.3389/frwa.2024.1310182. The research notes do not record the authors or title.
- **Version consulted**: https://public-pages-files-2025.frontiersin.org/journals/water/articles/10.3389/frwa.2024.1310182/pdf.
- **Status**: source consulted
- **Use in HydroFlow**: Local inertia in CUDA Fortran on a Tesla P100, over 100 times faster than real time across about 26 km² and more than a million cells. Precision and licence were not recorded.

#### `li2026inunda`

- **Reference**: Z. Li, “A GPU-Native, Agent-enabled, Differentiable Solver for High-Resolution Flood Inundation Modeling” (Inunda), arXiv:2607.09614, 10 July 2026.
- **Version consulted**: https://arxiv.org/pdf/2607.09614 (sections 2 and 3), https://arxiv.org/abs/2607.09614 and https://arxiv.org/html/2607.09614.
- **Status**: source consulted
- **Use in HydroFlow**: Conservative local inertia in PyTorch, `dt = C dx / sqrt(g h_max)` with C = 0.4. Brays Bayou, 1.2 million cells at 10 m, 6 days, 949 079 steps in 254 s on an A100. Precision unspecified. The text consulted does not define “agent-enabled”.

#### `xu2026diffswe`

- **Reference**: Z. Xu, DiffSWE2d, arXiv:2609.11426, 10 September 2026. The research notes do not record the title.
- **Version consulted**: https://arxiv.org/pdf/2609.11426 (section 2.2) and https://arxiv.org/abs/2609.11426.
- **Status**: source consulted
- **Use in HydroFlow**: HLLC, MUSCL with minmod, second-order predictor-corrector, Audusse reconstruction followed by Chen and Noelle. `dt = CFL / (a_x/dx + a_y/dy)` (sum over directions). No published throughput. Code licence unrecorded.

#### `backhaus2026warpflow`

- **Reference**: Backhaus and Stamm (TU Dresden), WarpFlow v1.0, EGUsphere preprint egusphere-2026-5446. Discussion opened 5 November 2026. Zenodo reproducibility package 10.5281/zenodo.22276867. The research notes do not record the title.
- **Version consulted**: https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/egusphere-2026-5446.pdf (abstract, section 2.4, eq. 25, sections 3 and 6.2, table 10) and discussion page https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/ (both reviewers' reports, attached author response unread).
- **Status**: source consulted
- **Use in HydroFlow**: Staggered C-grid without a Riemann solver, semi-implicit momentum in advective form. CFL 0.95 based on a sum of speeds. Single precision required on GPU. Dresden figures in part 2. AGPL v3. Reviewers' criticisms.

#### `brodtkorb2019precision`

- **Reference**: Brodtkorb and Holm, arXiv:1912.02457. The research notes do not record the title.
- **Version consulted**: https://arxiv.org/pdf/1912.02457 (section 3, eq. 22).
- **Status**: source consulted
- **Use in HydroFlow**: In single precision, a formulation in `h` loses accuracy when water depth dominates wave amplitude. The published remedy stores the deviation from a reference elevation. Kurganov desingularisation for `u = hu/h` near dry conditions.

#### `brodtkorbsdgpu`

- **Reference**: Brodtkorb, Hagen, Lie, Natvig, “Simulation and visualization of the Saint-Venant system using GPUs”. The research notes do not record the journal or year.
- **Version consulted**: Preprint, https://andreas.folk.ntnu.no/papers/sw10.pdf (section 5.1, figure 9).
- **Status**: source consulted
- **Use in HydroFlow**: Single precision violates mass conservation at the round-off level even over a flat bed. With dry areas and variable bathymetry, scheme error dominates.

#### `brodtkorb2012single`

- **Reference**: Brodtkorb, Sætra, Altinakar, 2012. The research notes do not record the journal or title.
- **Version consulted**: None. Search result for the SINTEF record https://www.sintef.no/en/publications/publication/888971.
- **Status**: indirect evidence
- **Use in HydroFlow**: The claim that single-precision hardware suffices for real-world simulations.

#### `kesserwani2012liang`

- **Reference**: Kesserwani and Liang, 2012. The research notes do not record the journal or title.
- **Version consulted**: None. Cited by LISFLOOD-FP 8.0, section 2.2.
- **Status**: indirect evidence
- **Use in HydroFlow**: Origin of the maximum Courant number of 0.5 for LISFLOOD-FP's FV1.

#### `kesserwani2020sharifian`

- **Reference**: Kesserwani and Sharifian, 2020. The research notes do not record the journal or title.
- **Version consulted**: None. Cited by LISFLOOD-FP 8.0, section 1.
- **Status**: indirect evidence
- **Use in HydroFlow**: Depending on the case, DG2 is 4 to 12 times slower per element (“4 à 12 fois plus lent par élément”) than FV1.

#### `ayog2021`

- **Reference**: Ayog et al., 2021. The research notes do not record the journal or title.
- **Version consulted**: None. Cited by LISFLOOD-FP 8.0 and SERGHEI (section 2).
- **Status**: indirect evidence
- **Use in HydroFlow**: DG2 speedups of 2.6 and then 2. First order is described as a pragmatic choice (“choix pragmatique”) at very high resolutions.

### 1.6. Candidate third-party oracles

The R-B3 survey required no downloads or installations. The agents consulted only READMEs, documentation, LICENSE files, case files and papers. They read no solver source files.

| Key | Reference | Version consulted and location | Status | Use in HydroFlow |
|---|---|---|---|---|
| `telemac2026code` | TELEMAC-MASCARET (TELEMAC-2D), tag `v9.1.2` dated 1 October 2026 | `https://gitlab.pam-retd.fr/otm/telemac-mascaret/-/raw/v9.1.2/LICENSE.txt`, documents `examples/telemac2d/{dambreak,thacker,bump,malpasset,friction}/doc/*.tex`, case `t2d_ritter-hllc.cas` | source consulted (licence, case and documents), indirect evidence (build and role of `f2d_*.slf`) | GPL v3. Finite elements and finite volumes (first-order HLLC, kinetic, Roe, WAF) on triangles. Malpasset measurements recorded for P6 to P14. Second choice of oracle |
| `anuga2026code` | ANUGA 4.2.0 dated 13 November 2026, 3.2.0 dated 22 September 2025 recommended | `https://github.com/anuga-community/anuga_core/blob/4.2.0/LICENSE.txt`, `docs/source/mathematical_background.rst`, `docker/README.md`, `validation_tests/`, https://pypi.org/pypi/anuga/json, https://anuga.readthedocs.io/en/latest/reference/validation.html | source consulted | Apache 2.0. Kurganov, Noelle and Petrova central-upwind scheme on triangles. Validation can be replayed in two commands. File history shows a `CLAUDE.md` file and `claude/` directory since 29 March 2026 |
| `clawpack2026geoclaw` | GeoClaw (Clawpack) v5.15.0 dated 13 December 2026, sdist SHA-256 `5093b293660a847452d11d5ee211ef63a8e7b8c340ef7016efd358693f7cca3f` | `https://github.com/clawpack/geoclaw/blob/v5.15.0/LICENSE`, `examples/tsunami/bowl-slosh/README.rst`, https://www.clawpack.org/geoclaw.html | source consulted (licence, example and statement on solvers robust to dry conditions), indirect evidence (method inferred from paper titles) | BSD 3-Clause. Covers just one of our checks (Thacker) |
| `basilisksdcode` | Basilisk, no tagged version (darcs repository or latest archive) | http://basilisk.fr/src/COPYING, `/src/INSTALL`, `/src/saint-venant.h` | source consulted (licence, installation, documentation), indirect evidence (Kurganov flux) | GPL v3. Audusse reconstruction, default dry threshold 1e-10, adaptive tree. Ruled out for lack of a pinned version |
| `iber-sd` | Iber | web search | indirect evidence | Free after registration, Windows. No open source licence found. Ruled out |

### 1.7. Multiscale coupling and local models

See `docs/science/couplages-etat-de-l-art.md` for detailed findings with the same evidence labels. Entries S1 to S22 in section 7 of `docs/science/local-models.md` are included here whenever they identify a publication, code or dataset.

| Key | Reference | Version consulted and location | Status | Use in HydroFlow |
|---|---|---|---|---|
| `mintgen2018coupling` | Mintgen and Manhart, “A bi-directional coupling of 2D shallow water and 3D Reynolds-averaged Navier–Stokes models”, J. Hydraul. Res. 56(6), 771-785, 2018, DOI 10.1080/00221686.2017.1419989 | IAHR abstract, http://www.iahr.org/library/infor?pid=4079 | source consulted (abstract), indirect evidence (Dirichlet-Neumann method and shallowInterFoam code) | Two-way coupling of 2D Saint-Venant and 3D RANS models (local-models S21) |
| `mintgen2018these` | Mintgen, doctoral thesis “Coupling of Shallow and Non-Shallow Flow Solvers – An Open Source Framework”, TUM, 2018, mediaTUM 1369622 | none (bot protection) | indirect evidence | Open source coupling framework |
| `zeng2020these` | Zeng (attribution from snippets), doctoral thesis “An Open Source 2D-3D Coupled Model for flood simulations”, TUM, defence accepted 4 November 2020, mediaTUM 1546649 | none (bot protection) | indirect evidence | shallowInterFoamOL, overlapping cell-to-cell coupling (local-models S22) |
| `espinosapelaez-sd` | Espinosa Pelaez, master's thesis “A flexible approach to 2D-3D coupling of a Shallow-Water Equation solver to OpenFOAM”, TUM, mediaTUM 1577072 | none (bot protection) | indirect evidence | Coupling through preCICE. Errors depend on coupling direction and flow regime |
| `choudhary-sd` | Choudhary et al., J. Hydraul. Eng., DOI 10.1061/JHEND8.HYENG-13631, volume 151(1) and year 2025 unconfirmed | none (ASCE returned HTTP 403) | indirect evidence | Monolithic coupling of 2D and hydrostatic 3D in AdH |
| `miglio2005coupling` | Miglio, Perotto, Saleri, “Model coupling techniques for free-surface flow problems”, parts I and II, and “A multiphysics strategy for free surface flows”, 2005 | records | indirect evidence | Hydrostatic 1D-2D coupling and a hierarchy of 2D models. No 3D Navier-Stokes found |
| `fernandeznieto2010coupling` | Fernández-Nieto, Marin, Monnier, Computers & Fluids 39(6), 2010 | HAL record hal-00908275 | indirect evidence | Overlapping global 1D and local 2D models, two-way coupling, well-balanced global scheme |
| `blade2012coupling` | Bladé, Gómez-Valentín, Dolz et al., Adv. Water Resour. 42, 17-29, 2012 | snippets | indirect evidence | Conservative two-way 1D-2D flux coupling |
| `moraleshernandez2013coupling` | Morales-Hernández, García-Navarro, Burguete, Brufau, Computers & Fluids 81, 26-44, 2013 | snippets | indirect evidence | Conservative two-way 1D-2D coupling adapted to the flow regime |
| `nwaigwe2017horizontal` | Nwaigwe and Dedner, “Horizontal Coupling Method”, arXiv:1701.02577, 2017 | https://arxiv.org/abs/1701.02577 | source consulted | Well-balanced two-way 1D-2D coupling (agent inference from the text) |
| `echeverribar2020hybrid` | Echeverribar, Morales-Hernández, Brufau, García-Navarro, J. Hydroinformatics, 2020 | record https://zaguan.unizar.es/record/106750 | indirect evidence | Two-way coupling of 1D on CPU and 2D on GPU |
| `barthelemy2014mascaret` | Barthélémy et al., 2014 | snippets | indirect evidence | Overlapping MASCARET and TELEMAC domains, with two-way coupling during floods |
| `qin2019geoclaw` | Qin, LeVeque, Motley, GeoClaw on GPU, arXiv:1901.06798, 2019 | https://arxiv.org/abs/1901.06798 listed in the survey, unread | indirect evidence | A GPU runs 3.6 to 6.4 times as fast as 16 CPU cores |
| `popinet2011quadtree` | Popinet, “Quadtree-adaptive tsunami modelling”, Ocean Dynamics, 2011 | snippets | indirect evidence | Audusse scheme extended to an adaptive quadtree (Gerris) |
| `popinet2012tohoku` | Popinet, application to the 2011 Tohoku event, NHESS, 2012 | snippets | indirect evidence | Adaptive resolution from 250 m to 250 km |
| `popinet2020multilayer` | Popinet, J. Comput. Phys. 418:109609, 2020, Basilisk multilayer module | module page https://basilisk.fr/src/layered/README (local-models S9), abstract hal-02365730 (local-models S10) | source consulted (module page), indirect evidence (paper on vertical projection, multigrid and reproducibility) | Modules ranging from hydrostatic Saint-Venant to the non-hydrostatic extension |
| `choi2022funwave` | Choi, Shi, Malej, Smith, Kirby, Grilli, FUNWAVE-TVD, Geosci. Model Dev. 15, 5441-5459, 2022 | https://gmd.copernicus.org/articles/15/5441/2022/ | source consulted | Two-way block nesting without a quantified mass error at transfer |
| `comer2017msnflood` | Comer, Olbert, Nash, Hartnett, MSN_Flood, NHESS 17, 205-224, 2017 | https://nhess.copernicus.org/articles/17/205/2017/ (abstract) | source consulted (abstract), indirect evidence (excerpt from the full text on boundary errors) | Cascade of 90, 30, 6 and 2 m grids linked by ghost cells. The abstract does not specify direction or mass loss |
| `tuflow2026manual` | TUFLOW, Classic/HPC 2026.0 manual, 2D/2D Linking page | https://docs.tuflow.com/classic-hpc/manual/2026.0/TwoD2DLinking-2.html | source consulted | The quadtree in HPC supersedes the multiple domains of TUFLOW Classic |
| `zijlema2011swash` | Zijlema, Stelling, Smit, SWASH, Coastal Engineering, 2011 | https://swash.sourceforge.io/ (coupling survey), manual https://swash.sourceforge.io/online_doc/swashuse/swashuse.html (local-models S11) | indirect evidence (paper), source consulted (manual for the local models note) | Multilayer non-hydrostatic extension of Saint-Venant. GNU GPL according to the manual |
| `ma2012nhwave` | Ma, Shi, Kirby, NHWAVE, Ocean Modelling, 2012 | snippets | indirect evidence | Navier-Stokes in sigma coordinates. Licence unverified |
| `escalante2024vam` | Escalante-Sánchez, Morales-de-Luna, Cantero-Chinchilla, Castro-Orgaz, J. Comput. Phys. 504:112882, 2024, and Escalante, Morales de Luna, Castro, Appl. Math. Comput., 2018 | snippets | indirect evidence | VAM models with a cost comparable to Serre-Green-Naghdi. GPU version in 2018 (local-models S8) |
| `canterochinchilla2020vam` | Cantero-Chinchilla, Bergillos, Gamero, Castro-Orgaz, Cea, Hager, Water 12(11):3232, 2020 | https://www.mdpi.com/2073-4441/12/11/3232 (local-models S7) | source consulted (local models note), indirect evidence (coupling survey) | VAM profiles, equations and qualitative cost assessment. Dam breaks (local-models S7) |
| `firdaus2026nonhydro` | Firdaus and Behrens, “Two-Dimensional Locally Adaptive Non-Hydrostatic Extension of Shallow Water Equations”, arXiv:2606.27562, June 2026 | https://arxiv.org/abs/2606.27562 | source consulted | Indicator-based local non-hydrostatic correction with about 40% lower cost (local-models S13) |
| `perotto2006adaptive` | Perotto, “Adaptive modeling for free-surface flows”, ESAIM: M2AN 40(3), 469-499, 2006 | https://www.numdam.org/item/M2AN_2006__40_3_469_0 | source consulted, indirect evidence (model hierarchy) | Goal-oriented a posteriori model error estimator with automatic zone selection |
| `micheletti2008mox` | Micheletti and Perotto, MOX report 20/2008 | snippets | indirect evidence | Joint model and mesh adaptation |
| `wallwork2020goal` | Wallwork et al., SN Applied Sciences, 2020 | snippets | indirect evidence | Goal-oriented metric-based mesh adaptation for Saint-Venant |
| `flowscience-flow3d` | Flow Science, FLOW-3D HYDRO page “Hybrid shallow water / 3D flow model” | https://www.flow3d.com/modeling-capabilities/hybrid-shallow-water-3d-flow-model/ | source consulted | Two-way coupling of Saint-Venant and 3D blocks (local-models S20) |
| `jazayei2024springbank` | Jazayei, Pilechi, Mohammadian, “Comparative analysis of fully 3D and hybrid 2D/3D simulations in Flow-3D: a case study of Springbank Off-Stream Reservoir, Canada”, Canadian Dam Safety Conference, 2024 | https://nrc-publications.canada.ca/eng/view/object/?id=bd4cbb29-268d-409c-bc36-3fdb9ac09341 (abstract) | source consulted (abstract) | Comparison of hybrid and fully 3D models without numerical results in the abstract |
| `li2025aquah` | AQUAH, co-authored by Z. Li, arXiv:2508.02936, August 2025 | https://arxiv.org/abs/2508.02936 | source consulted | End-to-end agent for a hydrological model, with PDF report |
| `zhang2026agentichecras` | Zhang, Agentic HEC-RAS, MIT licence, 2026, prerelease | https://github.com/Zhonghao1995/Agentic-HEC-RAS and https://glama.ai/mcp/servers/be4q97n2d2 | source consulted | MCP server and hash-based provenance manifest for a third-party engine |
| `clbengineering2026rascommander` | CLB Engineering, ras-commander-mcp, MIT licence, 0.4.0 dated October 2026 | https://pypi.org/project/ras-commander-mcp/ | source consulted | Read-only MCP server for HEC-RAS projects |
| `hydrata-mcp` | Hydrata MCP Server, MIT licence | https://glama.ai/mcp/servers/l18jgtu6fk | source consulted | MCP tools for cloud-based ANUGA |
| `bonneton2011sgn` | Bonneton et al., J. Comput. Phys. 230, 2011, arXiv:1005.1586 | none | indirect evidence | Serre-Green-Naghdi assumptions (local-models S4) |
| `ranocha2024sgn` | Ranocha and Ricchiuto, arXiv:2408.02665 | arXiv | source consulted (flat bed formulation only) | Serre-Green-Naghdi equations and hyperbolic relaxation (local-models S5) |
| `macca2025sgn` | Macca, Boscheri, Ricchiuto, arXiv:2510.07539 | none | indirect evidence | Cost of the elliptic formulation (local-models S6) |
| `chanson-undular` | Chanson, page on the undular hydraulic jump | https://staff.civil.uq.edu.au/h.chanson/undular.html | source consulted | Undular hydraulic jump for 1 < Fr < 3 (local-models S3) |
| `zenodo2024ressauts` | Dataset of hydraulic jumps over a Gaussian obstacle, Zenodo 10581318, Scientific Data 11:313, 2024, DOI 10.1038/s41597-024-03135-0 | https://zenodo.org/records/10581318 | source consulted (repository), indirect evidence (paper) | Laboratory measurements published as files (local-models S14) |
| `zenodo-vamonos` | VAMONOS weir dataset, Zenodo 5062775 | https://zenodo.org/records/5062775 | source consulted | Laboratory measurements published as files (local-models S15) |
| `zenodo-obstacles` | Dataset of obstacles in series, Zenodo 16210418 | none (according to the design analysis) | indirect evidence | Candidate measurement dataset (local-models S16) |
| `openfoam2312interfoam` | OpenFOAM, interFoam solver documentation, version 2312 | https://doc.openfoam.com/2312/tools/processing/solvers/rtm/multiphase/interFoam/ | source consulted | Two phases, PIMPLE, `p_rgh` (local-models S17) |
| `dualsphysics-sd` | DualSPHysics | https://dual.sphysics.org/ | source consulted | LGPL, GPUs (local-models S18) |

---

### 1.8. Validation corpus references and measurements

#### `projet2026regression`

- **Reference** [A04 and A06 outputs](../../validation/references/regression/README.md) from the [standard run](../../validation/reports/gates/d1/threads/standard.json) at `1e54e90`.
- **Status**: source consulted. Both scientific cases passed before selection. An independent reviewer reproduced the archived outputs and approved the replay settings on 30 December 2026.
- **Use in HydroFlow** Compare later builds with an identified first-order CPU calculation. Agreement does not establish physical accuracy.

#### `projet2026solutions`

- **Reference**: The project derived exact solutions for three corpus cases with no paper as their source. These cover uniform flow down an inclined plane (Manning normal depth), a uniform sheet brought to rest by friction and a smooth simple wave over a flat bed before breaking. The modules are `validation/references/analytic/uniform_flow.py`, `friction_decay.py` and `simple_wave.py`.
- **Status**: cross-checked derivation. The independent reviewer (another model provider) derived each solution again from the equations, compared it with the module and substituted it back into the equations, with a negative control (`validation/references/residuals/`, 29 December 2026).
- **Use in HydroFlow**: References for cases `a09`, `a10`, `a12` and `l04`.

#### `projet2026vortex`

- **Reference**: Original synthetic construction of a steady pair of vortices. The prescribed velocity fixes a balancing bed, without extra forcing. See the [manufactured reference](../../validation/reports/gates/r0/manufactured/README.md).
- **Status**: cross-checked derivation by same-author symbolic substitution with altered inputs. A separate reviewer checked the acceleration and first cell means. This checks the continuous equations. It supplies no minimum convergence order.
- **Use in HydroFlow**: Supplemental manufactured solution for L10. Physical representativeness and numerical thresholds are outside this derivation.

#### `projet2026strip`

- **Reference**: Original [finite-grid certificate for A12](../../validation/reports/gates/r0/order-certificate/README.md), including the arithmetic assumptions and independent analytical integration.
- **Status**: cross-checked derivation. One agent derived and evaluated the intervals, a second reviewed the proof and the coordinator reproduced the recorded endpoints. All used one provider. Check the actual implementation against these assumptions before relying on the result.
- **Use in HydroFlow**: Finite-grid basis for the [A12 minimum](../../validation/reports/gates/r0/order-minima/README.md) on the three fixed grids of the simple wave. The proof does not transfer to shocks or the manufactured vortex.

#### `projet2026shock`

- **Reference**: [Wet-bed grid enclosures](../../validation/reports/gates/r0/wet-shock/README.md) using the exact Stoker reference from `delestre2013swashes` and the interval construction of `projet2026strip`.
- **Status**: cross-checked derivation. The reviewer identified a missing range in the rounding allowance and checked its correction. The program encloses the orders separately on four grid pairs. This evidence depends on the specified arithmetic, active flow and symmetry.
- **Use in HydroFlow**: The wet L01 depth minimum in the [order calculations](../../validation/reports/gates/r0/order-minima/README.md). The [Ritter tail calculation](../../validation/reports/gates/r0/ritter-tail/README.md) addresses a different, combined error.

#### `projet2026dryfront`

- **Reference**: [Dry-front certificate](../../validation/reports/gates/r0/dry-front/README.md) using the Ritter reference from `delestre2013swashes` section 4.1.2 and the specified binary64 update including discharge resets.
- **Status**: cross-checked derivation. An integer witness checks the trajectory and rational arithmetic encloses the reference, metrics and orders. Conditional technical review recorded in the study.
- **Use in HydroFlow**: The dry L01 depth minimum in the [order calculations](../../validation/reports/gates/r0/order-minima/README.md). This result assumes the specified expression sequence.

#### `projet2026vortexorders`

- **Reference**: [Curved-bed finite-grid certificate](../../validation/reports/gates/r0/vortex-orders/README.md) for the analytical fields of `projet2026vortex`. The construction uses the inviscid equations of `delestre2013swashes` with bed slope.
- **Status**: cross-checked derivation. The program checks input rounding, binary64 trajectories and interval metrics. A separate [oracle series](../../validation/reports/gates/r0/order-minima/series.json) checks both curved and flattened beds.
- **Use in HydroFlow**: The [L10 minima](../../validation/reports/gates/r0/order-minima/README.md) on three square grids. The result is conditional on the specified arithmetic and boundary reconstruction.

#### `projet2026oracle`

- **Reference**: The independent reviewer's oracle, written first in 1D and then in 2D from the papers (`audusse2004hydrostatic`, `chen2017reconstruction`, `xia2017srm`, `delestre2013swashes`) without reading the model sheet or the engine. Outputs include `validation/reports/gates/r0/schema-2d/` and the error levels underlying the corpus thresholds.
- **Status**: cross-checked derivation. A separate implementation by the science workstream reproduces the errors to seven digits in 1D and three digits in 2D on the Thacker case. Running a third-party code from a different flux family produces similar errors on the dam breaks (report under `validation/reports/gates/r0/code-tiers/`).
- **Use in HydroFlow**: Expected error levels on the same mesh, with their margins, and references for cases `l03` and `l05`.

#### `li2022urban`

- **Reference**: Li, Erpicum, Mignot, Archambeau, Pirotton, Dewals, “Laboratory modelling of urban flooding”, Scientific Data, 2022, DOI 10.1038/s41597-022-01282-w, data on Zenodo 5254164, CC BY 4.0.
- **Version consulted**: The agent surveying measurement cases read the Zenodo record and open access paper on 29 December 2026. The data archives had yet to be opened.
- **Status**: source consulted (record and paper), indirect evidence for archive contents.
- **Use in HydroFlow**: Case `m02` (steady flow in a street network, depths accurate to 1 mm and discharge to 0.5% according to the paper).

#### `biscarini2016malpasset`

- **Reference**: Biscarini et al., Water 8(11), 545, 2016, https://www.mdpi.com/2073-4441/8/11/545, CC BY 4.0. The research notes do not record the title.
- **Version consulted**: Tables 2 to 4 from the publisher's page, extracted programmatically by the data workstream on 29 December 2026.
- **Status**: source consulted for published values. The rights and uncertainty of the original measurements are unknown.
- **Use in HydroFlow**: Measurements for case `m04` (high-water marks, physical model probes and transformers).

#### `qiao2022malpasset`

- **Reference**: Qiao et al., Water 14(17), 2671, 2022, https://www.mdpi.com/2073-4441/14/17/2671, CC BY 4.0. The research notes do not record the title.
- **Version consulted**: Table 1 from the publisher's page, extracted programmatically by the data workstream on 29 December 2026.
- **Status**: source consulted
- **Use in HydroFlow**: Probe coordinates for case `m04`.

---

## Part 2. Claims about the 2D scheme

Each row records the claim's status, its source keys from part 1, the location in the version consulted, and any notes. RELECTURE denotes the independent review of R-A1, and LECTURES denotes the note on the provenance of the 1D reference solver formulas. The independent reviewer wrote both on 29 December 2026. Preserve the verification programs and their outputs for that trial under `validation/reports/gates/r0/`.

### 2.1. Reconstruction, equilibrium, and time-step condition

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| Audusse's first-order reconstruction: `z_{i+1/2} = max(z_i, z_{i+1})`, `h_{i+1/2-} = max(0, h_i + z_i - z_{i+1/2})`, `h_{i+1/2+} = max(0, h_{i+1} + z_{i+1} - z_{i+1/2})`, with states `(h_{i+1/2-}, h_{i+1/2-} u_i)` and `(h_{i+1/2+}, h_{i+1/2+} u_{i+1})` | source consulted | `audusse2004hydrostatic` | Preprint equations (2.8), (2.9), (2.12), and (2.13). Published equations (2.9), (2.12), and (2.13) | Read in both versions. |
| Corrected fluxes: `F_l = F(U-, U+) + (0, g/2 h_i^2 - g/2 h_{i+1/2-}^2)`, `F_r = F(U-, U+) + (0, g/2 h_{i+1}^2 - g/2 h_{i+1/2+}^2)`. Update equation `dx dU_i/dt + F_l(i+1/2) - F_r(i-1/2) = 0`, followed by explicit Euler | source consulted | `audusse2004hydrostatic` | Preprint equations (2.14) to (2.16). Published equations (2.14) to (2.16) and (2.28) | |
| The centred interface elevation is reported as unstable | source consulted | `audusse2004hydrostatic` | Preprint, sentence following (2.16) | |
| The common form `d = z_D - z_G`, `m_G = max(0, d)`, `m_D = max(0, -d)`, `h*_{G,D} = max(0, h_{G,D} - m_{G,D})` is identical to Audusse's reconstruction | cross-checked derivation | `audusse2004hydrostatic`, `chen2017reconstruction` | Audusse published equations (2.9) and (2.13), and Chen and Noelle published equation (3.36) | Derived in LECTURES and confirmed in RELECTURE (note 3.1). |
| Theorem 2.1: If the homogeneous flux is consistent, preserves positivity of h, and satisfies a cell entropy inequality, the scheme preserves positivity and the lake at rest, is consistent, and satisfies a semidiscrete entropy inequality | source consulted | `audusse2004hydrostatic` | Preprint theorem 2.1, section 2.1 | The independent reviewer did not record the theorem number in the published version. |
| The fully discrete scheme fails to satisfy a discrete entropy inequality. The counterexample has constant `h + z` and `u`, with nonzero `u`. No instability was observed while h remained positive | source consulted | `audusse2004hydrostatic` | Preprint section 2.2, before proposition 2.2 | |
| Chen and Noelle preserve semidiscrete positivity if the homogeneous scheme does, and preserve the lake-at-rest equilibrium with dry fronts. The semidiscrete entropy condition requires `F^h(h, hu, 0, 0) - hu >= 0` and `hu - F^h(0, 0, h, hu) >= 0` for the front mass flux, as satisfied by HLL with speeds bounded by zero | source consulted | `chen2017reconstruction` | IGPM 440 theorems 4.2, 4.5, and 4.8, equation (4.43), and remark 4.9. Published theorems 4.1, 4.3, and 4.6 and condition (2.21) | |
| Per-interface CFL condition without a factor of 1/2: If the homogeneous flux preserves positivity at an interface under `sigma(U_i, U_{i+1}) dt <= min(dx_i, dx_{i+1})`, the hydrostatic scheme does so under `sigma(U_{i+1/2-}, U_{i+1/2+}) dt <= min(dx_i, dx_{i+1})`, using the speed evaluated on reconstructed states. This condition is no more restrictive than the homogeneous solver's | source consulted | `audusse2004hydrostatic` | Proposition 2.2. Preprint equations (2.29) to (2.32). Published equations (2.29) to (2.33) | The 1/2 factor depends on how the flux preserves positivity. The first-order statement has no such factor. |
| For a flux that preserves positivity at interfaces only, extending positivity to the cell gives `sigma dt <= dx/2` in 1D and `dt (a/dx + b/dy) <= 1/2` in Cartesian 2D, equivalently `dt = 0,25 dx / max(a, b)` in the worst case | hypothesis | `audusse2004hydrostatic` | 2D scheme survey, remark after section 1 and conclusion of section 2, point 3 | Agent deduction, unpublished in this form. D1 below shows that 0.5 suffices for the project's HLL flux using face speeds. |
| Second order: positivity under half the CFL limit. Reconstructing h and `h + z` is the only choice that preserves the lake at rest with a dry shore | source consulted | `audusse2004hydrostatic` | Preprint proof of theorem 3.1, section 3, figure 1 | |
| The 2D extension uses a 1D normal flux per edge. It preserves the lake at rest and positivity if the 1D solver does. The source states no 2D CFL condition | source consulted | `audusse2004hydrostatic` | preprint, section 4.2 | |
| The consulted 2D positivity proofs use a sum over directions, `dt/dx \|\|(\|u\| + c)\|\| + dt/dy \|\|(\|v\| + c)\|\| <= w_1`, or, on an unstructured mesh, `dt max \|lambda±\| \|l_ij\| / \|T_ij\| <= 1/2` | source consulted | `xing2010positivity`, `berthon2012upwind` | XZS proposition 5.1, equation (5.8). Berthon and Foucher theorem 4, equations (5.12) and (5.13), and 1D condition (2.11) in `upwind_hydro.pdf` | |
| FullSWOF: `dt = C dx / sup(\|u\| + sqrt(g h))`, C = 1 (1D, order 1), 0.5 (1D, order 2), 0.5 (2D, order 1), 0.25 (2D, order 2) | source consulted | `delestre2014fullswof`, `fullswof2012arxiv` | 2014 v3 Section 4.2, eq. (12); 2012 Section III.3, eq. (18) | |
| Code time-step conventions: SERGHEI and TRITON use the directional maximum with CFL <= 0.5. LISFLOOD-FP uses Courant 0.5 for FV1 and 0.33 for DG2. Xia et al. use `dt = CFL min(d_i / (\|u_i\| + c_i))` with d_i the centre-to-edge distance and CFL = 1. WarpFlow uses the sum of outgoing speeds plus `sqrt(2) c`, with CFL 0.95. DiffSWE2d sums over directions | source consulted | `caviedes2023serghei`, `moraleshernandez2021triton`, `shaw2021lisflood`, `xia2017srm`, `xia2018friction`, `backhaus2026warpflow`, `xu2026diffswe` | SERGHEI equation (4), TRITON section 2, LISFLOOD-FP 8.0 sections 2.1 and 2.2, Xia 2017 equation (42), Xia and Liang 2018 equation (40), WarpFlow equation (25), DiffSWE2d section 2.2 | SERGHEI evaluates velocities at cell centres. |
| CFL limit of 1/2 for interior HLL faces in unsplit 2D: with `lambda` bounding the actual face wave speeds at the current step, `dt = 0,5 min(dx, dy) / lambda` guarantees `h >= 0` in exact arithmetic, including possible zero (D1b). Bound outflow coefficients face by face and set blocked sides to zero (D1a). Four dry neighbours give exactly `h' = 0` at CFL 0.5 (D1c). A step based on cell-centre speeds with coefficient 1 on c gives `h' = -h/3` with dry-bed wave speeds (D1d). For any CFL above 0.5, four neighbours of depth `eps h` give `h'/h = 1 - 2 CFL (1 - eps)`, negative for sufficiently small `eps` | cross-checked derivation | `audusse2004hydrostatic`, `chen2017reconstruction` | RELECTURE, statements D1a to D1d and section “D1 et note 3.2, 3.3 et 3.7” | Project derivation, checked with 60,000 samples per mode (flat bed, clipped bed elevation, simple min/max, dry-bed wave speeds) and differential optimisation. The independent reviewer marked D1a and D1b for correction to state the bounds on active faces and confirmed D1c and D1d. The 2D model sheet, section 5.6, spells out the dry branches and recomputes the bound at the current step. Measurements are kept under `validation/reports/gates/r0/schema-2d/relecture-equations/`. |
| For admissible boundary states only, the mass outflow is at most `h_i (a + un_i)/2`. This bound completes the HLL proof at open boundaries for `C <= 1` in real arithmetic | hypothesis | None | [2D model sheet](models/shallow-water-2d.md), sections 5.6 and 6.1 | Project derivation, independent review pending. [Counterexample to checking the face alone and random samples](../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json). |
| At an open boundary, the bed-slope correction `g h_i max(0, min(d, h_i - h_j + d))` preserves rest and extends the slope force for active uniform-depth flow on a plane with compatible traces | hypothesis | None | [2D model sheet](models/shallow-water-2d.md), section 6.2 | The project proposed this closure and [tested it with two negative controls](../../validation/reports/gates/r0/schema-2d/bords-et-positivite/results.json). Xia et al. do not propose it. |
| A valid cell-centre upper bound is `max(\|u_n\| + 2 sqrt(g h))` in both directions, including boundary states and speeds after the dry-state guard | hypothesis | None | RELECTURE, section D1 | The independent reviewer derived this from `h* <= h`. The project has yet to check it again. |
| The survey recommended `dt = CFL / max_i((\|u_i\| + c_i)/dx + (\|v_i\| + c_i)/dy)` with CFL = 0.5, and a dry-front positivity trial at CFL 0.5 and 0.9 | hypothesis | None | 2D scheme survey, conclusion of section 2, point 5 | The project dropped this initial recommendation. D1d rules out coefficient 1 for dry-bed waves with `2c`. Decision 0010 chooses different wave speeds and the sum of directional maxima. |

### 2.2. Fraction of gravity captured on a uniform slope

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| With `r = dx \|z_x\| / h` (`beta = 1/r` in Chen and Noelle), captured gravity is `1 - r/2` for `r <= 1` in all three reconstructions (Audusse, Morales de Luna, Chen and Noelle). For `r > 1`, the fractions are `1/(2r)`, `1/2`, and `1 - 1/(2r)`, respectively | source consulted | `chen2017reconstruction`, `audusse2004hydrostatic`, `moralesdeluna2013reliability` | IGPM 440 section 5.2, equations (5.5) to (5.8) and figure 6. Published discussion of slope flow in section 5.3 and figures 5 to 7. RELECTURE D2a, D2b, and section D2 | Chen and Noelle published the result. Project trials obtained it independently, and the independent reviewer confirmed it by symbolic calculation from Audusse (2.9), (2.13), and (2.14) and Chen and Noelle (2.15) to (2.18). The reviewer also recalculated the Morales de Luna value `1/2` beyond `r = 1`. The result is a cross-checked derivation as well as a consulted source. |
| Delestre et al. give a qualitative invalidity criterion, `dz >= h_{i+1/2-} >= 0` or `-dz >= h_{i+1/2+} >= 0`. The effect is particularly visible at first order and persists at second order. The paper does not quantify error. Estimated range: `h* <= \|alpha\| dx` | source consulted | `delestre2012limitation` | Proposition 2.1, equation (9), section 3, figure 2, and conclusion | |
| For uniform discharge sustained by Manning friction, the discrete velocity is `sqrt(f)` times the normal velocity. Deviations are `-5,131670 %` at `r = 0,2` (both), `-29,289322 %` at `r = 1`, and, at `r = 10`, `-77,639320 %` (Audusse) and `-2,532057 %` (Chen and Noelle) | cross-checked derivation | `audusse2004hydrostatic`, `chen2017reconstruction` | RELECTURE D2c and section D2, “Manning” | Confirmed by the independent reviewer's discrete balance, including the fixed point of the split step. |
| Audusse's corrections capture only `g h d / 2` at `d = h` | cross-checked derivation | `audusse2004hydrostatic` | RELECTURE, note 3.4 | Corrects a sentence in the project's scheme note. |
| The SRM of Xia et al. captures the full gravity contribution at interior faces for active uniform-depth flow on a plane with `0 < r <= 1`: `db = 0`, `w_L = w_i + (b_{i+1} - b_i)`, `h_L = h_i`, and source `g h_i (b_i - b_{i+1})`, with no pressure difference in the flux | cross-checked derivation | `xia2017srm`, `xia2017these` | Xia 2017 equations (24) to (34), thesis equations (4.23) to (4.41), and RELECTURE section D2, “Question ouverte” | The survey author derived this from equations (24) and (32), and the independent reviewer cross-checked the same formulas. The paper states that the SRM preserves the original slope when necessary (section 4.2, source consulted) and demonstrates it for uniform flow on a slope (section 5.1, figure 5). The reviewer adds that for `r > 1` with `h < eps_h`, the dry-neighbour branch can reduce the formal force to `g h^2`. |
| SRM formulas: `w_L = w_i + max(0, min(b_{i+1} - b_i - db, w_{i+1} - w_i))`, symmetric `w_R`, `b_f = max(b_L, b_R)`, `h_{L,R} = max(0, w_{L,R} - b_f)`, source `(1/Omega) sum (g/2)(h_i + h_{L,k})(b_i - bbar_{f,k}) n_k l_k`, and a local bed modification with `eps_h = 1e-10 m` | source consulted | `xia2017srm`, `xia2018friction`, `xia2017these` | Xia 2017 equations (24) to (34), Xia and Liang 2018 equations (10) to (18), and thesis equations (4.23) to (4.41) | The sign in equation (29) is missing in the 2017 PDF and visible in equation (15) of the 2018 paper. |
| The SRM preserves an exact lake at rest with a shoreline and bounds face depths by cell depths. In combination with the project's HLL flux, D1 gives non-negativity in interior cells | source consulted | `xia2017srm` | Xia 2017 section 4.2 and RELECTURE section D2 | The authors state the lake-at-rest result. The independent reviewer calculated the depth bounds and the combination with D1 from the formulas, a cross-checked derivation. `lu2018comment` reports transient oscillations, discussed in `xia2018reply`. |
| Other approaches: centred source alone (fraction 1, fails the lake at rest over three wet cells), Berthon and Foucher (fraction 1 in the strictly upwind branch, `61/64` in an example with Rusanov), Morales de Luna et al. with Roe and an upwind source (fraction 1, depth `-0,5` in a counterexample at CFL 0.5), and Bouchut and Morales de Luna (fraction 1 in supercritical flow, `0,976988739` and `1,330232166` in two subsonic examples) | hypothesis | `berthon2012upwind`, `moralesdeluna2013reliability`, `bouchut2010subsonic` | RELECTURE, section D2, “Question ouverte” | Calculations by the independent reviewer from the original formulas in `hydrostatic_upwind.pdf`, arXiv:1210.6265, and the author's copy of `subsonic.pdf`. The project has yet to cross-check them. Berthon and Foucher recover the correct behaviour in the Delestre test (figures 12 and 13 in `upwind_hydro.pdf`, source consulted) without computing a fraction. |

### 2.3. HLL and HLLC fluxes and wave speeds

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| HLLC formulation used by Xia et al.: four regions, intermediate fluxes `f*_L = (f*_1, f*_2, v_L f*_1)` and `f*_R = (f*_1, f*_2, v_R f*_1)` based on the HLL flux, and contact speed `S_M` | source consulted | `xia2017srm`, `xia2017these`, `liang2004quadtree` | Xia 2017 appendix A1, equations (A1) to (A3) and (A8). Thesis equations (4.31) to (4.38). Liang et al. equations (11) to (17) | Toro's book (`toro2001shock`), cited by Xia et al., was not consulted. |
| Wave speeds of Xia et al. (and HiPIMS): wet bed `S_L = min(u_L - c_L, u* - c*)` and `S_R = max(u_R + c_R, u* + c*)`. Dry bed `S_L = u_R - 2 c_R` or `S_R = u_L + 2 c_L`. Star states come from the two-rarefaction approximation | source consulted | `xia2017srm`, `lai2012dg` | Xia 2017 equations (A4) to (A7), and Lai equations (4.17), (4.20), and (4.21) | These speeds differ from Einfeldt's. |
| FullSWOF HLL: `c_1 = inf(u - c)` and `c_2 = sup(u + c)` over both states. The source gives neither Einfeldt estimates nor zero bounds. In 2D the transverse velocity is upwinded by the sign of `u_L + u_R` | source consulted | `delestre2014fullswof` | Section 4.2, eq. (11); end of section 4 | |
| Chen and Noelle bound HLL speeds using zero: `s- = min(u- - a-, u+ - a-, 0)`,`s+ = max(u- + a-, u+ + a+, 0)` | source consulted | `chen2017reconstruction` | IGPM 440, remark 4.9, eq. (4.60), (4.61); published version eq. (2.19), (2.20) | |
| None of the open sources examined uses Einfeldt speeds (Roe averages) at a dry front. The examined texts give no wave-speed formulas for LISFLOOD-FP or DiffSWE2d | source consulted | `xia2017srm`, `delestre2014fullswof`, `chen2017reconstruction`, `shaw2021lisflood`, `xu2026diffswe` | 2D scheme survey, section 3 | The status covers statements found in the sources. The broader absence claim remains a hypothesis. |
| Project HLLC identities: `U_HLL = (S_D U_D - S_G U_G - F_D + F_G)/(S_D - S_G)`, `h_HLL = (A + B)/(S_D - S_G)`, and `F_1 = (S_D A + S_G B)/(S_D - S_G)`, with `A = h*_G (u_G - S_G)` and `B = h*_D (S_D - u_D)`. Then `S* = F_1 / h_HLL`. Tangential flux is mass flux times donor tangential velocity. Flux is zero for two dry states | cross-checked derivation | `xia2017these`, `liang2004quadtree` | RELECTURE D4, notes 3.2 and 3.3 | The independent reviewer confirmed these identities by calculation and tests. |
| The project's min/max flux speeds do not bound the exact waves. For `g = 1`, `h*_G = 1`, `h*_D = 0,01`, and `u_G = u_D = 0`, the right shock travels at `1,245271284` with `S_D = 1`. D1 still holds because it uses the local speeds `u ± c` | hypothesis | None | RELECTURE, note 3.2 and section “Flux, contact et ondes” | Numerical counterexample from the independent reviewer, still awaiting a project cross-check. |
| With hydrostatic reconstruction, a bed step above the downstream free surface, and subcritical flow, HLLC mass flux is `(1/3) hu_L + (2/3) h_L sqrt(g h_L)` (waterfall effect) | source consulted | `xia2017srm` | Annex A1, end | |
| Among the recent codes examined only HiPIMS and DiffSWE2d use HLLC. LISFLOOD-FP FV1 and FullSWOF use HLL, SERGHEI and TRITON use augmented Roe, and WarpFlow, Inunda, RIM2D, and ACC have no Riemann solver | source consulted | `xia2017srm`, `xia2019hipims`, `xu2026diffswe`, `shaw2021lisflood`, `rehman2026lisflood83`, `delestre2014fullswof`, `caviedes2023serghei`, `moraleshernandez2021triton`, `backhaus2026warpflow`, `li2026inunda`, `rim2d2024frontiers` | 2D scheme survey, code table in section 3 | The finding covers the codes surveyed. |

### 2.4. Friction

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| Closed-form implicit friction: with `m = q^n + dt A` and `tau = dt g n^2 (h^n)^{-7/3}`, `q^{n+1} = m (sqrt(1 + 4 tau \|m\|) - 1) / (2 tau \|m\|)` componentwise. Set `q^{n+1} = m` when the term is below 1e-10. The limit `dt -> infini` is the slope-friction equilibrium | source consulted | `xia2018friction` | Section 3.3, equations (21) to (37), including (34), and section 3.4 | Flow can reverse relative to `q^n` within a time step, which the authors consider physical. |
| The factor `k = 2 / (1 + sqrt(1 + 4 a R))`, with `a = dt g n^2 / h^(7/3)` and `R = \|\|q°\|\|`, zeros the implicit residual in one or two dimensions, belongs to `]0, 1]`, and preserves the direction of `m`, so there is no reversal relative to `m` | cross-checked derivation | `xia2018friction` | RELECTURE D3 and note 3.6 | Derived from equation (34) in the survey. The independent reviewer verified the zero residual with SymPy for `h > 0` and `dt >= 0`. |
| FullSWOF semi-implicit friction (Bristeau and Coussin): `q^{n+1} = q* / (1 + g n^2 dt \|q^n\| / ((h^n)^{4/3} h^{n+1}))` for Manning, with an analogous form for Darcy-Weisbach. The factor belongs to `]0, 1]` | source consulted | `delestre2014fullswof`, `fullswof2012arxiv`, `bristeau2001rr4282` | 2014 section 4.3.2 and 2012 equation (14) | The formula comes from the consulted sources. Non-reversal is an immediate inference by the agent and remains a hypothesis. The original INRIA report was not read. |
| The earlier implicit method and Liang and Marche splitting give the wrong equilibrium velocity. Clipping relaxes towards zero instead of equilibrium. Xia 2017 Newton-Raphson converges in two to three iterations and takes under 10% of the flux computation time | source consulted | `xia2017srm`, `xia2018friction`, `liang2009marche`, `song2011friction`, `burguete2008friction` | Xia 2017 equations (13) to (17), section 3, section 4.3, and equations (35) to (41). Xia and Liang 2018 section 1 | The denominator's factor 2 for Liang and Marche comes from a PDF with corrupted signs. The original cited articles were not read, so their contents are indirect evidence. |
| LISFLOOD-FP FV1 uses implicit Manning friction without giving the formula. WarpFlow uses a semi-implicit face treatment with a friction depth floor of 1e-3 m. SERGHEI attributes differences in subcritical flow to friction discretisation | source consulted | `rehman2026lisflood83`, `backhaus2026warpflow`, `caviedes2023serghei` | 8.3 Section 2.4; WarpFlow section 2.4; SERGHEI sections 2 and 4.1 | |
| GPU DG2 loses competitiveness in a catchment with runoff because friction in thin layers restricts time steps. A friction treatment like Xia and Liang (2018) is suggested to remove the restriction | source consulted | `shaw2021lisflood` | summary, conclusion | |

### 2.5. Expected convergence

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| In L1, genuinely nonlinear waves (shocks) give first order. A moving contact with nonzero numerical diffusion gives `p/(p+1)` for a scheme of order p, hence 1/2 at first order. Measured rates range from 0.49 to 0.515 (N = 41 to 321, CFL 0.8). At a corner, the rate is 1 in L1 and 1/2 in L-infinity | source consulted | `banks2008convergence` | Abstract, section 2, table 1, appendix A | |
| The `u ± c` fields of 1D Saint-Venant are genuinely nonlinear. In 2D, the linearly degenerate `u` field adds transverse velocity or tracer transport | hypothesis | `delestre2014fullswof` | FullSWOF section 4 (three eigenvalues in 2D) | The source was consulted in part. The character of the fields was not verified there. |
| Expected test results: L1 rate near 1 for depth in 1D (Stoker, Ritter), and asymptotic rate 1/2 for moving shear or tracer with nonzero numerical diffusion in 2D using first-order HLL or HLLC | hypothesis | `banks2008convergence` | 2D scheme survey, section 8 | Agent deduction. |
| SERGHEI reports Ritter `L1(h) = 0,00396 m` at 1,000 cells and `0,00068 m` at 10,000, with rates of 0.6 then 0.76, in a norm unweighted by cell size | source consulted | `caviedes2023serghei` | Table 3, equation (A3) | Convert the norm convention before comparing. |

### 2.6. Single precision

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| The published way to mitigate single-precision loss is to conserve elevation relative to a reference level, while retaining single precision | source consulted | `brodtkorb2019precision` | Section 3, eq. (22) | |
| Single precision violates mass conservation at the rounding-error level, even on a flat bed. With dry areas and variable bathymetry, scheme error dominates | source consulted | `brodtkorbsdgpu` | Section 5.1, figure 9 | |
| « single precision hardware is sufficiently accurate for real-world simulations » | indirect evidence | `brodtkorb2012single` | SINTEF record | |
| LISFLOOD-FP 8.3 single-precision CUDA FV1 matches CPU depth in 99.3% of selected Alzette cells (24 hourly outputs, at least one run with over 1 cm of water). RMSE 0.09 mm, maximum difference 5 mm. Checked against 8.0 double-precision CPU FV1 on EA 4 | source consulted | `rehman2026lisflood83` | Section 4, including section 4.3 and table 7 for Alzette | |
| WarpFlow uses float32 in the core and float16 only for diagnostic storage. Flux and friction terms cannot tolerate half precision. Double-precision requests are downgraded on the GPU | source consulted | `backhaus2026warpflow` | Section 3 | |
| Double-precision codes include SERGHEI (“All results ... double-precision arithmetic”) and LISFLOOD-FP 8.0 (“configured with double precision for all calculations”) | source consulted | `caviedes2023serghei`, `shaw2021lisflood` | SERGHEI Section 2; LISFLOOD-FP 8.0 | |
| Proposed mitigation: precompute bed differences at each face | hypothesis | None | 2D scheme survey, section 11 | No source was found. Xia et al. precompute face bed elevations to reduce cost (equation 26). |
| A float32 ulp is about 3e-5 m at 256 m elevation, comparable with the dry threshold. Test a high-elevation lake at rest in float32 | hypothesis | None | 2D scheme survey, section 11 | Agent calculation and recommendation. |

### 2.7. Published GPU performance

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| LISFLOOD-FP 8.3 FV1 (HLL): Alzette July 2021 at 10 m, 2,440 x 4,362 = 10,643,280 cells, 4,677,444 in the catchment (56% NoData), 24 h simulated in 9.4 min on one A100 (105 min in 8.2), 182,412 time steps in single precision. M1 Max: 33 min. EA 4: 4,950 million updates per second at 8 million cells (A100), 1,740 million (M1 Max) | source consulted | `rehman2026lisflood83` | Abstract, section 2.4, and section 4 | Only published result consulted that reaches ten million cells and simulates 24 h in under 15 min with a Godunov scheme. |
| Derived rates for LISFLOOD-FP 8.3 are about 3.4e9 updates per second counting all cells and 1.5e9 counting the catchment only. CAP-1 requires about 2.0e9 updates per second with all cells active and a mean time step of 0.47 s | hypothesis | `rehman2026lisflood83` | 2D scheme survey, section 10, “Lecture pour CAP-1” | Agent calculation from published values. |
| WarpFlow v1.0: Dresden, one-hour 100-year rainfall, two-hour window, 2 m, about 1.66e8 cells including 9.1e7 terrain cells, about 14.4 min on an RTX 4080 (15.4 h on 24 CPU threads). At 5 m, 51.68 s. Core rates of 6.22 Gcells/s (dense) and 6.11 Gcells/s (tiled) over 99,959,004 wet cells at fixed time step. Single precision, dry tiles skipped, scheme without shock capturing | source consulted | `backhaus2026warpflow` | Abstract, sections 2.4, 3, and 6.2, and table 10 | Preprint still under peer review. One reviewer requests a comparison with ACC and a shock-capturing FV1 scheme. The other notes missing validation against urban observations. |
| SERGHEI-SWE v1.0 uses double precision. For Malpasset at 10 m, one A100 runs at about 6.5 times a JUWELS CPU node and one RTX 3070 at 2.2 times. Circular dam break benchmarks at 64, 256, and 552 million cells include 552 million in 95.4 s on 128 GPUs, with good strong scaling up to 64 A100 GPUs for 256 million cells. No cell throughput is published | source consulted | `caviedes2023serghei` | sections 2 and 7 | |
| TRITON: Harvey at 10 m, about 68 million cells, ten days simulated in under 30 min on multiple Summit V100 GPUs. Floating-point precision is unspecified and BLUPS figures were not found in the text | source consulted | `moraleshernandez2021triton` | Section 2 and experiments | |
| LISFLOOD-FP 8.0 uses double precision. On more than one million elements, a V100 is 2.5 to 4 times faster than 16 CPU cores | source consulted | `shaw2021lisflood` | sections 1, 2.2, 3 | |
| HiPIMS: Eden at 5 m, 100 million cells, 96 h simulated in 37.5 h on eight Tesla K80 GPUs. At 10 m, 25 million cells in 4.5 h. Precision not recorded | source consulted | `xia2019hipims` | Section 5.3, table 5 | |
| Inunda (local inertia): 1.2 million cells at 10 m, six days, 949,079 time steps in 254 s on A100 (about 3,700 steps/s or 4.5e9 updates/s). Blackwell was 3.1 times faster than A100. Precision was unspecified | source consulted | `li2026inunda` | sections 2 and 3 | The published figures were consulted directly. The rate in updates per second is a hypothesis calculated by the agent. |
| RIM2D (local inertia): Tesla P100, more than 100 times faster than real time on about 26 km² and more than one million cells | source consulted | `rim2d2024frontiers` | text of the article | |
| LISFLOOD-FP 8.2: initial uniform grid of up to 16.8 million cells on an 80 GB A100. Adaptation gives speedups of 1.2 to 4.5. Absolute times were not recorded | source consulted | `chowdhury2025lisflood82` | GMD article | |
| Quantified cost and benefit of a GPU MUSCL-FV2 scheme | hypothesis | None | 2D scheme survey, section 12 | No figure was found. Version 8.3 mentions FV2 without quantifying it. DG2 is reported as 4 to 12 times slower per element than FV1, based on indirect evidence (`kesserwani2020sharifian`, cited by `shaw2021lisflood`). |

### 2.8. Third-party code licences

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| SERGHEI-SWE: BSD 3-Clause | source consulted | `serghei2025code`, `caviedes2023serghei` | LICENSE file and paper's code availability section | Zenodo archives say “other-open”. The LICENSE file governs. |
| TRITON: BSD 3-Clause | source consulted | `triton2026code` | Version 2.1.1 LICENSE file | The 2D scheme survey had only indirect evidence from SERGHEI table 1. |
| LISFLOOD-FP: GPL v3 in the 8.0 and 8.3 papers, GPL-2.0 in the 8.3 Zenodo metadata, and BSD in SERGHEI table 1 | source consulted | `shaw2021lisflood`, `rehman2026lisflood83`, `lisfloodfp2026zenodo`, `caviedes2023serghei` | Version 8.0, version 8.3 code availability, and Zenodo record 13121119 | The conflict remains unresolved because the LICENSE file has not been read. The articles and metadata were consulted directly. The SERGHEI table is indirect evidence. |
| TELEMAC-MASCARET: GPL v3 | source consulted | `telemac2026code` | LICENSE.txt of v9.1.2 | |
| ANUGA: Apache 2.0 | source consulted | `anuga2026code` | LICENSE.txt of 4.2.0 | |
| GeoClaw: BSD 3-Clause | source consulted | `clawpack2026geoclaw` | Version 5.15.0 LICENSE file | The coupling survey treated the licence as unverified. |
| Basilisk: GPL v3 | source consulted | `basilisksdcode` | `src/COPYING` | The coupling survey treated the licence as unverified. It remains open in the local models note (L9). |
| FullSWOF: CeCILL-V2 | source consulted | `delestre2014fullswof` | Section 5 | Unread LICENSE file (official sources inaccessible). This status refers to the article. |
| WarpFlow: AGPL v3 | source consulted | `backhaus2026warpflow` | Code availability | |
| SWASHES (PyPI package): CECILL-2.0 declared | source consulted | `swashes2025pypi` | PyPI metadata | This status refers to the package metadata. |
| DiffSWE2d, Inunda, HiPIMS, RIM2D: licence not recorded | hypothesis | `xu2026diffswe`, `li2026inunda`, `xia2019hipims`, `rim2d2024frontiers` | | No licence text was consulted. |
| Iber: no open-source licence found | indirect evidence | `iber-sd` | web search | |

### 2.9. Validation cases

| Claim | Status | Key(s) | Location | Note |
|---|---|---|---|---|
| The full SWASHES v7 list includes bumps, MacDonald and variants, Stoker, Ritter, and Dressler dam breaks, and Thacker and Sampson oscillations. Dressler is a first-order approximate solution | source consulted | `delestre2013swashes` | tables 1 and 3, section titles, section 4.1.3 | |
| Stoker and Ritter parameters: `h_L = 0,005 m` on [0, 10] m, dam break at 5 m, comparison at 6 s, `h_R = 0,001 m` and then 0 | source consulted | `delestre2013swashes` | Sections 4.1.1 and 4.1.2 | Read by the independent reviewer (LECTURES). |
| Chen and Noelle's plane: `z = -alpha x / 100` on [0, 3] m, `u = 0,5` m/s, 50 cells, t = 10 s. `h = 0,02` m with alpha from 16 to 21 in the report, and thin-layer variant `h0 = 0,004` m in the published paper | source consulted | `chen2017reconstruction` | IGPM 440 section 5, equations (5.1) and (5.2). Published section 5.3, figure 7 | |
| Delestre et al.'s plane: L = 10 m, `h0 = 0,02` m, `q0 = 0,01` m²/s, `dx = 0,1` m, slopes of 5% and 13% to 18% | source consulted | `delestre2012limitation` | Section 3, eq. (10) | |
| Malpasset: 2,600 elements, Manning 0.033, 17 police survey points, and nine gauges in the 1:400 physical model. Differences between reconstructions (0.04 to 0.14 m) are much smaller than differences from measurements (RMSD 3.0 to 4.0 m) | source consulted | `chen2017reconstruction` | IGPM 440 section 5.6, tables 1 to 3 | TELEMAC also supplies a table listing points P6 to P14 (`telemac2026code`). |

### 2.10. Corrections to the initial analysis

The original design analysis remains outside the repository and made some claims from memory. The 2D scheme survey checked them against the sources. Each correction keeps its evidence status.

1. “CFL at most 0.5 is the positivity condition for hydrostatic reconstruction.” Audusse et al. specify a per-interface condition with no factor of 1/2 (proposition 2.2, source consulted). The factor depends on the flux. The 2D proofs consulted sum over directions, and first-order FullSWOF uses C = 1 in 1D and C = 0.5 in 2D (source consulted). For the project's HLL flux, the 0.5 limit on face wave speeds is a cross-checked derivation (D1).
2. “HLLC is the most common choice in recent codes.” The survey does not establish this. Among the codes examined, only HiPIMS and DiffSWE2d use it (source consulted).
3. “HLLC with Einfeldt speeds.” The Toro formulation used by Xia et al. uses the two-rarefaction approximation and dry-bed speeds `u ± 2c` (source consulted).
4. The LISFLOOD-FP 8.0 table is confirmed: GPL v3, DG2 costs 4 to 12 times as much per element but is equivalent to a grid 2 to 4 times finer, and the GPU is 2.5 to 4 times faster than 16 cores beyond one million elements (source consulted, except the 4 to 12 factor, which is indirect evidence). Version 8.0 uses double precision, and 8.1 to 8.3 use single precision on the GPU. Version 8.1 ports ACC to the GPU, rather than FV2. SERGHEI table 1 incorrectly lists LISFLOOD-FP 8.0 as BSD (source consulted).
5. “FullSWOF uses HLL and MUSCL and is licensed under CeCILL.” Confirmed. HLL is the default among several fluxes, MUSCL and ENO are supported, and the licence is CeCILL-V2 (source consulted). Semi-implicit friction is available with both Manning and Darcy-Weisbach.
6. Delestre et al.'s limitation for thin sheets on steep slopes where the bed step exceeds water depth is criterion (9) (source consulted). Loss of the gravity contribution also occurs in fully wet flow (`1 - r/2`, Chen and Noelle equation 5.7, source consulted and cross-checked derivation). Chen and Noelle correct only the partly wet regime. Among the reconstructions examined, only the Xia et al. SRM captures the full gravity contribution at interior faces for active uniform-depth flow on a plane. The agent derived this and the independent reviewer cross-checked it. It is not a statement by the authors.
7. The Chen and Noelle (2017) citation is confirmed (SIAM J. Numer. Anal. 55(2), 758-784). The published title is “A New Hydrostatic Reconstruction Scheme Based on Subcell Reconstructions”. IGPM 440 from 2015 has a different title (source consulted).
8. The Dressler solution is approximate and appears in SWASHES section 4.1.3. Chen and Noelle confirm Malpasset's Manning coefficient of 0.033 and the 1:400 physical model with gauges in section 5.6 (source consulted).
9. “The positivity CFL condition suffices at first order for wetting and drying.” The GPU target requires a precision caveat. Fast codes such as LISFLOOD-FP 8.3 and WarpFlow use single precision. Brodtkorb et al. show this violates mass conservation at the rounding-error level, and the published mitigation is to use a deviation from a reference level (source consulted).
10. CAP-1: the LISFLOOD-FP 8.3 preprint (egusphere-2026-6299) reports 10,643,280 cells, including 4,677,444 active cells, with 24 h simulated in 9.4 min on A100 using single-precision FV1 HLL. WarpFlow reports 166 million cells (91 million terrain cells), with 2 h simulated in 14.4 min on RTX 4080 using a scheme without shock capturing that reviewers criticised (source consulted).

---

## Part 3. Inaccessible or unread sources

| Source | Access attempt | Affected claims |
|---|---|---|
| Audusse et al. (2004), FU Berlin copy on core.ac.uk (https://core.ac.uk/download/267950648.pdf) | Cloudflare challenge denied access | The independent reviewer read the published version via the UCSC copy and the indexed FU Berlin copy |
| Audusse and Bristeau (2005), HAL inria-00070738 (`audusse2005bristeau`) | Bot protection | No claim in part 2 depends on it. The reference remains a hypothesis |
| Bouchut's 2004 book (`bouchut2004book`) | Inaccessible | No claim in part 2 depends on it |
| Toro's 2001 book (`toro2001shock`) | Read the publisher's record only | HLLC is sourced to Xia et al., their thesis, and Liang et al. |
| Original HLLC papers (`toro1994hllc`, `toro2019hllc`) | Unread | The origin of HLLC remains indirect evidence |
| Bristeau and Coussin INRIA report RR-4282 (`bristeau2001rr4282`) | HAL denied access | The semi-implicit friction formula was read in FullSWOF only |
| Delestre's thesis (2010), https://theses.hal.science/tel-00587197/document | Bot protection | No claim in part 2 depends on it |
| Chen and Noelle, published version, Tsinghua copy | Indexed fragments available (LECTURES), no response to direct access (RELECTURE). The RWTH PDF was used | Published equation numbers rely on the two partial sources. Fraction equations (5.5) to (5.8) are recorded only from IGPM 440 |
| Xia et al. (2017), publisher PDF (https://onlinelibrary.wiley.com/doi/pdfdirect/10.1002/2016WR020055 and https://agupubs.onlinelibrary.wiley.com/doi/pdf/10.1002/2016WR020055), Newcastle record https://eprints.ncl.ac.uk/237772, Loughborough repository https://dspace.lboro.ac.uk/dspace-jspui/handle/2134/34197 | HTML page instead of PDF, no response, HTTP 403 | Used Loughborough's figshare repository, the publisher's HTML, and the thesis. The sign of equation (29) comes from the 2018 paper |
| Bouchut and Morales de Luna (2010), author copy | Direct access failed. Indexed pages were read | The independent reviewer's fraction calculations for this scheme |
| Berthon and Foucher positivity proof in `hydrostatic_upwind.pdf` | Omitted by the authors in this version | Positivity rests on the statement of theorem 1 and on `upwind_hydro.pdf`. The correspondence between the two PDFs and the published paper is unverified |
| TRITON manuscript at the publisher (https://www.sciencedirect.com/science/article/am/pii/S1364815221000773) | HTML page instead of manuscript | Used OSTI. Floating-point precision and BLUPS figures were not recorded |
| WarpFlow authors' response to reviewers (supplement AC1) | Unread | Scope of the initial comparisons with LISFLOOD-FP 8.3 announced by the authors |
| Official FullSWOF_2D source and SWASHES site (HTTP 503 from idpoisson.fr, no response from sourcesup.renater.fr, Software Heritage denied access) | 29 December 2026 | FullSWOF was ruled out as a reference solver and its LICENSE file was unread. SWASHES was available only as a third-party package |
| LISFLOOD-FP 8.3 LICENSE file | Unread | Licence conflict in part 2.8 |
| Repository `serghei-model/serghei-tests` (404 without authentication) and Zenodo archive 7041392 contents (no response to preview) | 29 December 2026 | Exact inputs for SERGHEI's Ritter case and compatibility of cases from v1.0 with v2.1.0 |
| Book and papers cited by Xia et al. on friction (Song et al. 2011, Liang and Marche 2009, Burguete et al. 2008) | Unread | The analysis relies on Xia et al.'s account |
| Repositories blocked for coupling sources: mediaTUM, theses.hal.science, portal.fis.tum.de, PubMed Central (bot protection), ascelibrary.com, esaim-m2an.org, core.ac.uk (HTTP 403), and sedhyd.org (404) | 29 December 2026 | Theses by Mintgen, Zeng, and Espinosa Pelaez, Choudhary et al., TELEMAC 2D-3D coupling, and the Garrison dam case. See `docs/science/couplages-etat-de-l-art.md` |
| Claims S12 and S19 in the local models note | Taken from the design analysis kept outside Git | Estimated costs, SPH limits, and validity criterion for a one-way interface remain hypotheses |

Verification: An agent (Claude Opus) compiled this on 29 December 2026 from source notes gathered by agents and reading notes from an independent reviewer using another provider. No human review was performed. Codex updated the boundary hypotheses. The second provider was unavailable for this update (V4). A further independent review is pending.

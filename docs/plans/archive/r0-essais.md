# R0 technical trials

| Item | Value |
|---|---|
| Phase | R0, consolidation, trials E0 to E7 |
| Plan status | `closed with exceptions` |
| Date | 29 December 2026 |
| Phase closed | 29 December 2026 |
| Time cap (V2) | Two days per trial. At the deadline, use the simplest option and reopen the question later |
| Main plan | [R0](r0.md) covers goals, entry conditions, waves, the gate, phase cleanup, and closeout |
| Sources | Design archive v1.0, implementation plan for technical trials and architecture analysis. See the [conventions](../conventions.md), [guide](../README.md), and T, V, X, and O in [decisions](../decisions.md) |

## 1. Goal

Resolve open technical decisions through bounded trials.

## 2. Common trial rules

1. Give each trial one question, two days, a dataset, and measurements. Record the outcome in an architecture decision of at most 30 lines reviewed by the independent reviewer.
2. Keep disposable code outside the repository in `conception/essais/<topic>/` and remove it during R0 phase cleanup.
3. Use programs to generate measurements. Copy them to `validation/reports/gates/r0/` before destroying the prototype, and cite them in the decision.
4. Record the question, candidates, measurements, choice, remaining gaps, and what would reopen the question.
5. Use existing access and free resources. Do not incur costs or create accounts (V3, V18).
6. Mark the PR `technical`. Include only the decision, measurements, and any needed extension of `scripts/clean.sh`.
7. The proposed team is Architecture (Fable for decisions and Opus for prototyping), Execution (Sonnet) for measurements, and an independent reviewer for the decision.
8. Run GDAL and QGIS in labelled containers pinned by image digest and xarray in a Python environment isolated under `.work/`. System package installation is outside scope. As of 29 December 2026, QGIS, GDAL, xarray, and sympy are absent from the reference machine. If a reader cannot be run this way within half a day, proceed with the other readers and record it.

| Trial | Wave | Question | Decision | Used in |
|---|---|---|---|---|
| E0 | 1 | What can we reuse from GazFlow, and which UI framework should we use? | O4 | D0 (frontend), D2, D6 |
| E2 | 1 | Can pure Rust read actual terrain rasters? | O5 | D2 (terrain import) |
| E3 | 1 | Is Zarr v3 suitable for computed fields? | O5 | D0 (storage) |
| E4 | 1 | Can a single Rust definition generate every contract? | O5 | D0 (contracts) |
| E7 | 1 | Can CI stay within five minutes with real dependencies? | O6 | D0 (`rust` and `front` jobs) |
| E1 | 2 | Which renderer best serves the Studio? | O3 | D2 (Studio) |
| E5 | 2 | Does a static binary maintain performance on another system? | No O item | C1, D6 |
| E6 | 2 | Which plotting library should we use? | Q4 in `docs/PRODUCT.md` | D2 (plots) |

## 3. Wave 1 trials

### E0. GazFlow reuse and UI framework

| Field | Contents |
|---|---|
| Goal | Assess reuse of GazFlow's desktop shell, Linux and Windows packaging, server skeleton, and map components. Compare React with the team's existing Vue experience |
| Proposed agent | Default team (rule 7) |
| Depends on | S0 |
| Files | UI framework decision in `docs/architecture/adr/`, annotated inventory in `docs/architecture/reuse.md` |
| Serves | `technical` |
| Evidence | Command-generated inventory of files, sizes, and dependencies in a GazFlow clone, with estimated reuse cost per component. Use paths relative to GazFlow's root |
| Cleanup | Standard, and remove temporary GazFlow clones |

1. Read the public GazFlow repository at `https://github.com/Improba/gazflow` in a clone under `.work/` or an existing clone identified by its remote. Treat it as read-only.
2. Identify generic and gas-specific components and estimate reuse costs.
3. Compare React with reuse of the Vue frontend for setup cost, availability of map and plot integrations for E1 and E6 candidates, and CI impact.
4. Record the decision. There is no design default. If the trial is inconclusive at the deadline, select the simplest option and revisit later.

### E2. Raster reading

| Field | Contents |
|---|---|
| Goal | Determine whether pure Rust reads actual IGN rasters without a native library |
| Proposed agent | Default team |
| Depends on | R-C1 (extract and tile recorded in the manifest) |
| Files | Raster reading decision in `docs/architecture/adr/` |
| Serves | `technical` |
| Evidence | Prototype reads of a raster-service extract and a downloaded tile, with comparison to GDAL in a labelled container pinned by digest. Compare dimensions, extent, coordinate system in GeoKeys, no-data value, and elevation statistics |
| Cleanup | Standard |

1. Read the extract and tile and inspect compression, predictor, GeoKeys, no-data values, and no-data regions.
2. Compare values against GDAL run locally in a labelled container (rule 8).
3. Record the decision. The fallback is a native library isolated in an optional crate outside the engine and CI.

### E3. Field format

| Field | Contents |
|---|---|
| Goal | Determine whether Zarr v3 is suitable for computed fields |
| Proposed agent | Default team |
| Depends on | S0 |
| Files | Field format decision in `docs/architecture/adr/` |
| Serves | `technical` |
| Evidence | Write a field from Rust and obtain matching value hashes in xarray, QGIS, and the browser. Record build time, enabled library features, and static binary build outcome |
| Cleanup | Standard, plus labelled reader containers and isolated Python environments |

1. Write a three-dimensional field indexed by time, y, and x in chunks from Rust.
2. Read it again and compare values programmatically using xarray isolated under `.work/`, QGIS in a labelled container pinned by digest, and a program-driven browser (rule 8).
3. Set enabled library features. The defaults build two C libraries that the engine and CI should avoid.
4. Check static binary compatibility.
5. Record the decision. The design proposes Zarr v3 subject to the trial. If inconclusive at the deadline, select the simplest option and revisit later.

### E4. Contract generation

| Field | Contents |
|---|---|
| Goal | Check whether one Rust definition can generate the study schema, OpenAPI description, TypeScript types, and MCP tools |
| Proposed agent | Default team |
| Depends on | S0 |
| Files | Contract generation decision in `docs/architecture/adr/` |
| Serves | `technical` |
| Evidence | Comparator output for all four artefacts from the same type, with discrepancies in names, types, required fields, and defaults. Measure compile cost |
| Cleanup | Standard |

1. Define a representative test type for one section of the study file and generate all four artefacts using each candidate pipeline.
2. List differences and measure compile cost.
3. Pin the MCP protocol to the current revision using the official Rust SDK. Base long-running calls on the product's run identifiers.
4. Record the decision. There is no design default. If inconclusive at the deadline, select the simplest option and revisit later.

### E7. CI under real dependencies

| Field | Contents |
|---|---|
| Goal | Determine whether CI stays within five minutes with actual dependencies, and set budgets and the cold-cache exception (V10) |
| Proposed agent | Default team, with Execution (Sonnet) collecting durations from GitHub |
| Depends on | S0 |
| Files | CI budgets decision in `docs/architecture/adr/`, measured budgets in `docs/testing.md`, GitHub cache and artefact cleanup in `scripts/clean.sh`, `scripts/tests/` |
| Serves | `technical` |
| Evidence | Program-recorded GitHub job durations on a disposable branch, with three runs per job with a warm cache and three with a cold cache |
| Cleanup | Remove the disposable branch and use `scripts/clean.sh` to remove trial caches and artefacts. Record cleanup in the PR |

1. Build a canary workspace with representative server, contract, MCP, archive, and parallelism dependencies, plus a frontend with the heaviest renderer candidate.
2. Push it to a disposable branch with a trial workflow and measure actual GitHub runner durations under the repository's current visibility (X2). Keep the branch unmerged.
3. Use the measurements to set budgets for `rust` and `front`, the cold-cache exception cap, and the cache-warming workflow.
4. Track the minute allowance and limit runs to those needed (V3).
5. Add the GitHub cleanup in `scripts/clean.sh` and its negative test.
6. Record the decision. If durations exceed the target, document the cold-cache exception and reduce job load to stay within the existing allowance (X7).

## 4. Wave 2 trials

### E1. Rendering engine

| Field | Contents |
|---|---|
| Goal | Choose among CesiumJS, a flat scene with three.js or Giro3D, and MapLibre with deck.gl |
| Proposed agent | Default team, with Execution (Sonnet) running the benchmark |
| Depends on | V (real result field with a wetting front), E0 |
| Files | Rendering engine decision in `docs/architecture/adr/` |
| Serves | `technical` |
| Evidence | Benchmark timing files for a scripted camera path and animation. Record median, 95th percentile, and worst frame time, time to first display, memory, and actual renderer. Three passes with candidates alternating |
| Cleanup | Browser processes launched by the benchmark, temporary profiles, and desktop shell builds |

1. Build a page that runs its benchmark automatically and writes timings to a file.
2. In the first round, run the three candidates in program-driven Chrome using the vertical slice field. Record power state each pass and discard battery-powered measurements.
3. Record the actual renderer and discard software-rendering timings. If headless Chrome cannot use the GPU, run in a window in the machine's graphical session. If that also fails, decide on functional criteria and document the limitation.
4. In the second round, test the finalists in the Linux desktop shell. On a GitHub Windows runner, check build, installation, and image correctness only. Track the higher Windows minutes charged to private repositories (V3).
5. Verify functional criteria with captures: opening a plot by clicking a cell, drawing a cross-section, showing wet-dry boundaries, rendering local geometry without georeferencing, and operating without an external service (V18).
6. Record the decision and the outstanding Windows responsiveness measurement, pending access to a machine with a graphical Windows session.

### E5. Binary portability

| Field | Contents |
|---|---|
| Goal | Check whether a static binary maintains performance on another system |
| Proposed agent | Default team |
| Depends on | V |
| Files | Static binary decision in `docs/architecture/adr/` |
| Serves | `technical` |
| Evidence | Throughput of ordinary and static builds on the reference machine and in a container running another distribution, with and without a replacement allocator. Three passes |
| Cleanup | Labelled test containers and images |

1. Build a static binary for the vertical slice.
2. Measure throughput on the reference machine and in a labelled container running another distribution.
3. Decide how to build campaign and installer binaries.

### E6. Plotting library

| Field | Contents |
|---|---|
| Goal | Choose a plotting library for dense series synchronised with the map |
| Proposed agent | Default team, using the interactive R-D3 mockup ([R0 product](r0-produit.md)) |
| Depends on | R-D3 (interactive mockup), V |
| Files | Plotting library decision in `docs/architecture/adr/` |
| Serves | `technical` |
| Evidence | Page-measured plot and update times for each candidate using the vertical slice series, with two-way synchronisation verified by script |
| Cleanup | Standard |

1. Integrate each candidate into the interactive mockup and use the same series.
2. Measure plot rendering, hover interactions, and synchronisation with the map timeline.
3. Record the decision.

## 5. Evidence required at the R0 gate

Merge one architecture decision per trial with independent review recorded and measurements retained. If the trial is inconclusive at the deadline, use its default and record that decision. R-SYN applies decisions to the [D0](../d0.md), [D1](../d1.md), and [D2](../d2.md) plans.

## 6. Trial risks

| Risk | Mitigation |
|---|---|
| A trial exceeds two days | Apply its documented default |
| The visualisation benchmark uses software rendering | Record actual renderer, discard the measurement, and fall back to functional criteria |
| Windows responsiveness remains unmeasured | Document the limitation in the decision and retain it in the alpha's limitations |
| The CI trial consumes the minute allowance | Limit runs and ask the coordinator to report consumption |
| A trial prototype becomes permanent product code | Run outside the repository and destroy it during phase cleanup |

See sections 12 and 13 of the [R0 plan](r0.md) for phase cleanup and closeout.

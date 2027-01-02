# HydroFlow product reference

This document defines HydroFlow. It lists every feature, whether delivered or prospective, and records its status. It is the authoritative product reference. `README.md` explains the project's purpose and audience, `AGENTS.md` sets repository contribution rules, and the rest of `docs/` provides detail.

- **Location** `docs/PRODUCT.md`.
- **Last updated** 2 January 2027, after the move to [one calculation](architecture/adr/0016-one-calculation.md).
- **Product state** The local CLI, API and MCP run synthetic tests and [depth-averaged hydraulics](science/models/shallow-water-2d.md) with [restart](contracts/resume.md). The [2D checks](../validation/reports/gates/d1/evidence/README.md) cover analytical and regression cases. New studies use the [staggered scheme](science/models/staggered.md), which is experimental, with structures, fine zones, rivers at the sides and maximum maps. The Studio covers only part of this. Laboratory comparisons exist and some miss their limits. A qualified transient measurement comparison in the field remains outstanding. HydroFlow cannot be relied on to predict flooding.
- **Name** HydroFlow is a working name to verify before any external demonstration.

**Order of precedence.** This document takes precedence over the architecture decisions (`docs/architecture/adr/`), which take precedence over the phase plan (`docs/plans/`). Resolve any conflict in the lower-ranking document. The original design documents have been superseded and remain outside the repository.

**Purpose.** AI agents working on the project do not share memory. This file gives them a single reference for product decisions and controls scope. Development is limited to features listed here, under the rules in section 7.

## 1. Product at a glance

### 1.1. The promise

HydroFlow is a free-surface hydraulics simulation environment. Given terrain data, it calculates where water goes, how deep and fast it flows, and when it arrives. Users can prepare, run, inspect, and compare the same study through the interface, command line, API, or an AI agent and obtain the same results. Every result retains a record of its input data, assumptions, and supporting evidence.

HydroFlow brings a hydraulic study, several levels of detail, and a verifiable chain of evidence into one environment. The ambition in section 1.5 is to simulate a real valley at the resolution of the terrain data, on the user's own machine, at the speed of the best published codes.

### 1.2. Users and their questions

| User | Question | What they get | Areas |
|---|---|---|---|
| River hydraulics engineer | How do water levels and discharges change along a reach? | Depth and velocity maps, plots, and profiles | 4.1, 4.2, 4.6 |
| Design engineer | What changes when the terrain or flow conditions change? | Comparison of two variants, quantified differences, and assumptions | 4.7 |
| Campaign manager | How can I explore many variants within a compute budget? | A batch of runs, comparable results, runtime, and cost (under consideration) | 4.5 |
| Local-flow specialist | Which phenomena require more detail than the 2D model provides? | A local study, free surface, sections, and probes (under consideration) | 4.4 |
| Engineer working with an AI agent | How can I prepare, rerun, and document a study without repetitive work? | A study file, structured results, and an identical rerun | 4.8 to 4.11 |

[The six personas](design/personas.md) describe these users in more detail for mockups and usability tests.

### 1.3. Main workflow

This workflow is the product benchmark. Features that do not support it are `under consideration` or `excluded`.

1. Open a supplied example or create a study for an area.
2. Import terrain and inspect where the data came from and what gaps it has.
3. Set conditions and parameters, validate the study, and obtain a run estimate.
4. Start the run on your machine and track its progress.
5. Inspect the maps, time steps, plots, cross-section, and quality diagnostics.
6. Duplicate the study as a variant, compare the variants, and export.
7. Rerun the same study through the command line, API, or an agent and obtain the same results.

The usability target is to open an example, run it, read a plot, and compare two variants in under ten minutes without consulting a manual. This target still needs to be measured. CAP-3 in section 1.5 sets the target for a user's own terrain.

### 1.4. Product boundaries

- Inflows come from data or an external model. Rainfall-runoff forecasting is outside scope.
- HydroFlow supports offline studies. Real-time operation, safety decisions, and regulatory qualification are outside scope.
- The initial scope excludes general-purpose 3D CFD and feature parity with legacy software.
- Every reported value comes from a computation. Language models do not estimate results.
- HydroFlow runs on the user's machine or a server controlled by their organisation. An account-based online service is outside scope.

### 1.5. Product goals

This section sets the direction. Catalogue statuses govern what can enter development. The figures are targets to measure on named public cases and documented hardware at comparable accuracy. Review them at each phase gate.

**Overall goal.** An engineer, or an agent working under their direction, starts with a real valley and obtains a comparative study within an hour. It runs on their own machine at the resolution of the terrain data, and a third party can reproduce and verify every figure.

The priorities are the speed of the best published codes, evidence anyone can reproduce on their own machine, and minimal steps from terrain to comparison. The solver comes first. Visual effects must be supported by computations at the corresponding level of detail.

**Scientific ambition.** One mathematical model represents flow at both large and small scales with adaptive accuracy. The user selects an accuracy target in place of a 1D, 2D, or 3D model. The tool proposes, displays, and justifies areas for refinement, which the engineer approves or adjusts. It reports the estimated error and the domain where that estimate is reliable. After a shock such as a dam-break front, the product identifies where the error estimate cannot be guaranteed. R0 established the starting research tests. The first solver remains 2D, and the milestones below can proceed while preserving room for this approach.

**Waves.** The product should ultimately simulate all three types below, in order. Research can change the method while preserving the goal.

| Wave | Examples | Candidate method | When | Features |
|---|---|---|---|---|
| Long wave | Dam-break wave, flash flood, tsunami inundation | 2D model | First solver | F-2D-008 |
| Short wave | Swell, impulse wave in a reservoir, surge and undular bore in a channel | Multilayer non-hydrostatic model. The product simulates wave propagation. Generating the wave from a landslide requires a moving bed, currently out of scope | Milestone 3 | F-LOC-006, F-LOC-008 |
| Breaking or impact wave | Wave breaking, impact on a structure, and resulting forces | Local 3D model | Milestone 4, the most distant | F-LOC-007 |

**Measurable objectives**

| ID | Objective | Target | Measure |
|---|---|---|---|
| CAP-1 | Speed and scale | Ten million cells and a 24-hour flood in under 15 minutes on a single-GPU workstation. One million cells in under an hour on a laptop without a GPU. One hundred million cells overnight on a single machine | Versioned benchmark report |
| CAP-2 | Demonstrated accuracy | Pass every applicable case in the selected public benchmarks against thresholds set in advance, including at least two real cases with measurements. The user can rerun all validation in one command | Validation matrix with failures retained |
| CAP-3 | From terrain to results | From drawing an area on the map to comparing two variants in under 30 minutes, with under 10 minutes of hands-on work and no manual | Timed workflow on the reference machine |
| CAP-4 | Multiple scales | Within one study, refine a local area to at least four times the resolution using the overall run as input, with a transfer balance. Compare a local study with published laboratory measurements. This is the first step towards the adaptive-accuracy model | Transfer balance and quantified error |
| CAP-5 | Agent-led study | Given an area, conditions, and a question, prepare, run, and compare at least twenty variants, and produce a summary that links every figure to a run record | Third-party rerun and verification of the source of every figure |
| CAP-6 | User-selected accuracy | The user sets an accuracy target. The tool proposes where to refine at large and small scales, the engineer approves, and the run reports estimated error and its domain of reliability. For [A12 before shock formation](science/precision-adaptable.md#4-proposed-cap-6-experiment-for-the-future-2d-solver), target an estimate between half and twice the true mean absolute depth error for both grid pairs in every direction, zero false acceptances with the doubled estimate and at least one decision. This research target gives no guarantee at a front | Compare estimated and actual error on cases with known solutions, treating smooth and shock-containing flows separately |

A research code published a benchmark of ten million cells in fifteen minutes on a GPU in late 2026. CAP-1 targets parity with that benchmark. The other thresholds, covering laptop performance, one hundred million cells, fourfold refinement, twenty variants, and thirty minutes, are proposals to confirm or revise with measurements on the first solver, then in the GPU trial.

**Milestones.** After the first demonstrator (D2), milestones follow this order of user value.

| Milestone | User experience | Objectives |
|---|---|---|
| First demonstrator | A verified, reproducible study on real terrain that includes a long wave (dam break) | Part of CAP-2, CAP-3 on an example |
| 1. A valley at metre resolution | A run ten times larger in a few minutes on the user's terrain, with their structures and terrain modifications, compared with measurements | CAP-1, CAP-2, CAP-3 |
| 2. A hundred variants overnight | An agent-led study, a campaign read as a whole, and a summary linked to its runs | CAP-5 |
| 3. Verified local refinement | A finer area in the same study, followed by a local study checked against laboratory measurements, including short-wave propagation (swell, impulse wave, or surge) | CAP-4, CAP-6 depending on the feasibility study |
| 4. A wave hitting a structure | Local 3D runs for a breaking wave or a wave hitting a structure, a spillway, and flow under a gate, compared with measurements. The most distant milestone starts with a bounded trial and displays its research status until supported by evidence | Numerical targets wait until milestone 3 is reached |

The five product principles and scope boundaries apply to every goal. At each phase gate, use the goals to decide which features move from `under consideration` to `planned`. An idea that serves neither a CAP objective nor the main workflow remains `under consideration` or is excluded.

## 2. Product principles

Every feature must meet these five requirements.

1. **One engine and one study file.** The interface, CLI, API, and MCP call the same engine under the same contract. The same study gives the same results everywhere.
2. **Every figure comes from computation.** An AI agent can prepare, run, and inspect a study. The engine produces all hydraulic results.
3. **Every result records its provenance and evidence.** Input data, assumptions, engine version, validation cases, and limitations accompany the result. Partial or invalid results are always identified as such.
4. **The engineer retains control.** The tool identifies prefilled values and presents defaults with a rationale and a way to edit them. It discloses every data correction and change in physics. Accuracy is adapted at the engineer's request, based on a proposal they have reviewed and approved.
5. **The engine is independent and runs locally.** Runs require no third-party hydraulics software, account, or external service.

## 3. Reading the catalogue

A feature is a capability that a user can identify in the interface, CLI, API, or MCP. Code organisation, tooling, checks, and internal performance are classed as `technical` and have no catalogue row.

| Column | Contents |
|---|---|
| Identifier | `F-<AREA>-<number>`, permanent and never reused, even after exclusion |
| Feature | One line from the user's perspective |
| Status | One of the five values below |
| Phase | Phase of first delivery. The row specifies any surface that arrives later |
| Surfaces | Interface, CLI, API, MCP |
| Evidence | Before delivery, the evidence required. At delivery, a link to the test or report |
| Details | Location of further detail, relative to the repository root. Link the path once the file exists |

| Status | Meaning |
|---|---|
| `delivered` | Usable on the listed surfaces, with cited evidence |
| `in progress` | An open work item in the phase plan is implementing it |
| `planned` | Committed scope. It currently extends through the first demonstrator (D2), then covers the current and next phases |
| `under consideration` | A candidate described in one short line without further detail. Development is not authorised |
| `excluded` | Declined, with the reason in section 5. Only the project owner can exclude or reopen a row |

The catalogue records each surface at its first delivery. Follow the [progress tracker](plans/etat.md) for active work and submitted changes.

| Phase | Product outcome |
|---|---|
| S0 | Repository foundations, including top-level files and checks. No features |
| R0 | Consolidation of science, data, technical trials, and mockups. No features |
| D0 | Study file, run record, CLI, local API, and local MCP, using a dummy case |
| D1 | 2D solver with evidence for each case |
| D2 | Studio and first study on real terrain, forming the first demonstrator |
| C1 | Simulation campaigns, locally and then on a cluster |
| D3 | Local refinement trial, 1D model and nesting |
| D4a | Local non-hydrostatic model |
| D4b | Bounded 3D CFD research trial |
| D5 | Scaling |
| D6 | Integrated alpha release |

The [current plan](plans/README.md) sets the order of work. The phases above describe where a capability belongs and carry no schedule. The value `unscheduled` marks a capability with no assigned phase. The value `none` accompanies the `excluded` status.

## 4. Feature catalogue

### 4.1. Projects and data

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-PRJ-001 | Describe a study in one readable file containing the terrain, assumptions, conditions, and run options, shared across every surface. | delivered | D0 | CLI, API, MCP | [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Study and run contracts](contracts/README.md) |
| F-PRJ-002 | Validate a study before running it to identify missing parameters, unit issues, and inconsistencies, with a message explaining what to correct (dedicated screen in D2). | delivered | D0 | Interface, CLI, API, MCP | [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Shared operations](architecture/execution.md) |
| F-PRJ-003 | Open ready-to-run examples, including a synthetic case that requires no online service and a case based on public data. | delivered | D2 | Interface, CLI | [Two measured studies](../validation/reports/gates/d2/examples/README.md). Replay passed. Gorge timing target missed | [Worked examples](guides/examples/local-studies.md) |
| F-PRJ-004 | Import terrain from an elevation file with its coordinate reference system and vertical datum. | delivered | D2 | Interface, CLI, API, MCP | [Reproducible CLI, HTTP and MCP imports](../validation/reports/gates/d2/terrain/README.md) and [Studio preparation](../validation/reports/gates/d2/preparation/README.md) | `docs/data/sources.md` |
| F-PRJ-005 | Retrieve terrain for an area from an initial French public source, with a local cache. | delivered | D2 | Interface, CLI | [Verified IGN download, licence and offline reuse](../validation/reports/gates/d2/terrain-cache/README.md) and [Studio preparation](../validation/reports/gates/d2/preparation/README.md) | [Terrain sources](data/sources.md) |
| F-PRJ-006 | Supply riverbed bathymetry or declare a bed assumption that stays visible in the interface and results. | delivered | D2 | Interface, CLI | [Declared bed and verified archive replay](../validation/reports/gates/d2/terrain-cache/README.md) and [Studio preparation](../validation/reports/gates/d2/preparation/README.md) | [Terrain metadata](contracts/terrain.md) |
| F-PRJ-007 | Inspect data provenance and quality, including source, licence, date, hash, transformations, gaps, and no-data areas. | delivered | D2 | Interface, CLI, API, MCP | [Source records and gap report](../validation/reports/gates/d2/terrain/README.md) and [Studio preparation](../validation/reports/gates/d2/preparation/README.md) | `docs/data/sources.md` |
| F-PRJ-008 | Outline the simulation area and place probes and sections on the map or in the study file. | delivered | D2 | Interface, CLI | [Named probe and section checks](../crates/hydroflow-server/tests/study_parity.py) and [Studio preparation](../validation/reports/gates/d2/preparation/README.md) | [Contract](contracts/study-geometry.md) |
| F-PRJ-009 | Duplicate a study as a variant and change its parameters while preserving the original. | delivered | D2 | Interface, CLI, API, MCP | [Studio and CLI comparison](../validation/reports/gates/d2/comparison/README.md) | [Compare two variants](guides/run-list.md#compare-two-variants) |
| F-PRJ-010 | Use the public river network to trace a reach. | planned | D3 | Interface, CLI |  |  |
| F-PRJ-011 | Retrieve public discharge and water level measurements from a station to set boundary conditions and check the simulation. | under consideration | D5 | Interface, CLI |  |  |
| F-PRJ-012 | Automatically adjust data or parameters to match an observation. | excluded | none |  |  | Section 5 |
| F-PRJ-013 | Modify a variant's terrain with documented geometry for a levee, fill, cut, or breach, while preserving the original terrain. | under consideration | D5 | Interface, CLI |  |  |
| F-PRJ-014 | Calibrate a parameter against measurements on request, with a preview to accept or reject and separate cases for calibration and verification. | under consideration | unscheduled | Interface, CLI |  |  |
| F-PRJ-015 | Use additional public sources for land cover and terrain outside France. | under consideration | unscheduled | Interface, CLI |  |  |
| F-PRJ-016 | Prepare a study from imported terrain by answering questions. Everything missing is listed and nothing is filled in. | in progress | D2 | Interface, CLI, API, MCP | [Draft through CLI, HTTP and MCP](../crates/hydroflow-server/tests/terrain_parity.py), [logic of the screen](../front/src/draft.test.ts) | [Draft](contracts/mcp.md#from-terrain-to-a-study), [Studio](guides/first-study.md#5-use-your-own-place). One river |

### 4.2. 2D model

The 2D model simulates water over terrain assuming hydrostatic pressure. Vertical variations are unresolved. Three schemes run today. HydroFlow [moves to one](architecture/adr/0016-one-calculation.md), the staggered scheme (F-2D-009). The two others stay for earlier studies until the conditions of that decision are met. The model comes with published limitations (F-QUA-004).

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-2D-001 | Simulate water depth and depth-averaged velocity over time, including wetting and drying (interface in D2). | delivered | D1 | Interface, CLI, API, MCP | [Steady, wetting, conservation and convergence checks](../validation/reports/gates/d1/threads/standard.json) and [hydraulic parity](../validation/reports/gates/d1/interfaces/logiciel.md#hydraulic-parity) | [Guide](science/models/shallow-water-2d.md) |
| F-2D-002 | Set the initial state and inlet and outlet boundary conditions, with prescribed discharge or level that can be constant or time-varying (interface in D2). | delivered | D1 | Interface, CLI, API, MCP | [Prescribed, free and periodic boundary experiments](../validation/reports/gates/d1/boundaries/README.md) | [Guide](contracts/resume.md) |
| F-2D-003 | Set bed friction by zone, with a visible default and its source (interface in D2). | delivered | D1 | Interface, CLI, API, MCP | [Manning verification](../validation/reports/gates/d1/friction/README.md) and [steep thin-sheet results](../validation/reports/gates/d1/boundaries/rapide.json) | [Guide](contracts/hydraulic-study.md#manning-roughness) |
| F-2D-004 | Request higher accuracy using a second-order scheme. Kept for earlier studies and comparison, with no new features. | delivered | D1 | CLI, API, MCP | [Restart and worker checks](../crates/hydroflow-app/tests/restart/scheme.rs) | [Model sheet](science/models/second-order.md), experimental |
| F-2D-005 | Represent dykes, weirs, gates, and bridges using hydraulic laws. | in progress | D5 | Interface, CLI, API, MCP | [Trials of the openings](../crates/hydroflow-engine/tests/openings.rs) | [Contract](contracts/hydraulic-study.md#structures). Written in the study file, experimental. Cannot be used with fine zones. Studio screen pending |
| F-2D-006 | Run a finer local area in the same study, in zones the engineer draws, with a balance of water over the whole. | in progress | D3 | Interface, CLI, API, MCP | [Study checks](../crates/hydroflow-model/tests/study/refinement.rs) | [Contract](contracts/fine-zones.md). Written in the study file, experimental. Cannot be used with structures. Studio screen pending |
| F-2D-007 | Use an unstructured or adaptive mesh. | under consideration | unscheduled | Interface, CLI |  |  |
| F-2D-008 | Simulate a long wave from a dam break, flash flood, or tsunami inundation, including its front, arrival time, and peak depth (interface in D2). | under consideration | D1 | Interface, CLI, API, MCP | Wet-bed and dry-bed dam-break cases pass. [Transient evidence still missing](../validation/reports/gates/d1/evidence/scope.md). Retain a qualified comparison regardless of outcome | `docs/science/models/` |
| F-2D-009 | Use one calculation for every new study, the staggered scheme, with its limits shown before and after a run. | in progress | D2 | Interface, CLI, API, MCP | [Acceptance trials](../crates/hydroflow-engine/tests/base.rs) | [Model sheet](science/models/staggered.md), experimental. The Studio examples still use first order |
| F-2D-010 | Record the greatest depth, level and speed, the first arrival and the duration in each cell. Read them at a place or export them as maps. | in progress | D2 | Interface, CLI | [Map and reading checks](../crates/hydroflow-cli/tests/study_tools/hazard.rs) | [Contract](contracts/hazard.md). Every surface can record them. Only the CLI reads and exports them. Studio display is F-STU-013 |

### 4.3. 1D model and nesting

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-1D-001 | Calculate water levels and discharges along a reach defined by cross-sections. | planned | D3 | Interface, CLI, API, MCP |  |  |
| F-1D-002 | Nest a 1D reach and a 2D area in one direction. One run supplies the other's boundary conditions, with a check of the interface's validity and a transfer balance. | planned | D3 | Interface, CLI, API, MCP |  |  |
| F-1D-003 | Simulate a network of reaches with confluences. | under consideration | unscheduled | Interface, CLI |  |  |
| F-1D-004 | Couple two models in both directions, with exchanges at every time step. | excluded | none |  |  | Section 5 |
| F-1D-005 | Let the tool change the model or physics without the engineer's knowledge. | excluded | none |  |  | Section 5 |

### 4.4. Local models

The multilayer model extends 2D to short waves (D4a). Local 3D covers breaking waves and waves that hit structures, starting with a bounded research trial (D4b). Both efforts wait until the 2D model passes its required checks.

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-LOC-001 | Study a local flow with non-hydrostatic pressure using a multilayer model, such as a broad-crested weir, undular hydraulic jump, or moderately curved flow. | under consideration | D4a | Interface, CLI, API, MCP |  |  |
| F-LOC-002 | Prepare and view a non-georeferenced local study of laboratory geometry in a basic 3D scene, with free surface, sections, and probes. | under consideration | D4a | Interface |  |  |
| F-LOC-003 | Drive a local study with results from a 2D run through one-way transfer. | under consideration | D4a | Interface, CLI |  |  |
| F-LOC-004 | Run a bounded case in full 3D, such as a jet, detached nappe, or flow under a gate, with every result marked as research. | under consideration | D4b | CLI |  |  |
| F-LOC-005 | Offer general-purpose 3D CFD at feature parity with industrial suites. | excluded | none |  |  | Section 5 |
| F-LOC-006 | Simulate short-wave propagation beyond the capabilities of the 2D model, such as swell or an impulse wave in a reservoir. The wave is prescribed initially. Landslide generation is outside scope (section 5). | under consideration | D4a | Interface, CLI, API, MCP |  |  |
| F-LOC-007 | Simulate a breaking wave or a wave hitting a structure in local 3D and compute the forces on the structure. | under consideration | D4b | CLI |  |  |
| F-LOC-008 | Simulate a surge or undular bore in a channel. | under consideration | D4a | Interface, CLI, API, MCP |  |  |

### 4.5. Runs and campaigns

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-EXE-001 | Start a run on your machine, track its actual progress and warnings, and retrieve your run list (interface in D2). | delivered | D0 | Interface, CLI, API, MCP | [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Shared operations](architecture/execution.md) |
| F-EXE-002 | Cancel an active run. Every run has an unambiguous state: queued, running, completed, failed, cancelled, or interrupted (interface in D2). | delivered | D0 | Interface, CLI, API, MCP | [Process and signal tests](../crates/hydroflow-app/tests/lifecycle.rs) and [CLI cancellation](../crates/hydroflow-cli/tests/workflow.rs) | [Shared operations](architecture/execution.md) |
| F-EXE-003 | Resume an interrupted run from its latest checkpoint. | delivered | D1 | CLI, API, MCP | [Interrupted and uninterrupted fields](../validation/reports/gates/d1/restart/README.md) | [Guide](contracts/resume.md) |
| F-EXE-004 | Set compute resources for a run, including core count and maximum runtime (interface in D2). | delivered | D1 | Interface, CLI, API, MCP | [Worker scaling](../validation/reports/gates/d1/threads/README.md), [deadline replay](../validation/reports/gates/d1/restart/README.md) and [interface parity](../validation/reports/gates/d1/interfaces/logiciel.md#hydraulic-parity) | [Guide](contracts/resume.md) |
| F-EXE-005 | Before running, estimate the number of cells and time steps, runtime, memory usage, and result size. | delivered | D2 | Interface, CLI, API, MCP | [Workload scenarios and measured run](../crates/hydroflow-server/tests/study_parity.py) and [Studio preparation](../validation/reports/gates/d2/preparation/README.md), [Two measured studies](../validation/reports/gates/d2/examples/README.md) | [Contract](contracts/study-estimate.md) |
| F-EXE-006 | Run a campaign of independent simulations on your machine and retrieve comparable results with runtime and cost for each run. | delivered | C1 | CLI, API, MCP | [CLI, HTTP and MCP](../validation/reports/gates/c1/evidence/README.md) | [Campaign guide](guides/campaigns.md) |
| F-EXE-007 | Submit a campaign to a cluster using a batch generated by the CLI for the site's scheduler, then monitor, cancel, collect, and verify runs. | delivered | C1 | CLI | [Local Slurm array, cancellation and replay](../validation/reports/gates/c1/evidence/README.md). Real cluster trial not run | [Batch and scheduler contract](contracts/slurm-batch.md) |
| F-EXE-008 | Choose the execution target from the Studio: local machine, server, or cluster. | under consideration | unscheduled | Interface |  |  |
| F-EXE-009 | Accelerate runs on a GPU at comparable accuracy, up to a whole valley at the resolution of the terrain data. | under consideration | D5 | CLI, API. Interface deferred under F-EXE-008 | [CPU agreement and solver timing](../validation/reports/gates/d5/driver.md), [target selection](guides/cuda.md), [product comparison](../validation/reports/gates/d5/observation.md). Whole-valley acceleration remains open | [Scaling plan](plans/archive/d5.md) |
| F-EXE-010 | Distribute a single large run across nodes if a real case exceeds one node's capacity. | under consideration | D5 | CLI |  |  |
| F-EXE-011 | Provide a dedicated HydroFlow scheduler. | excluded | none |  |  | Section 5 |
| F-EXE-012 | Inspect a campaign as a whole through envelopes, inundation frequency, and sensitivity to parameters. | under consideration | C1 | Interface, CLI, MCP |  |  |
| F-EXE-013 | Resume an interrupted run from the Studio. | under consideration | D2 | Interface |  |  |

### 4.6. Studio and visualisation

The Studio is HydroFlow's single interface. Its design combines the Relief terrain view with the Instrument approach to study controls and results. Plan opens first. A persistent manual control lets users choose Plan or Relief at any time while keeping the same run and readings. Section 6 records the rendering, UI framework and plotting choices and their verification conditions.

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-STU-001 | From the home screen, open an existing study, choose an example, or create a study. | delivered | D2 | Interface | [Studio evidence](../validation/reports/gates/d2/studio/README.md) | [Studio guide](guides/run-list.md) |
| F-STU-002 | Work in one Studio with a central view, study tree, properties and diagnostics panel, and results panel with a timeline. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-003 | See and edit every default and read its rationale. Advanced settings remain accessible in collapsible sections. | delivered | D2 | Interface | [Studio preparation](../validation/reports/gates/d2/preparation/README.md) | [Prepare a study](guides/run-list.md#prepare-and-launch-a-calculation) |
| F-STU-004 | Read water depth, velocity, and inundation extent on the map with units, a legend, and an accessible colour palette. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) and [Two measured studies](../validation/reports/gates/d2/examples/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-005 | Scrub through time with a slider and animate the results. Label any display interpolation. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-006 | Read plots synchronised with the map and timeline, showing depth and velocity at a point or discharge through a section. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-007 | Draw a cross-section and a longitudinal profile. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-008 | Switch manually between a lightweight Plan view and Relief at any time. Open in Plan. Keep the same run, time, variables and probes. Label the physics separately from the terrain view. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-009 | Display a map of peak depth and velocity over the run. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-STU-010 | Display a basemap from an external service that can be turned off in one action. | delivered | D2 | Interface | [Studio evidence](../validation/reports/gates/d2/studio/README.md) | [Studio guide](guides/run-list.md) |
| F-STU-011 | Render photorealistic water. | excluded | none |  |  | Section 5 |
| F-STU-012 | Display velocity vectors and find a place by name. | under consideration | D2 | Interface |  |  |
| F-STU-013 | Show water arrival time and inundation duration on the map. | under consideration | D2 | Interface |  |  |
| F-STU-014 | Find the CLI command that reproduces the current action in the Studio. | under consideration | D2 | Interface |  |  |
| F-STU-015 | Use Studio in French or English and change the language at any time without losing an entry. Sentences without a translation stay in English. | in progress | D2 | Interface | [Language checks](../front/src/lang.test.ts) | [Studio contract](contracts/studio.md#languages) |

### 4.7. Comparison and export

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-CMP-001 | Compare two runs and get quantified differences for variables they share. | delivered | D0 | CLI, API, MCP | [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Shared operations](architecture/execution.md) |
| F-CMP-002 | Compare two variants in the Studio side by side or as overlays, with a shared timeline, difference map and plots, and a table of differing assumptions. | delivered | D2 | Interface | [Studio and CLI comparison](../validation/reports/gates/d2/comparison/README.md) | [Compare two variants](guides/run-list.md#compare-two-variants) |
| F-CMP-003 | Export series and plots as CSV tables. | delivered | D2 | Interface, CLI, API, MCP | [Studio and CLI comparison](../validation/reports/gates/d2/comparison/README.md) and [reader checks](../validation/reports/logiciel.md) | [Export guide](guides/run-list.md#export-a-run) |
| F-CMP-004 | Export computed fields in an open format readable by common scientific and mapping tools. | delivered | D2 | Interface, CLI, API | [Studio and CLI comparison](../validation/reports/gates/d2/comparison/README.md) and [reader checks](../validation/reports/logiciel.md) | [Export guide](guides/run-list.md#export-a-run) |
| F-CMP-005 | Export the complete study, including the study file, data references, and manifest, for reruns elsewhere. | delivered | D2 | Interface, CLI, API | [Studio and CLI comparison](../validation/reports/gates/d2/comparison/README.md) and [reader checks](../validation/reports/logiciel.md) | [Export guide](guides/run-list.md#export-a-run) |
| F-CMP-006 | Produce a reproducible study summary with assumptions, key results, provenance, and limits, where every figure links to its run record. | in progress | D6 | Interface, CLI, MCP | [CLI and MCP replay](../validation/reports/gates/d6/summary.md) | [Summary contract](contracts/study-summary.md). Studio pending |
| F-CMP-007 | Overlay measurements on simulated results. | under consideration | D5 | Interface |  |  |
| F-CMP-008 | Offer additional export formats before a user requests them. | excluded | none |  |  | Section 5 |
| F-CMP-009 | Share a study with its results so a third party can inspect it without rerunning or editing it. | under consideration | unscheduled | Interface, CLI |  |  |

### 4.8. Command line (CLI)

The other areas list capabilities available through the CLI in the Surfaces column. This table covers capabilities specific to the command line. The same convention applies to the API and MCP.

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-CLI-001 | Complete the main workflow without a server or interface: validate, run, inspect, and compare, with estimation and export added in D2. | delivered | D0 | CLI | [Command and exit code tests](../crates/hydroflow-cli/tests/workflow.rs) | [CLI guide](guides/cli.md) |
| F-CLI-002 | Use the CLI in scripts, with machine-readable standard output, separate logs, documented exit codes, and no prompts. | delivered | D0 | CLI | [Command and exit code tests](../crates/hydroflow-cli/tests/workflow.rs) | [CLI guide](guides/cli.md) |
| F-CLI-003 | Rerun a study prepared in the interface and reproduce it exactly from the CLI. | delivered | D2 | CLI | [Studio to CLI replay](../validation/reports/logiciel.md) and [Two measured studies](../validation/reports/gates/d2/examples/README.md) | [Worked examples](guides/examples/local-studies.md) |

### 4.9. API

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-API-001 | Control the engine through a documented, versioned local HTTP API that shares the CLI's operations to validate, estimate, copy, run, follow, resume, compare, read maxima at a place and export series, fields and studies. Maps of maxima, tables of fine cells and cluster batches are CLI only. | delivered | D0 | API | [HTTP tests](../crates/hydroflow-server/tests/http.rs) and [schema check](../crates/hydroflow-server/src/openapi.rs) | [Local API](contracts/http.md) |
| F-API-002 | Track a run through progress events, without polling. | delivered | D0 | API | [HTTP tests](../crates/hydroflow-server/tests/http.rs) and [schema check](../crates/hydroflow-server/src/openapi.rs) | [Local API](contracts/http.md) |
| F-API-003 | Retrieve large results separately as binary data by reference and hash. | delivered | D0 | API | [HTTP tests](../crates/hydroflow-server/tests/http.rs) and [schema check](../crates/hydroflow-server/src/openapi.rs) | [Local API](contracts/http.md) |

### 4.10. MCP (AI agents)

AI agents use HydroFlow through MCP, which shares the checks of the CLI and API and the operations to prepare, validate, estimate, copy, run, follow, resume, compare and read maxima at a place. It exports series only, as a reference to a file that HTTP serves. All of HydroFlow is usable without an agent.

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-MCP-001 | Delegate the main workflow to an agent through a local MCP server. Validate, run, monitor, inspect, and compare with any MCP client, independently of the AI provider. | delivered | D0 | MCP | [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Local agent tools](contracts/mcp.md) |
| F-MCP-002 | Start a long run without blocking the agent. Return an ID immediately, allow status queries, and prevent duplicate runs. | delivered | D0 | MCP | [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Local agent tools](contracts/mcp.md) |
| F-MCP-003 | Let an agent discover available models, their limitations, and reference cases. | delivered | D1 | MCP | [Document identity on all three interfaces](../validation/reports/gates/d1/interfaces/logiciel.md#model-and-document-discovery) | [Guide](contracts/mcp.md) |
| F-MCP-004 | Keep responses bounded to summaries, probe series, and file references. Exclude full fields from the conversation. | delivered | D2 | MCP | [Paired Studio and agent runs](../validation/reports/gates/d2/agent/README.md) and [response limits](../crates/hydroflow-mcp/src/limits.rs) | [MCP contract](contracts/mcp.md) |
| F-MCP-005 | Inspect the execution plan, requested resources, and altered assumptions before any costly run or persistent change. Drafts and saved studies are exempt: they are local files that can be undone. Launching a study keeps its review. | delivered | D2 | MCP | [Paired Studio and agent runs](../validation/reports/gates/d2/agent/README.md) and [response limits](../crates/hydroflow-mcp/src/limits.rs) | [MCP contract](contracts/mcp.md) |
| F-MCP-006 | Use MCP remotely with authentication and study-level permissions. | under consideration | unscheduled | MCP |  |  |
| F-MCP-007 | Retrieve a log of an agent's actions on a study. | in progress | D6 | MCP, Interface | [Replay](../validation/reports/gates/d6/activity.md) | [Local activity](contracts/study-activity.md). Studio pending |
| F-MCP-008 | Give an agent unrestricted access to the filesystem, secrets, or a terminal. | excluded | none |  |  | Section 5 |

### 4.11. Traceability and quality

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-QUA-001 | Retrieve an immutable, self-contained record for each run, with the exact study, engine version, data hashes, options, resources used, warnings, and final state. | delivered | D0 | CLI, API, MCP | [Copied archive replay](../validation/reports/gates/d0/logiciel.md), [CLI](../crates/hydroflow-cli/tests/workflow.rs), [API](../crates/hydroflow-server/tests/http.rs) and [MCP](../validation/reports/gates/d0/mcp/trace.json) | [Study and run contracts](contracts/README.md) |
| F-QUA-002 | Rerun a study and obtain identical results through the CLI and API (D0) and at any core count (D1). Differences between CPU and GPU stay within a declared tolerance. | delivered | D0 | CLI, API, MCP | [CLI/API parity and archive replay](../validation/reports/gates/d0/logiciel.md) and [MCP equivalence](../validation/reports/gates/d0/mcp/trace.json). [Worker identity](../validation/reports/gates/d1/threads/README.md) at the engine. [Hydraulic parity](../validation/reports/gates/d1/interfaces/logiciel.md#hydraulic-parity) on one machine. [GPU agreement](../validation/reports/gates/d5/driver.md) and [product controls](../validation/reports/gates/d5/execution.md) cover the tested binary64 configuration | [Software checks](testing.md#software-verification) |
| F-QUA-003 | Read run diagnostics for volume balance, preservation of depth positivity, time steps, and explained warnings (interface in D2). | delivered | D1 | Interface, CLI, API, MCP | [Volume and restart diagnostics](../validation/reports/gates/d1/restart/README.md) and [warning checks](../validation/reports/gates/d1/boundaries/README.md) | [Guide](contracts/diagnostics.md) |
| F-QUA-004 | Read each model sheet for equations, assumptions, domain of validity, and known limitations (interface in D2). | delivered | D1 | Interface, CLI, MCP | [Independent verification](../validation/reports/gates/d1/evidence/README.md) and [limitations](science/limits.md) | [Model sheet](science/models/shallow-water-2d.md) |
| F-QUA-005 | Inspect the validation matrix and report for what each case demonstrates, whether it passed, retained failures, and how verification was performed (interface in D2). | delivered | D1 | Interface, CLI, MCP | [Extended report](../validation/reports/gates/d1/evidence/etendu.json) and [agent checks](../validation/reports/gates/d1/evidence/README.md) | [Validation matrix](science/validation.md) |
| F-QUA-006 | Identify partial, unconverged, or failed results on every surface, with clear labels and a distinct presentation from valid results. | delivered | D2 | Interface, CLI, API, MCP | [Adapter checks](../crates/hydroflow-server/tests/study_parity.py), [preparation](../validation/reports/gates/d2/preparation/README.md) and [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-QUA-007 | See in the Studio what has been validated and what falls outside the domain of validity, and distinguish measurements, computations, and assumptions. | delivered | D2 | Interface | [Archive and browser checks](../validation/reports/gates/d2/readings/README.md) | [Reading guide](guides/run-list.md) |
| F-QUA-008 | Rerun the full validation in one command and obtain a matrix of passed and failed cases on your own machine. | under consideration | D1 | CLI |  |  |
| F-QUA-009 | Inspect a run record in the Studio, including the exact study, engine version, hashes, options, and resources. | under consideration | D2 | Interface |  |  |

### 4.12. Distribution and access

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-DIS-001 | Use the Studio in a browser, served by the engine on your own machine, without an account and with remote network access disabled by default. | in progress | D2 | Interface | [Studio evidence](../validation/reports/gates/d2/studio/README.md) | [Studio guide](guides/run-list.md) |
| F-DIS-002 | Work without external services once the data is available. Third parties receive geometry, measurements, or coordinates only with explicit consent. | delivered | D2 | Interface, CLI | [Consent checks](../validation/reports/gates/d2/studio/README.md) and [Two measured studies](../validation/reports/gates/d2/examples/README.md) | [Studio guide](guides/run-list.md) |
| F-DIS-003 | Install a desktop application on Linux or Windows, without an account or container, with the same Studio and engine. | in progress | D6 | Interface |  |  |
| F-DIS-004 | Obtain an installable, reproducible alpha release with its validation report and limitations. | in progress | D6 | Interface, CLI, API, MCP |  |  |
| F-DIS-005 | Share a server within an organisation, with authentication, private studies, and quotas. | under consideration | unscheduled | Interface, API |  |  |
| F-DIS-006 | Launch a public online service with registration, billing, or a marketplace. | excluded | none |  |  | Section 5 |
| F-DIS-007 | Collaborate simultaneously on the same study. | excluded | none |  |  | Section 5 |

### 4.13. Adaptive-accuracy model

Start the [unified physics workstream](plans/adaptive-physics.md) during D2, alongside areas 4.2 to 4.4. Test information loss, vertical resolution and a wave travelling both ways across a fixed patch before committing to a common GPU layout. Target a first bounded application in D4a only if the evidence supports it. Use the hydrostatic 2D result as the reference limit for a [multilayer candidate](science/precision-adaptable.md). Check conservation, shear, pressure and wave reflection before using local enrichment. A view change never changes the physics. Product support for adaptive accuracy still requires evidence.

| Identifier | Feature | Status | Phase | Surfaces | Evidence | Details |
|---|---|---|---|---|---|---|
| F-ADP-001 | Choose an accuracy target for a single model that represents flow at both large and small scales. The tool proposes, displays, and justifies refinement areas, the engineer approves or adjusts them, and the estimated error is displayed with its domain of reliability. | under consideration | D4a | Interface, CLI, API, MCP |  |  |

## 5. Out of scope

These exclusions were recorded on 29 December 2026 so agents can refer to them without reopening them. Only the project owner may reverse an exclusion, by changing the row and its date.

### 5.1. Excluded catalogue entries

| Exclusion | Feature | Rationale |
|---|---|---|
| Automatic adjustment of data or parameters | F-PRJ-012 | The engineer retains control under principle 4. Silent calibration compromises the evidence. A documented manual correction is permitted. |
| Two-way coupling | F-1D-004 | One-way nesting needs evidence first. Conservation and stability at the interface are a separate research topic. |
| Changing the model or physics without the engineer's knowledge | F-1D-005 | Unqualified physics and automatic refinement are excluded. The intended approach lets the engineer select an accuracy target, then approve or adjust the refinement areas the tool proposes, displays, and justifies (F-ADP-001). |
| General-purpose 3D CFD | F-LOC-005 | Work of this scale would consume the project. A bounded research case is under consideration (F-LOC-004). |
| Dedicated HydroFlow scheduler | F-EXE-011 | Computing centre schedulers already provide this capability. |
| Photorealistic water | F-STU-011 | The water rendering must reflect the level of detail actually computed. |
| Additional export formats | F-CMP-008 | The first release uses a small set of tested formats. Every additional format requires maintenance. |
| Unrestricted system access for agents | F-MCP-008 | For security, agents act through tools with authorised parameters on a study-by-study basis. |
| Public online service | F-DIS-006 | There is no confirmed need. The product runs on the user's machine or their organisation's server. |
| Simultaneous collaboration | F-DIS-007 | There is no confirmed need. Reopen only on request from actual users. |

### 5.2. Topics outside the product

| Topic | Rationale |
|---|---|
| Rainfall-runoff forecasting | The product simulates water movement. Inflows come from data or an external model. |
| Pressurised networks and water hammer | These require different physics from free-surface flow. |
| Groundwater flow | This requires different physics. |
| Sediment transport and bed evolution | These add physics that would require their own evidence. |
| Moving beds during a run, including wave generation by a landslide | The bed remains fixed during a run. An impulse wave is prescribed as an initial condition (F-LOC-006). |
| Water quality and chemistry | These add physics that would require their own evidence. |
| Cavitation, aerodynamics, and advanced fluid–structure interaction | The initial domain is incompressible liquid water with a free surface. |
| Real-time operation, safety decisions, and regulatory qualification | The product supports offline studies and lacks validation for these uses. |
| Results estimated by a language model | See principle 2. |
| Dependency on a third-party hydraulic engine for runs | See principle 5. Third-party codes serve only as benchmarks. |
| Feature parity with legacy software | The goal is a complete workflow backed by evidence. |

## 6. Open questions

The [R0 closeout](plans/archive/r0.md#13-closeout) records planning choices, evidence and exceptions. While a question is open, the associated rows specify the required capability and leave the implementation open. Decisions that commit the company externally (Q11) belong to the project owner.

| ID | Question | Features | When |
|---|---|---|---|
| Q1 | Combine Instrument and Relief. Plan opens first. The engineer selects either view manually. Keep probe applicability visible and withhold unsupported differences. | F-STU-008 and the related Studio rows | Project owner decision for [D2-5 and D2-7](plans/d2.md#5-work-items) |
| Q2 | Use a fictional dam-break wave for the public-data study. Keep the offline tutorial synthetic. | F-PRJ-003, F-PRJ-005 | [Demonstrator](architecture/adr/0012-demonstrator.md) |
| Q3 | Use present-day Reyran terrain unchanged. Test a lowered bed, varied roughness, the A8 crossing and sea level. Quimperlé is a conditional fallback. | F-PRJ-003, F-PRJ-006 | [Site assessment](data/sites.md), recheck in D1 and D2 |
| Q4 | Use React, TypeScript and Vite, Giro3D as the first candidate for Plan and optional Relief, and uPlot for curves. | F-STU-002 to F-STU-010 | [D2 trials and limits](plans/d2.md#4-selected-parameters-and-sizing) |
| Q5 | Use Zarr v3 with unsharded gzip chunks per variable and external hashes. | F-CMP-004, F-API-003 | [Field format](architecture/adr/format-champs.md), verify in D0 |
| Q6 | Measure scaling now. Keep the backend reversible after the rejected shared-state trial. D3 starts with a local zoom trial. Release only qualified features. Studio work from creating a study to reading its results is open again. The rest of the Studio waits. | Areas 4.2 to 4.5 and 4.12 | [T10 and V13](plans/decisions.md), 30 December 2026, lifted in part by the owner on 2 January 2027 |
| Q7 | Keep the uniform baseline. Test the cost and validity of a fixed horizontal zoom separately from variable vertical detail. | F-2D-006, F-2D-007 | [Both placements missed the cost target](architecture/adr/fixed-zoom.md). A general adaptive mesh remains unscheduled |
| Q8 | Evaluate GPU acceleration libraries and precision in a bounded trial. The [R0 GPU trial](architecture/adr/calcul-gpu.md) informs the candidate selection. | F-EXE-009 | Decide at D5 entry |
| Q9 | Trial on a real cluster. The default is evidence from a local scheduler, with a real cluster subject to the project owner's decision. | F-EXE-007 | No deadline |
| Q10 | Operating systems supported by the desktop application and installer signing. | F-DIS-003, F-DIS-004 | [Qualification targets and unsigned packages](plans/d6.md#3-entry-requirements-and-open-parameters) |
| Q11 | Licence and public product name. The repository is public, without a licence. | Entire product | Before any external demonstration |
| Q12 | Investigate one model with adjustable vertical detail. Test recovery of hydrostatic flow, effects of shear and pressure, and accuracy of individual outputs. Start the mathematics now and retain the delivery order. | F-ADP-001, areas 4.2 to 4.4, CAP-6 | [Research tests](science/precision-adaptable.md), [D1 review](plans/archive/d1.md#adaptive-physics), [U1 to U5](plans/adaptive-physics.md) from D2, review at the D6 gate and D4a entry |
| Q13 | Use depth-averaged flow for long waves within its limits. Compare multilayer non-hydrostatic and Serre-Green-Naghdi predictions for short waves. Bound the breaking-wave study to a local impact. Moving-bed generation stays out of scope. | F-2D-008, F-LOC-006 to F-LOC-008 | D1 long waves, D4a dispersion, D4b impact |

## 7. Maintenance rules

These rules apply to all agents and are repeated in `AGENTS.md`.

1. **Read this document before starting work.** Every agent reads it before beginning a task.
2. **Implement features listed here.** If a request involves a missing feature, stop and propose a one-sentence `under consideration` entry before doing any development.
3. **Implement `planned` and `in progress` features only.** An `under consideration` entry permits research only, such as a note, bounded trial, or mockup.
4. **Identify what each code change serves.** Cite the feature identifier or the word `technical` in the description. The reviewing agent checks it.
5. **Update the status with the code.** Change a feature to `in progress` or `delivered` in the same change as the code.
6. **Require evidence for `delivered`.** The Evidence column links to an existing passing test or validation report. Without that evidence, the entry stays `in progress`.
7. **Change status through the appropriate decision.** Move a capability to `planned` at a phase gate if it appears in the phase plan. An agent's new idea stays `under consideration`. Only the project owner may move a capability absent from the phase plan to `planned` or exclude a row. The project owner can change any status at any time.
8. **Keep the `planned` scope short.** It currently runs through D2, then covers the current and next phases. Beyond that, use one brief `under consideration` row per capability.
9. **Keep identifiers permanent.** Never renumber or reuse one. A declined feature stays in the catalogue as `excluded`.
10. **Write one row per feature from the user's perspective.** Leave pending technology choices, instructions, equations, and numerical results out of the catalogue. Record numerical targets only in section 1.5. If an area grows too large, move the detail to `docs/product/<area>.md` and keep the catalogue row with its link.
11. **Keep the names of people, customers, and prospects out of this document.**
12. **Check this document automatically on every change.** Identifiers must be correctly formed and unique, statuses and phases must use the defined values, every `delivered` row must have a valid evidence link, and every identifier cited elsewhere in the repository must exist here.

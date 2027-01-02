# HydroFlow documentation

New to HydroFlow? Read the [overview](../README.md), then run the [first study](guides/first-study.md).

## Use it

| You want to | Read |
|---|---|
| Run a flood, change it and compare | [First study](guides/first-study.md) |
| Work in the browser | [Studio guide](guides/run-list.md) and [three worked examples](guides/examples/local-studies.md) |
| Use the command line | [Command line guide](guides/cli.md) |
| Run a series of studies, here or on a cluster | [Campaigns](guides/campaigns.md) |
| Connect an assistant | [MCP tools](contracts/mcp.md) |
| Call it from a program | [Local HTTP API](contracts/http.md) and its [OpenAPI document](contracts/openapi.json) |
| Run on an NVIDIA card | [CUDA guide](guides/cuda.md). It refuses the calculation used for new studies |

## Write a study

| Subject | Read |
|---|---|
| Ground heights | [Terrain import](contracts/terrain.md) |
| Grid, named places and sections | [Study geometry](contracts/study-geometry.md) |
| Order of the rows, units and edges. Read this first | [Organize the input](contracts/resume.md#organize-the-input) |
| Rivers, levels, friction, dykes, weirs, gates and bridges | [Hydraulic input](contracts/hydraulic-study.md) |
| Smaller cells in places | [Fine zones](contracts/fine-zones.md) |
| Greatest depth, arrival and duration maps | [Hazard maps](contracts/hazard.md) |
| All the formats | [Study and run contracts](contracts/README.md) |

## Judge a result

Start with the [known limits](science/limits.md), then the [sheet of the calculation](science/models/staggered.md)
and the [validation matrix](science/validation.md).

## Work on the project

Read the [contributor guide](../AGENTS.md), the [current plan](plans/README.md), the
[product reference](PRODUCT.md) and how to [run the checks](testing.md).

## Every topic

Keep one authoritative account of each topic. Link to it from other documents.

| Topic | Reference |
|---|---|
| Purpose and audience | [Project overview](../README.md) |
| How to contribute | [Contributor guide](../AGENTS.md) |
| Features, status, scope and open questions | [Product reference](PRODUCT.md) |
| Phase order and work items | [Roadmap and phase plans](plans/README.md), [D0 closeout](plans/archive/d0.md#13-closeout), [R0 closeout](plans/archive/r0.md#13-closeout) |
| Gates, roles, work items and cleanup | [Conventions](plans/conventions.md) |
| Decisions, defaults and choices reserved for the project owner | [Decision register](plans/decisions.md) |
| Starting or resuming work | [Launch instructions](plans/lancement.md) |
| Status of each work item | [Progress tracker](plans/etat.md) |
| Checks, commands, budgets and verification protocols | [Verification](testing.md) |
| Architecture | [Workspace and data flow](architecture/overview.md), [architecture decisions](#architecture-decisions) |
| Study and run formats | [Versioned contracts](contracts/README.md), [hazard maps](contracts/hazard.md) and [hydraulic verification input](contracts/hydraulic-study.md) |
| Interface design | [Principles](design/principles.md), [profiles](design/personas.md), [workflows](design/journeys.md) and [mockups](design/mockups/README.md) |
| Studio service and its routes | [Local Studio service](contracts/studio.md) |
| Packaging trial | [Staged Linux service](guides/packaging.md) |
| Equations, assumptions, numerical schemes and validity | [Staggered scheme](science/models/staggered.md) for new studies, experimental. For earlier studies, [first order](science/models/shallow-water-2d.md) and [second order](science/models/second-order.md). Also [1D Saint-Venant](science/models/saint-venant-1d.md) and [local models](science/local-models.md) |
| Known limitations and retained failures | [Model limits](science/limits.md) |
| How to establish, freeze and revise evidence | [Validation protocol](science/protocol.md) and [generated matrix](science/validation.md) |
| When waves require more detailed physics | [Adaptive accuracy](science/precision-adaptable.md) and [two probes on one launch](science/spacing-results.md) and [their measured costs](science/distant-results.md) |
| What the unified model must demonstrate | [Research sequence](plans/adaptive-physics.md), [signed shear](science/signed-shear.md), [curved currents](science/curved-shear.md), [vertical closure](science/vertical-closure.md), [frozen trial](science/vertical-protocol.md) and [uniform results](science/uniform-modes.md) |
| Scientific sources and confidence in each claim | [Bibliography](science/bibliography.md) and [review of coupling methods](science/couplages-etat-de-l-art.md) |
| Validation cases, usability tasks, reference results and reports | [Validation references](../validation/references/README.md), [usability tests](../validation/usage/README.md) and [R0 reports](../validation/reports/gates/r0/README.md) |
| Data rights and retrieval | [Sources](data/sources.md), [Malpasset](data/malpasset.md), [field measurements](data/cas-reels.md) and [site selection and Reyran trials](data/sites.md), [gorge boundary preflight](science/gorge-boundaries.md), [fictional gorge study](../data/examples/reyran/README.md) |
| Manifests and small test datasets | `data/` |

The product reference takes precedence over architecture decisions, which take
precedence over phase plans. The conventions govern the rules summarised in the roadmap.

## Architecture decisions

- [0012. Demonstrator](architecture/adr/0012-demonstrator.md)
- [0013. Workload](architecture/adr/0013-workload.md)
- [0014. Second-order trial](architecture/adr/0014-second-order.md)
- [0015. Optional second order and enrichment](architecture/adr/0015-optional-second-order.md), replaced by 0016
- [0016. One calculation](architecture/adr/0016-one-calculation.md)
- [0001. Repository language](architecture/adr/0001-langue.md)
- [0002. File length](architecture/adr/0002-limite-de-longueur.md)
- [0003. Technical naming](architecture/adr/0003-nommage-technique.md)
- [0004. Project label](architecture/adr/0004-etiquette-du-projet.md)
- [CI budgets](architecture/adr/budgets-ci.md)
- [Reyran vertical slice](architecture/adr/fil-vertical.md) and [first display](../validation/reports/gates/r0/affichage/README.md)
- [GPU research](architecture/adr/calcul-gpu.md) and [D1 device selection](architecture/adr/device-transport.md)
- [React interface](architecture/adr/cadre-interface.md), adopted
- [GazFlow reuse inventory](architecture/reuse.md)
- [Raster reader](architecture/adr/lecture-rasters.md), proposed
- [Field format](architecture/adr/format-champs.md), proposed
- [Contract pipeline](architecture/adr/chaine-contrats.md), proposed
- [0010. 2D numerical scheme](architecture/adr/0010-schema-2d.md), proposed
- [Numerical determinism](architecture/adr/determinism.md), D1 kernel rules
- [0011. Independent reference solver](architecture/adr/0011-code-tiers-oracle.md), proposed
- [Giro3D for Plan and Relief](architecture/adr/renderer.md), D2 candidate
- [Per-user packaging](architecture/adr/packaging.md), [headless trial guide](guides/packaging.md)
- [Static Linux binary](architecture/adr/static-binary.md), trial
- [Time series charts](architecture/adr/charts.md), trial

## Maintaining the documentation

- Make every Markdown file under `docs/` and the mockup entry page reachable from
  this index, directly or through other links. The repository checks this.
- Follow the [language policy](architecture/adr/0001-langue.md) and [file limits](architecture/adr/0002-limite-de-longueur.md).
- Maintain one plan per phase and follow the [archiving rules](plans/conventions.md).
- Update the existing document for a topic. Name files by subject and keep history in Git.
- Store executable evidence and reports under `validation/`. Cite the report for any measured value.
- Record who checked each model, which model they used, when they checked it and what they checked.
- Deliver each phase's documentation alongside its other outputs.

## Writing the root README

Write for someone who has never heard of HydroFlow. Aim for 80 to 110 lines, in everyday
language, and explain each technical term at first use. Say what the program does today,
checked in the code. Leave plans to the [product reference](PRODUCT.md).

1. Say in two sentences what it is and who it is for, and that it is experimental.
2. List what a person can do, and through which access: Studio, command line or assistant.
3. Say what not to expect, in a few honest lines, with a link to the [limits](science/limits.md).
4. Give commands that were run from a clean copy, and a value that the reader should see.
5. Send each reader to one document by need.
6. End with the status, the licence and how to contribute. No licence has been granted.

Use real images of a fictional study, say so in the caption, and keep the way to produce them
in a guide. Images live in `docs/guides/images/`, under 300 KB each.
The [reading protocol](testing.md) explains how to assess comprehension in a fresh session.

## Target layout

```text
README.md                       Project overview
AGENTS.md                       Contributor rules
docs/
  README.md                     Reader guide
  PRODUCT.md                    Product reference
  plans/
    README.md                   Roadmap
    <phase>.md                  Phase plan
    archive/                    Closed plans
  guides/                       Getting started, commands, examples and images
  design/                       Interface principles, workflows and mockups
  science/
    models/                     Model specifications
    limits.md                   Scope of validity and retained failures
    protocol.md                 Types of evidence, thresholds and profiles
    validation.md               Matrix generated from the cases
  data/sources.md               Sources, licenses, checksums and retrieval
  architecture/
    overview.md                 Code units, dependencies and data flow
    adr/NNNN-title.md           Decisions with status, at most 30 lines
  contracts/                    Study schema, OpenAPI and MCP tools
  testing.md                    Verification levels, commands and budgets
validation/
  cases/                        Validation cases
  usage/                        Profiles and usability tasks
  references/                   Validation references
  reports/                      Validation reports
data/                           Manifests and small test datasets, cache ignored by Git
```

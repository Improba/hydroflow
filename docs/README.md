# HydroFlow documentation

## Where to start

| Reader | Suggested reading |
|---|---|
| New to HydroFlow | [Overview](../README.md) and [product at a glance](PRODUCT.md#1-product-at-a-glance) |
| Engineer | [Main workflow](PRODUCT.md#13-main-workflow) and [user profiles](design/personas.md) |
| First installation | [Three commands](../README.md#try-it) and [reader trials](../validation/reports/gates/d0/usage/README.md) |
| Software verification | [Replay instructions](testing.md#software-verification) and [CLI/API evidence](../validation/reports/gates/d0/logiciel.md) |
| Command line user | [Run and compare the lake example](guides/cli.md), [run campaigns](guides/campaigns.md) or [select CUDA](guides/cuda.md) |
| Designer | [Principles](design/principles.md), [workflows](design/journeys.md) and [mockups](design/mockups/README.md) |
| Scientist | [Verification](testing.md), [product principles](PRODUCT.md#2-product-principles) and [model limits](science/limits.md) |
| Browser user | [Open the Studio](guides/run-list.md), [compare two local studies](guides/examples/local-studies.md) and [run the local service](contracts/studio.md) |
| API user | [Local HTTP workflow](contracts/http.md) and [OpenAPI document](contracts/openapi.json) |
| Agent developer | [Local MCP tools](contracts/mcp.md) and [client replay](../validation/reports/gates/d0/mcp/README.md) |
| Contributor | [Contributor guide](../AGENTS.md), [conventions](plans/conventions.md) and [architecture decisions](#architecture-decisions) |
| Reviewer | [Roadmap](plans/README.md), [progress tracker](plans/etat.md) and [verification](testing.md) |

## Where to find an answer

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
| Guides, model descriptions and interface design | `docs/` |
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

Aim for at most 150 lines. Use everyday language or explain each technical term at
first use. Describe applications and principles. Link to the product reference for
the feature list and its status. Keep version-dependent numbers in reports.

1. Give the name and a one-sentence promise. Include a captioned image in the full version.
2. Pose three or four accessible questions and state what the reader could learn.
3. Explain inputs, physical laws and levels of detail with an easy-to-picture comparison.
4. Explain in five lines what programs and agents check and where use is limited.
5. Give at most three installation commands and a first study in five steps. During setup, state that there is nothing to install.
6. Include a one-line project status and a single link to [PRODUCT.md](PRODUCT.md).
7. Offer one starting point per audience.
8. Explain licensing and contact options. At this stage no license to use the software has been granted.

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
  guides/                       Getting started, commands and examples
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

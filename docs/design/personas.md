# Design personas

These six fictional profiles expand the audience described in the
[product catalogue](../PRODUCT.md). They guide mockups, journeys and usability tests.
The first profile draws on an anonymised conversation. The other five are working hypotheses.
A profile can inform how a feature appears. Only the catalogue defines scope.

## Overview

| Persona | Profession | Main question | First evidence sought | Starting point |
|---|---|---|---|---|
| Hélène | Dam safety specialist | What happens downstream if a dam fails, and what loads act on it during a release? | Evidence and limitations | Studio, then report |
| Karim | River engineer at a consultancy | Where will water go and how deep will it get during this flood? | Maps and graphs at sensitive locations | Studio |
| Lucie | Early-career design engineer | Which of two options is preferable and why? | Side-by-side comparison | Studio |
| Mathieu | Research computing engineer | Can I reproduce a hundred runs and trust the numbers? | Study file, manifest and runtimes | Command line, then API |
| Nadia | Engineering manager | Can I rely on this result and what qualifications should I include? | Overview, validation, assumptions and variants | Read-only review, then report |
| Thomas | Engineer delegating repetitive work | Can an agent prepare and rerun a study while I retain control? | Proposed actions, then completed changes | MCP, then Studio |

## Hélène, dam safety specialist

| Topic | Design input |
|---|---|
| Background | Twenty years in a dam operator’s engineering centre. She studies hydraulic structures and free-surface flows in two and three dimensions. |
| Observed | Interest in how artificial intelligence agents could help with hydraulic safety studies, including dam calculations, gates and spillways. |
| Questions to confirm | How far will the breach wave travel? What is the spillway capacity? What happens beneath a gate? How large are the forces? What changes in a larger flood? |
| Friction | A 3D calculation can take days to prepare. Few variants fit the schedule. Starting again and documenting the basis of every decision takes time. |
| Expectations | State exactly which flows the model covers. Keep the evidence attached. Explain where a regional study stops and a local study begins. |
| Reasons to stop | A 2D result presented as a structural study, an attractive rendering without diagnostics, or a silent change to the physics. |
| Mockup priorities | Limits next to results. The model description and validation matrix one click away. Distinguish measured, calculated and assumed values. Local studies need sections, probes and a free surface. |
| Catalogue sections | 4.2, 4.4, 4.11 |

## Karim, river engineer

| Topic | Design input |
|---|---|
| Background | Twelve years in consultancy, preparing flood and development studies for public authorities. |
| Likely tools | A 2D flow program, a 1D tool, geographic information systems and spreadsheets. Familiar with meshes and friction calibration. |
| Questions | Depth, velocity, duration of inundation, the effects of a levee, fill or channel reshaping. |
| Friction | Finding and cleaning terrain, rebuilding a mesh, repeating runs for each variant and staying within the study budget. |
| Expectations | Reach the first result on his own terrain quickly. Use familiar units, legends, hydrographs and longitudinal profiles. Export results for colleagues. |
| Reasons to stop | No control over friction or boundary conditions, an undeclared bed assumption, or an export he cannot open elsewhere. |
| Mockup priorities | Terrain gaps, bed assumptions, estimate before launch, map and time, linked probe series and sections. Switching from Plan to Relief should keep his probe and time. |
| Catalogue sections | 4.1, 4.2, 4.6, 4.7 |

## Lucie, design engineer

| Topic | Design input |
|---|---|
| Background | Two years in engineering. Karim or Nadia defines the scope. Lucie runs the studies and prepares figures. |
| Questions | Which option is preferable? Does the difference come from the design or a calculation setting? |
| Friction | Learning the job and the tool together, uncertainty around advanced settings and repeated figure preparation. |
| Expectations | Guidance while retaining her own choices. Explain defaults. Identify the exact correction when a check fails. |
| Reasons to stop | An error without a remedy or a hidden setting that affects results. |
| Mockup priorities | Ready-to-run example, actionable study checks, creation of a variant, side-by-side maps, difference map and changed assumptions. |
| Catalogue sections | 4.1, 4.6, 4.7 |

Lucie is the design persona for the ten-minute reference journey.

## Mathieu, research computing engineer

| Topic | Design input |
|---|---|
| Background | Doctorate in numerical fluid mechanics. Writes scripts and launches campaigns on a cluster. |
| Questions | How many cells and hours? Will another machine reproduce the result? Which validation case covers this flow? |
| Friction | Interfaces that require repeated clicks, proprietary formats and studies that cannot be replayed six months later. |
| Expectations | Readable study file, complete manifest, non-interactive commands, open formats and validation that others can reproduce with the same thresholds and failures. |
| Reasons to stop | An unexplained discrepancy, a claimed speed without measurements, or a moved threshold. |
| Mockup priorities | Validation matrix, run diagnostics, queue and resources. The Instrument readings should make their units and origin explicit. |
| Catalogue sections | 4.5, 4.8, 4.9, 4.11 |

## Nadia, engineering manager

| Topic | Design input |
|---|---|
| Background | Former modelling engineer. Leads a team and reviews studies before presenting them to clients. |
| Questions | How robust is the result? Which assumptions does she own? How long would another variant take and what would it cost? |
| Friction | Relying on someone else’s summary and struggling to trace the basis for each claim. |
| Expectations | Read the study without running it. Quickly identify the calculation, assumptions, validation and limitations. |
| Reasons to stop | A partial result that looks complete, or jargon that requires an interpreter. |
| Mockup priorities | A readable overview of sources, assumptions, warnings, validation and variants. Plan should remain available on modest hardware. |
| Catalogue sections | 4.1, 4.5, 4.7, 4.11 |

Nadia is also a typical reader of the root README.

## Thomas, engineer working with an agent

| Topic | Design input |
|---|---|
| Background | Comfortable with digital tools and used to delegating data preparation, repetitive runs and reporting to an agent. |
| Questions | Can the agent prepare a study without inventing values? Can he verify and repeat its work? |
| Friction | Automation that depends on screen clicks, uncertain provenance and long jobs that an agent does not know how to monitor. |
| Expectations | The same operations through MCP and the Studio. A visible plan before expensive runs and a trace of what changed. |
| Reasons to stop | Undisclosed assumptions, duplicate runs, or a number without a calculation record. |
| Mockup priorities | Open the agent’s study, inspect variants and changed assumptions. An action log remains under consideration. |
| Catalogue sections | 4.8 to 4.11 |

## Applying the profiles

Each screen in [the journeys](journeys.md) identifies its primary persona and the needs
of other readers. Explain any screen that serves none. The three
[usability roles](../../validation/usage/README.md) combine needs from these profiles
for a newcomer, a practising engineer and a safety reviewer.

When needs conflict, preserve engineering judgment and show limits alongside results.
Record the date and source of any real feedback that confirms or changes a hypothesis.

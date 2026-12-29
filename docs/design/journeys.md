# Reference journeys

Six journeys connect the [personas](personas.md) to screen layouts, mockups and
usability missions. The [product catalogue](../PRODUCT.md) takes precedence. These
journeys specify design intent. The [interface principles](principles.md) describe
what belongs on screen.

## Reading the journeys

Unmarked features are planned through D2. Each optional extension is marked
**under consideration** and has a fallback. The core journeys use planned entries.
The screen numbers follow section 3 of the [product plan](../plans/r0-produit.md).
Studio denotes the common workspace, including the study tree, properties and
diagnostics (F-STU-002). CLI and MCP client identify operations outside the Studio.

Each mockup cites a journey and step, for example `P1 step 5`. Each journey names
the points at which the person could lose confidence and stop.

| Journey | Persona | Goal |
|---|---|---|
| P1 | Lucie | Start with an example, run it, read a graph and compare two variants in ten minutes. This is the benchmark from product section 1.3. |
| P2 | Karim | Start with a real area and reach the first result on that terrain. |
| P3 | Hélène | Examine evidence and limits before trusting a result. |
| P4 | Nadia | Review a study for sign-off without launching a run. |
| P5 | Mathieu | Repeat a Studio study from the command line. |
| P6 | Thomas | Delegate a study to an agent, approve the plan and inspect its work. |

## P1. Lucie completes the ten-minute journey

**Question.** Can I start with a ready-made example, read a graph and explain what changed?

**Start.** A browser opens the locally served Studio (F-DIS-001). No study is open.
Lucie has read no manual.

**Success.** The run list contains two completed runs. Within the target in product
section 1.3, Lucie reads a probe value, identifies the single changed assumption
and gives the direction of the difference at that probe. Her answers match the comparison data.

| Step | Goal | What Lucie sees or does | Screen | Features |
|---|---|---|---|---|
| 1 | Start with an example | Open a study, choose an example or create a study. Each example explains what it calculates and whether it needs an online service. The synthetic example works offline. | 1 | F-STU-001, F-PRJ-003 |
| 2 | Understand the settings | Inspect the study tree, map and properties. Distinguish study choices from justified defaults. The panel announces collapsed advanced settings. | Studio | F-STU-002, F-STU-003, F-2D-002, F-2D-003 |
| 3 | Check readiness | Review passed checks and estimates for cells, time steps, duration, memory and output size. | 3 | F-PRJ-002, F-EXE-005 |
| 4 | Launch and follow progress | The run moves from queued to running. Progress follows simulated time. Resources and warnings update during the run. | 4 | F-EXE-001, F-EXE-002 |
| 5 | Read the map and a curve | Inspect the depth map with units and an accessible legend. Select a probe to see its graph at the same time. Flag interpolation between recorded times. Keep run state and diagnostics visible. | 5 | F-STU-004, F-STU-005, F-STU-006, F-QUA-003, F-QUA-007 |
| 6 | Make a variant | Name a copy and change one value. The panel identifies the difference. Preserve the original and repeat steps 3 and 4. | Studio, 3 | F-PRJ-009, F-STU-003 |
| 7 | Compare | View both variants side by side or overlaid at the same time. Read the difference map, probe difference curve and single changed assumption. | 6 | F-CMP-002 |
| 8 | Keep the graph for the report | Export the probe time series as a table. | 6 | F-CMP-003 |

**Decision points.** In steps 2 and 6 every influential setting must be discoverable.
A failed check in step 3 must explain the correction. The table in step 7 must show
whether a numerical setting changed along with the intended input.

| Exception | Required response |
|---|---|
| Invalid edit | Block launch. Name the failed check, field, expected value and unit on screen 3. |
| Cancelled or interrupted run | Preserve that state in the queue. Mark partial results and stop comparison at the last available common time. |
| Base map disabled | Explain the missing background and keep terrain and results available (F-STU-010, F-DIS-002). |

## P2. Karim studies a real valley

**Question.** Where will this flood go in my area, how deep will it get and when will it arrive?

**Start.** Karim has the flood hydrograph in a file and may have his own elevation file.

**Success.** A run finishes on the chosen area. Karim reads the peak depth at a probe
and the hydrograph at a section. The results show the bed assumption. Another tool can
read the exports. To compare studies, he continues with P1 steps 6 and 7. CAP-3 covers
the full journey.

| Step | Goal | What Karim sees or does | Screen | Features |
|---|---|---|---|---|
| 1 | Create a study and outline its extent | Draw the simulation area over a base map or specify it in the study file. | 1, 2 | F-STU-001, F-STU-010, F-PRJ-008 |
| 2 | Obtain terrain | Use a public source or import a file with its coordinate system and vertical datum. Ask before sending the extent to the public service. Cache downloaded terrain locally. | 2 | F-PRJ-005, F-PRJ-004, F-DIS-002 |
| 3 | Assess the survey | Inspect source, licence, date, hash and transformations. Map gaps and explain how the run handles them. Never silently fill a gap. | 2 | F-PRJ-007 |
| 4 | Describe the riverbed | Explain that the survey cannot see beneath the water. Supply bathymetry or explicitly choose a bed assumption. Keep that assumption visible on maps and results. | 2 | F-PRJ-006 |
| 5 | Place observations | Place and name probes and sections on the map. | 2 | F-PRJ-008 |
| 6 | Set flow and friction | Specify inflow hydrograph, downstream condition and initial state. Review the source of the default friction and set values by zone. | Studio | F-2D-002, F-2D-003, F-STU-003 |
| 7 | Check and estimate | Run checks, inspect the estimate and choose core count and maximum runtime. | 3 | F-PRJ-002, F-EXE-005, F-EXE-004 |
| 8 | Launch and monitor | Inspect the run state, actual progress and warnings in the queue. | 4 | F-EXE-001, F-EXE-002 |
| 9 | Read familiar quantities | Inspect depth, speed, maxima, time, probe series, section discharge, cross-section and longitudinal profile. | 5 | F-STU-004, F-STU-005, F-STU-006, F-STU-007, F-STU-009 |
| 10 | Export | Save tabular series and computed fields in an open format. | 5 | F-CMP-003, F-CMP-004 |

**Decision points.** Karim must own the bed assumption in step 4, the friction and
boundary conditions in step 6. He needs the estimate before committing hours in
step 7 and must be able to reopen exports elsewhere after step 10.

| Exception | Required response |
|---|---|
| Base map disabled | Keep drawing over terrain or accepting an extent in the study file. |
| Terrain service unavailable | Identify a cached copy if available. Otherwise explain the failure and offer file import. |
| Invalid study | Link each failed check to its field, such as a missing downstream condition, inconsistent unit or probe outside the area. |
| Failed or interrupted run | Give the cause. Mark existing results as partial. Explain checkpoint recovery through the CLI, API or MCP (F-EXE-003). |
| Run did not converge | Mark maps and plots, distinguish their appearance and open diagnostics (F-QUA-006). |

**Under consideration.** Without place search (F-STU-012), use the map or enter the
extent. D2 studies existing terrain. Changes to levees or embankments (F-PRJ-013),
structure laws (F-2D-005) and comparison with station records (F-PRJ-011, F-CMP-007)
remain outside this journey. Use probe curves until arrival and inundation-duration
maps are available (F-STU-013). Use the CLI for recovery while Studio recovery
(F-EXE-013) remains under consideration.

## P3. Hélène judges a result from its evidence

**Question.** Does this model cover the flow? Which evidence supports the number,
and where does its meaning end?

**Start.** A colleague or a supplied example provides an existing downstream dam-break study.

**Success.** For a value at a probe, Hélène identifies the applicable range, a relevant
validation case, retained failures and areas outside the model’s range. She explains
which questions about the structure the model cannot answer.

| Step | Goal | What Hélène sees or does | Screen | Features |
|---|---|---|---|---|
| 1 | Open results | Inspect the study and run state before the map. | 1, 5 | F-STU-001, F-EXE-002 |
| 2 | Locate limitations | Hatching marks areas outside the applicable range. The legend distinguishes measured, calculated and assumed data. | 5, 7 | F-QUA-007, F-STU-004 |
| 3 | Read the model description | Reach equations, assumptions, range of validity and known limits in one action. | 7 | F-QUA-004 |
| 4 | Read the validation matrix | See what each case demonstrates, its outcome, retained failures and verification methods. | 7 | F-QUA-005 |
| 5 | Read diagnostics | Check the volume balance, depth positivity, time steps and warnings, including out-of-range cells. | 7 | F-QUA-003 |
| 6 | Trace a value | Identify the source and nature of each input. Read the complete run record, including engine version, hashes and settings, through the CLI. | 5, 2, CLI | F-PRJ-007, F-QUA-007, F-QUA-001, F-QUA-009 (under consideration in the Studio) |
| 7 | Examine the flow near the dam | Read a cross-section and longitudinal profile. Check the model limits for structural forces and jet shape. | 5, 7 | F-STU-007, F-QUA-004 |

**Decision points.** Limits and diagnostics must accompany results in step 2.
In step 7 Hélène needs to know what a 2D study can establish. Silent changes to the
physics are excluded (F-1D-005).

| Exception | Required response |
|---|---|
| Run did not converge | Put a warning above the map, use a distinct appearance and open the failed diagnostic. |
| Partial result | Show the last stored time and cause of interruption. |
| Validation failures | Show failures alongside successes without hiding them behind a filter or collapsed section. |

**Under consideration.** F-STU-008 offers manual Plan and Relief views of a 2D run.
The ordinary map and cross-section suffice without that switch. A local 3D scene
(F-LOC-002, D4a) and a bounded 3D calculation (F-LOC-004) would address different
questions about the structure. D2 stops at the documented model limits.

## P4. Nadia reviews a study for sign-off

**Question.** Can I rely on this result and what qualifications should I communicate?

**Start.** Lucie’s study and both completed variants are open on the original workstation.
Nadia launches no new calculation.

**Success.** The run list remains unchanged. Nadia names the assumptions, out-of-range
areas, state of each run and the input that distinguishes the variants.

| Step | Goal | What Nadia sees or does | Screen | Features |
|---|---|---|---|---|
| 1 | Open the study | Inspect the study tree, runs and their states. | 1, 4 | F-STU-001, F-EXE-001, F-EXE-002 |
| 2 | Inspect sources | Identify the origin of each input. Flag assumptions about the riverbed, hydrograph and default friction. | 2 | F-PRJ-007, F-PRJ-006, F-QUA-007 |
| 3 | Review choices | Check which defaults remain, what changed and why. | Studio | F-STU-003 |
| 4 | Check validation | Read the valid range, excluded areas, matrix and model description. | 7 | F-QUA-007, F-QUA-005, F-QUA-004 |
| 5 | Inspect warnings | Read each run’s diagnostics in engineering terms. Mark partial and non-converged results everywhere. | 7 | F-QUA-003, F-QUA-006 |
| 6 | Compare variants | View the studies side by side with their changed assumptions. | 6 | F-CMP-002 |
| 7 | Estimate a further variant | Estimate time and resources on a copy without modifying the original or starting a run. | 3 | F-PRJ-009, F-EXE-005 |

**Decision points.** In steps 1 and 5, partial and valid results must be distinguishable.
Nadia needs engineering terminology and must see the extent of validation without
opening the model itself in step 4.

| Exception | Required response |
|---|---|
| Partial or non-converged variant | Preserve the warning in the list, comparison and every difference involving that variant. |
| Modest hardware | Keep the top-down map legible. |

**Under consideration.** Until a reproducible study summary (F-CMP-006) exists,
Nadia combines screens 2, 6 and 7 with exported tables (F-CMP-003). No single document
links every number to its run. She uses the original workstation while transfer of a
study with results (F-CMP-009) is pending. Screen 5 supplies a top-down map without the
lightweight view switch (F-STU-008). Estimates cover duration and resources. Per-run
costs belong to campaigns (F-EXE-006).

## P5. Mathieu repeats a study from the command line

**Question.** Will another machine reproduce the same fields, and which validation
case covers this use?

**Start.** Karim has prepared and run the study in the Studio. Mathieu uses a terminal.

**Success.** The field hashes match those from the Studio. Mathieu identifies the
relevant validation cases and their outcomes.

| Step | Goal | What Mathieu sees or does | Screen | Features |
|---|---|---|---|---|
| 1 | Obtain the study | Karim exports the study file, input references and manifest. | 5 | F-CMP-005 |
| 2 | Read the file | Inspect one readable study file shared by every interface. | CLI | F-PRJ-001 |
| 3 | Validate | Receive machine-readable output and a documented exit code without answering prompts. | CLI | F-PRJ-002, F-CLI-001, F-CLI-002 |
| 4 | Estimate and run | Obtain an estimate, set limits and launch the calculation. | CLI | F-EXE-005, F-EXE-004, F-EXE-001 |
| 5 | Compare hashes | Verify identical field hashes in the Studio and command-line records. Repeat through the API. | CLI | F-CLI-003, F-QUA-002, F-QUA-001, F-API-001 |
| 6 | Check the matrix and model | Identify cases, results, retained failures, verification methods and range of validity. | CLI, 7 | F-QUA-005, F-QUA-004 |

**Decision points.** In step 5 explain any difference using the exact study, engine
version, input hashes, settings and resources from both records. Never move a
threshold after failure in step 6. Distinguish measured runtimes from estimates.

| Exception | Required command-line response |
|---|---|
| Invalid study | Return a failure code and identify the field to correct. |
| Missing input on the new machine | Give its reference and hash without prompting. |
| Interrupted run | Identify the interruption. Resuming at the last checkpoint must reproduce a continuous run (F-EXE-003). |

**Under consideration.** Until F-QUA-008 provides one-command validation, Mathieu
reads the matrix and report produced by the project. Running a campaign (F-EXE-006)
lies outside this journey.

## P6. Thomas delegates a study to an agent

**Question.** Can I retain control and reconstruct the work when an agent prepares
and runs a variant?

**Start.** Thomas connects an MCP client to the local MCP server. He asks an agent to
change one assumption in a copy of an existing study, run it and compare the results.

**Success.** The changes match the approved plan and the Studio comparison. Each
variant runs once. Every number reported by the agent appears in a run record.

| Step | Goal | What Thomas sees or does | Screen | Features |
|---|---|---|---|---|
| 1 | Gather information | The agent obtains available models, limitations and reference cases. | MCP client | F-MCP-001, F-MCP-003 |
| 2 | Approve the plan | Before copying or launching, review requested resources, estimates and changed assumptions. Accept or decline. | MCP client | F-MCP-005, F-PRJ-009, F-EXE-005 |
| 3 | Launch asynchronously | Receive an immediate identifier, query the state and avoid duplicate launches. | MCP client | F-MCP-002, F-EXE-002 |
| 4 | Review the answer | Obtain summaries, probe series and file references. Leave complete fields in their files. | MCP client | F-MCP-004, F-QUA-001 |
| 5 | Compare | Inspect numerical differences between the runs. | MCP client | F-CMP-001 |
| 6 | Take over in the Studio | Open the agent’s study as usual and verify the exact changes. | 1, 6 | F-STU-001, F-CMP-002 |
| 7 | Replay | Rerun from the command line and verify matching hashes. | CLI | F-CLI-003, F-QUA-002 |

**Decision points.** Identify proposed edits in step 2 and actual changes in the
comparison. Prevent duplicate launches in step 3. Every value in step 4 must refer
to its run record. Agents never supply hydraulic values themselves.

| Exception | Required response |
|---|---|
| Plan declined | Confirm that no copy or run was created. |
| Invalid study | Give field-specific errors and leave the study unstarted. |
| Interrupted run | Mark the result as partial and offer recovery through MCP (F-EXE-003). |

**Under consideration.** Without the action log (F-MCP-007), Thomas relies on
variants, run records and changed assumptions. This leaves no record of actions
that created neither a variant nor a run. A campaign (F-EXE-006) is outside scope.

## Screens and journeys

| Screen | Primary persona | Other readers | Journeys | Features |
|---|---|---|---|---|
| 1. Home and examples | Lucie | Karim, Hélène, Nadia, Thomas | P1 to P4, P6 | F-STU-001, F-PRJ-003, F-DIS-001 |
| 2. Terrain import and sources | Karim | Nadia, Hélène | P2, P3, P4 | F-PRJ-004 to F-PRJ-008, F-STU-010, F-DIS-002 |
| 3. Study checks | Lucie | Karim, Nadia | P1, P2, P4 | F-PRJ-002, F-EXE-005, F-STU-003 |
| 4. Target and run queue | Karim | Mathieu, Lucie, Nadia | P1, P2, P4 | F-EXE-001, F-EXE-002, F-EXE-004, F-EXE-008 (under consideration) |
| 5. Results | Karim | Lucie, Hélène, Nadia | P1, P2, P3, P5 | F-STU-004 to F-STU-007, F-STU-009, F-CMP-003 to F-CMP-005, F-QUA-006 |
| 6. Comparison | Lucie | Nadia, Thomas, Karim | P1, P4, P6 | F-CMP-002, F-PRJ-009, F-CMP-003 |
| 7. Quality and limits | Hélène | Nadia, Mathieu, Lucie | P3, P4, P5 | F-QUA-003 to F-QUA-007 |
| 8. Local 3D scene | Hélène | None in D2 | P3 | F-LOC-002 (under consideration) |
| 9. Lightweight Plan | Nadia | Lucie, Karim | P4 | F-STU-008 (under consideration) |

Screen 4 has a planned local queue. Target selection, screen 8 and the manual
Plan and Relief switch remain under consideration. The Instrument layout keeps
independent controls for time, probe and section in either view. The engineer
chooses the view at any time.

Offline means a remote service is unavailable. The Studio itself runs locally.

| Screen | Empty | Loading | Partial | Failed | Did not converge | Offline |
|---|---|---|---|---|---|---|
| 1 | Three entry points and examples | Keep entry points active while recent studies load | Mark in list | Name file, study and cause | Mark in list | Label connected examples and retain the synthetic one |
| 2 | Choose file or public source | Show received data | Map and count gaps | Explain file or service issue and recovery | No calculation | Use cache or offer file import without base map |
| 3 | Request terrain | Show checks separately | Identify checks still pending | Name field, expected value and unit. Block launch. | No calculation | Checks and estimation remain available |
| 4 | Explain how to launch | Show queue, actual progress and warnings | Last time and cause of stop | Explain diagnostic | Show completion and convergence failure together | Full local queue |
| 5 | Terrain and launch link | Show run state before reading fields | Mark map and curves up to last stored time | Show cause and diagnostics without map | Distinct appearance, warning and open diagnostics | Keep results and identify missing base map |
| 6 | Explain how to create a second variant | Show changed inputs before differences | Flag and limit the common time | Explain incompatible quantities | Mark all affected differences | Compare without base map |
| 7 | Model and matrix remain available | Read diagnostics | Stop at final available time | Explain failure and warnings | Show failed criterion first | Read locally |
| 8 | Explain research status | Prepare scene | Label partial free surface | Explain missing scene | Mark scene | Unchanged |
| 9 | Terrain from above | Read fields | As on screen 5 | As on screen 5 | As on screen 5 | As on screen 5 |

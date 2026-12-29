# R0 product, mockups, and usability tasks

| Item | Value |
|---|---|
| Phase | R0, consolidation, workstream R-D |
| Plan status | `closed with exceptions` |
| Date | 29 December 2026 |
| Phase closed | 29 December 2026 |
| Time limit | Both R0 waves, with at most three review iterations per wave |
| Main plan | [R0](r0.md) covers goals, entry conditions, waves, the gate, phase cleanup, and closeout |
| Sources | Design archive v1.0, including the implementation plan for product and mockups, repository README rules, usability tests, and mockup reviews. See the [conventions](../conventions.md) and [guide](../README.md), and T, V, X, and O in [decisions](../decisions.md) |

## 1. Goal

Complete the product reference, document the reference journeys, prepare personas and usability tasks with thresholds, mock up the Studio, and finish the root `README.md`. Agents create and review mockups (T6). The project owner can participate while work continues.

## 2. Scope and exclusions

| In scope | Out of scope |
|---|---|
| Complete `docs/PRODUCT.md` through D2, with one brief `under consideration` entry per later capability | Production screens, scheduled for [D2](../d2.md) |
| Reference journeys and interface principles | Tester launcher and measurement code for the `usage` profile, scheduled for [D2](../d2.md) |
| Navigable Studio mockups in `docs/design/` | Rendering engine, UI framework, and plot library decisions from E1, E0, and E6 of the [technical trials](r0-essais.md) |
| Personas, usability tasks, and thresholds prepared before coding screens | Undisclosed defaults or decisions made on the engineer's behalf |
| Complete `README.md`, controlled term list, and reviews by readers unfamiliar with the project | Mandatory sessions with a person |

All work items are `technical`. They prepare Studio capabilities marked `planned` in sections 4.1, 4.5, 4.6, 4.7, 4.11, and 4.12 of `docs/PRODUCT.md`, without delivering them.

## 3. Mockup coverage

1. Home and examples.
2. Terrain import and provenance.
3. Pre-run validation.
4. Execution target and run record.
5. Results map, time slider, synchronised plots, cross-section, and longitudinal profile.
6. Variant comparison.
7. Display of quality and limitations.
8. Relief terrain view showing a visualisation of a 2D run.
9. Lightweight Plan view.

The selected design combines Relief's terrain view with Instrument's study controls and results. A persistent manual control lets users choose Plan or Relief at any point in the Studio. Each screen depicts its empty, loaded, partial, failed, unconverged, and offline states, uses realistic counts of cells, time steps, probes, and simultaneous runs, and links to a catalogue entry and a journey. Items 4, 8, and 9 explore capabilities marked `under consideration`. The R0 gate reviews these within Q1 of `docs/PRODUCT.md`. The mockups are evidence for that review.

## 4. Work items

| Item | Title | Wave | Depends on |
|---|---|---|---|
| R-D1 | Product reference, journeys, and screen structure | 1 | S0 |
| R-D2 | Personas, usability tasks, and complete `README.md` | 1 and 2 | R-D1 |
| R-D3 | Detailed mockups, interactive mockup, and review | 2 | R-D1, R-D2, V |

### R-D1. Product reference, journeys, and screen structure

| Field | Contents |
|---|---|
| Goal | Define what the Studio must let users do before designing details |
| Proposed agent | Product and interface (Opus), with reviewers using different models |
| Depends on | S0 |
| Files | `docs/PRODUCT.md`, `docs/design/principles.md`, `docs/design/journeys.md`, `docs/design/mockups/` (navigable skeleton), `scripts/check_docs.py` |
| Serves | `technical` |
| Evidence | `scripts/check_docs.py` validates the catalogue and checks that every mockup page links to an existing feature and journey. A page missing a cross-reference fails. Record and classify first-review findings and resolve blocking ones |
| Cleanup | Standard, plus unretained log captures |

1. Complete the authoritative repository copy of `docs/PRODUCT.md` with one line per feature from the user's viewpoint. Leave open technology choices unspecified. Add new ideas as `under consideration`.
2. Document reference journeys in `docs/design/journeys.md`, including the ten-minute workflow of opening an example, running it, reading a plot, and comparing two variants, plus engineering workflows.
3. Document interface principles in `docs/design/principles.md`. The engineer makes decisions, defaults are visible and justified, and help is available on request.
4. Create navigable page skeletons that open in a browser without a build step. The 500-line code limit applies to HTML, CSS, and JavaScript. The documentation index must reach Markdown files and the mockup entry page.
5. Add mockup cross-reference checks to `scripts/check_docs.py` with a negative test.
6. Run the wave 1 review (section 5), with at most three iterations.

### R-D2. Personas, usability tasks, and complete README

| Field | Contents |
|---|---|
| Goal | Define the criteria for the interface and `README.md` before screen development |
| Proposed agent | Product and interface (Opus) writes the criteria. Independent reviewer challenges thresholds. Execution (Sonnet) launches readers unfamiliar with the project in fresh sessions |
| Depends on | R-D1 |
| Files | `validation/usage/personas/`, `validation/usage/missions/<id>.toml`, `validation/usage/readme/` (reading rubric and list of terms to define), `README.md`, `scripts/check_docs.py`, `validation/reports/gates/r0/` (reading report). Holdout tasks stay outside the repository |
| Serves | `technical` |
| Evidence | README reading report with no misinterpretations and at least eight correct answers out of ten per reader. Every controlled term has a definition. `scripts/check_docs.py` verifies terms and sentence length, with a negative test |
| Cleanup | Delete reader sessions and traces except those retained as gate evidence |

1. Use the six personas in `docs/design/personas.md` to derive three test personas: a hydraulic design engineer new to the tool, a time-pressed safety engineer who needs a result and its evidence, and a curious reader who arrived through `README.md`.
2. Write each task as data with a persona, starting point, task phrased in professional terms, questions about results, program-verified success, reference path, and action and time budgets. The five standard tasks cover the ten-minute workflow from `README.md` alone, reading a result, comparing variants, judging an unconverged run, and recovering after an error.
3. Set thresholds before screen coding using the categories in `docs/testing.md`. Success and correct interpretation on the reference workflow are mandatory. Preregister the others. The independent reviewer challenges the thresholds, which can then change only at a phase gate.
4. Keep one third of tasks in `usage-reserve/` in the design archive ([conventions](../conventions.md), section 9) until the D2 gate to avoid tuning screens to those tasks. Cleanup leaves this directory in place.
5. Prepare the README rubric before review, including expected takeaways and ten questions with answers.
6. Write the full `README.md` in up to 150 lines, following `docs/README.md` and maintaining the list of terms to define.
7. Give only `README.md` to three fresh reader sessions spanning two main models and one small model. Use the isolation rules in `docs/testing.md`. A separate judging agent scores responses against the rubric. Revise and retest with new sessions until thresholds are met.

### R-D3. Detailed mockups, interactive mockup, and review

| Field | Contents |
|---|---|
| Goal | Design the Studio in detail with realistic volumes and all states, and review it using agents |
| Proposed agent | Product and interface (Opus), two reviewers from different models distinct from the author's, first-click usability testers, and Execution (Sonnet) for tool-based measurements |
| Depends on | R-D1, R-D2, V (real result field) |
| Files | `docs/design/mockups/`, `docs/design/principles.md`, `.linelimit-allow` (field extract, data), `validation/reports/gates/r0/` (review report) |
| Serves | `technical` |
| Evidence | Execution agent's report with script-checked references, measured contrast, target size, and fit at multiple window sizes, first clicks compared with expected areas for each task, and classified findings from two reviewers |
| Cleanup | Delete unretained captures, traces, and browser processes. Keep evidence from the final iteration |

1. Detail the nine Studio areas in section 3, with all states and realistic volumes.
2. Build an interactive page using a small field extract from the vertical slice. Use the leading renderer candidate from E1 when starting that work and use the page as a benchmark for E6.
3. Check that every screen links to a catalogue entry and journey, depicts every state, and discloses all defaults.
4. Have two agents using different models critique screenshots, one persona per reader, using a fixed rubric for orientation, professional terminology, feedback, error prevention, and readability of quality and limitations.
5. In isolated sessions, give testers only screenshots and record where they would click first for each task.
6. Measure contrast, target size, and layout across several window sizes using tools.
7. Allow at most three iterations per wave. Close the review once no blocking findings remain. List unresolved findings in the report and R0 closeout.

## 5. Agent review of mockups

| Method | Verification | Who |
|---|---|---|
| Conformity | Links to `docs/PRODUCT.md` and journeys, all states depicted, defaults disclosed | Script for links and author for the remaining checks |
| Screenshot critique | Fixed rubric from R-D3 step 4 | Two agents using different models, independent of the author |
| First click | First click for each task against the expected area | Usability testers viewing the mockup |
| Tool measurements | Contrast, target size, and fit across window sizes | Program |

The project owner can open and comment on the mockups at any point. Address feedback first in the next iteration. For late feedback, use a follow-up work item.

## 6. Evidence required at the R0 gate

1. Mockup review closed with no blocking findings, and report retained.
2. README reading by agents unfamiliar with the project meets the thresholds.
3. A script checks the list of terms to define.
4. Personas, usability tasks, and thresholds are documented and challenged by the independent reviewer. One third of the tasks are held outside the repository.
5. `docs/PRODUCT.md` is complete and passes its check.

## 7. Review limitations

A model may understand hydraulics terms that a general reader would find unfamiliar. The scripted term check provides an initial safeguard. Reviews establish whether labels make sense in isolation, each state offers a way forward, and users can identify the first action. They do not measure an engineer's satisfaction or aesthetic judgement, or detect blind spots shared by all models. See `docs/testing.md`.

## 8. Workstream risks

| Risk | Mitigation |
|---|---|
| The catalogue expands during completion | Detail only through D2. Use one `under consideration` entry per later capability. Agents can add entries only at that status |
| The interface is tuned to the tasks | The product agent writes the tasks and holds one third outside the repository. The developer leaves the tasks unchanged |
| Reviewers share blind spots | Use two different models, a small model, and tool-based measurements |
| The review fails to converge | Allow at most three iterations per wave and list unresolved findings |
| The interactive mockup waits for the rendering trial | Proceed with the leading candidate |

See sections 12 and 13 of the [R0 plan](r0.md) for phase cleanup and closeout.

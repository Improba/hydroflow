# Studio missions

These files define future D2 checks. They supply no measured results. The
[testing protocol](../../docs/testing.md) governs execution. This proposal needs
independent review before use. After approval, revisit thresholds only at a phase gate.

## What the tester sees

Start each pass from a clean fixture in a new isolated session. Give the tester only
the role and brief, the task and question texts in order, and a browser controlled by
screenshots, clicks and typing. For the reference journey the root README is the only
starting material in the browser. No hints, answer keys, previous traces or repository access.
The executor keeps fixture identifiers, checks, paths and budgets private.
The developer neither edits the missions nor sees the reserve.

## What the executor checks

The [protocol](protocol.toml) and the mission files are data for the D2 runner.
Names in `fixture`, `reference_path`, `checks` and `expected` denote observations,
independent of the eventual file format or translated screen labels.
Prepare fixtures before any pass. Stop and report an invalid fixture if its prerequisites
are absent. A broken route, including a missing example, counts as a failed pass.

| Observation | Evidence the runner must collect |
|---|---|
| `offline_example` | Fresh installation with the supplied local example, one bridge and a second incoming flow series named Reduced. The two inputs differ only in that series. |
| `completed_study` | A finished example with a bridge recording, a known time axis and an explicitly assumed river bed. |
| `paired_studies` | Two finished studies with distinct peak depths at the bridge after rounding. Keep the same point, units and period. |
| `failed_convergence` | A completed calculation whose stored quality check failed. The failed check must be identifiable. |
| `invalid_terrain` | A ready study with two local ground files. The first lacks the height reference. The second has the correct reference. |
| `archives_valid` | Each requested run finished and has its own readable archive. Check the study identity, state, data fingerprints and all required records. |
| `original_unchanged` | The original study and inputs still match the digests taken before the copy. |
| `fixture_inputs` | Pin both physical input digests before each pass. Compare the original with the supplied example and its copy with the same example using the supplied Reduced series. Reject any other inflow even if the answer agrees with the resulting archive. |
| `changed_inputs` | The exact set of different physical inputs, by comparison of the two studies. Ignore identifiers and output paths. |
| `observed_in_order` | The action log and resulting stored state establish every listed event in order. Other actions may intervene. |

All mission checks and all answers must match. Match answer IDs to the numbered
responses in order. For `exact`, compare a typed boolean, an identifier or an unordered
set of identifiers. For `depth_m`, request a value in metres to two decimal places.
Compute the archive value in metres, round it once to the nearest centimetre using
the protocol rule, and compare the reported decimal exactly. The half-centimetre
rounding interval follows from the requested precision. It says nothing about model error.
Never accept a missing, nonfinite or unitless numerical answer.

A peak is the maximum of the **stored time series at the named point**, over the full
shared period. Do not mix that series with a continuous maximum or a nearby cell.
For a comparison, subtract the original peak from the copy peak before rounding.
Use the larger peak to identify the worse study. Require a unique winner at the
requested precision. Compare source and diagnostic answers against the input
manifest and recorded checks. A failed convergence check makes the result unreliable.
An abstention cannot pass a reading task. Distinguish an exhausted budget from a wrong answer.

## Budgets and reports

Count a click, drag, keyboard command or contiguous text entry as one action.
A path lists a proposed sequence of those actions. Other paths are allowed.
Twice the path length flags difficulty. Three times the path length ends the pass.
The ten-minute study gets 600 seconds. The recovery exercise allows the same time
for correction and a new run. Short reading tasks get half that time.
These are proposed limits for agents, independent of any claim about human speed.
Measure elapsed time from the first screen. Reaching either budget without success is a failure.

Run each batch separately. With two main models and a smaller model, three repeats
of three missions give 27 passes per batch. Split further if necessary to stay within
50 passes per execution. Aggregate every scheduled pass, including failures.
Score the two main providers separately. Keep the small model comparison separate.
Disclose any unavailable second provider and apply the documented fallback.
The reserve is a separate batch held outside the repository until the D2 gate.
After that gate, import it and write a fresh reserve for the next screen delivery.

For every pass retain action screenshots, times, targets, intentions, network and
console logs, final state and immediate tester notes. Record the commit, provider,
model, browser and renderer versions. Classify issues as blocking, disruptive or
minor. Explain every deviation. Keep gate traces and the last compressed trace
outside Git, recording their digests in the execution report. Report the limits of
agent testing. No result here establishes how people experience the interface.

## README review

The [rubric](readme/rubric.toml) holds a separate test for three fresh readers.
The [terms list](readme/terms.toml) sets an editorial ceiling of 25 words per
sentence to keep the explanations short. Define a listed term on first use with
the approved plain-language wording or avoid it. The checker reads rendered
labels and prose, joining wrapped lines. It ignores code blocks, comments,
link destinations and reference definitions. The independent judge assesses meaning.

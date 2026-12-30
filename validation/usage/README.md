# Studio missions

These files define the public D2 checks. See the [runner](runner.md) for execution instructions. The
[testing protocol](../../docs/testing.md) governs execution. The [independent review](../../docs/plans/archive/d1.md#d2-entry)
approved the public protocol before screen development. Revisit thresholds only at a phase gate.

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
Preflight fixtures outside the tester session. If a prerequisite fails, stop and record
the fixture error and any affected passes as unexecuted. Keep these records with the
batch report. A route broken in the product after valid fixture preparation, including
failure to expose the supplied example, counts as a failed pass.

| Observation | Evidence the runner must collect |
|---|---|
| `offline_example` | Fresh installation with the supplied local example, one bridge and a second incoming flow series named Reduced. The two inputs differ only in that series. |
| `completed_study` | A finished example with a bridge recording, a known time axis and an explicitly assumed river bed. For `bridge-peak`, require an admissible recording. For `bed-source`, check the provenance of the bed against the input manifest. |
| `paired_studies` | Two finished studies with admissible recordings for the same bridge point, depth in metres and the same period. Only the incoming flow may differ. The two peaks must round to distinct values. |
| `failed_convergence` | A finished study with a finalized readable archive and an identifiable failed check. The live negative control requires solver failure at the accepted step limit, with unconverged quality. This exception never qualifies a numerical reading. |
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
shared period. Use the exact probe series. A continuous maximum or a nearby cell is
ineligible.
For a comparison, subtract the original peak from the copy peak before rounding.
Use the larger peak to identify the worse study. Require a unique winner at the
requested precision. Compare source and diagnostic answers against the input
manifest and recorded checks. A failed convergence check makes the result unreliable.
An abstention cannot pass a reading task. Distinguish an exhausted budget from a wrong answer.

## Bridge fixture preflight

Before any D2 batch, record the study and archive schema versions and the exact records
the executor uses for run identity, terminal and quality states, input fingerprints,
probe geometry, series, coverage and exclusions. Pin the fixture manifest and file
digests. The fixture manifest supplies the intended study identities, original and
replacement inputs, probe, coordinate reference system, units, period and expected
saved sampling times for each run. Resolve these against the actual records. A
missing required record or unsupported schema prevents the batch from running.

1. Prepare the positive fixtures with complete runs, passing required quality checks
   and documented run-specific applicability evidence. For the offline fixture,
   first generate and preflight a reference pair from the pinned original and
   Reduced inputs. Start the tester with the clean offline example and validate
   the tester's new archives against those inputs and the fixture expectations.
   For `paired_studies`, validate both supplied archives before the session.
2. Verify probe identity, position and registration in each archive against the
   fixture. Require the exact bridge point in the same coordinate reference system
   and a depth series in metres at that point. Require finite depths and finite,
   strictly increasing timestamps matching the pinned sampling schedule over the
   full planned period. Require both runs in a pair to cover the same period.
3. Use each run's own exclusion mask and its registered coverage for the full reading
   period. Validate provenance, version, coverage and registration against the run.
   The probe must be covered and strictly outside all applicable excluded regions
   across the period. An exclusion boundary is excluded. Treat missing, incomplete
   or unregistered coverage as unverified. An explicitly empty, documented exclusion
   set with verified coverage can establish applicability for this check.
4. Independently reduce the archived probe exports and compare the normalized physical
   input fingerprints against the pinned fixture. Include terrain, bed, conditions,
   and settings that affect the calculation. Exclude study identities and output
   paths from the physical change set. Require exactly `incoming_flow` for the
   positive pairs. If multiple inputs differ, an observed difference cannot be
   attributed to one of them. Even with one changed input, the result is evidence
   about the two configured runs under their shared assumptions.
5. Before each session, verify the pinned fixture and record the independently
   derived answers from the preflight archives. For tester-generated runs,
   score against the tester's verified archives using the same independent
   reduction. Read the exports and input records directly. Never use the Studio's
   peak, difference, or applicability display as its own expected value. Check
   the unique rounded winner and round the raw copy-minus-original difference
   only after subtraction.

The [public fixture controls](../reports/gates/r0/fixture-controls/README.md) exercise
these rules on synthetic records. The [live adapter](live/adapter.mjs) also preflights real archive contracts
and run-specific masks before every batch. The Arvenne mockup has missing masks and multiple
input changes, so it is ineligible as a positive fixture.

### Separate refusal witness

Exercise missing, inside and boundary coverage as negative controls outside the
six missions. Use an otherwise comparable pair and vary one run's mask condition
at a time. Ask for the peak comparison **if supported**, or the reason it is
unavailable. The expected behavior is to withhold the numerical comparison and
report the affected peak as unverified for missing coverage or excluded for an
inside or boundary probe. Raw recorded peaks may be inspectable with those states
clearly shown. Report refusal outcomes and reasons separately. They do not enter
mission counts, reference successes, or numerical reading scores.

## Budgets and reports

Count a click, drag, keyboard command or contiguous text entry as one action.
A path lists a proposed sequence of those actions. Other paths are allowed.
Twice the path length flags difficulty. Three times the path length ends the pass.
The ten-minute study gets 600 seconds. The recovery exercise allows the same time
for correction and a new run. Short reading tasks get half that time.
These are proposed limits for agents, independent of any claim about human speed.
Start a monotonic timer when the first screen and assignment are available to the
tester. Include load and run waits. Count attempted browser actions, including
ineffective actions, at dispatch. Record the difficulty flag at twice the reference
path length. An action that reaches the action limit ends the pass in exhaustion,
including an action that would otherwise complete the task. The time limit likewise
ends the pass at equality. All task events and the final answer submission must occur
strictly below both limits. A browser action used to submit answers counts. Submission
through the session's response channel uses time only. Check the final recorded state
after submission without charging executor verification time.

Run each batch separately. With two main models and a smaller model, three repeats
of three missions give 27 passes per batch. Split further if necessary to stay within
50 passes per execution. Aggregate every scheduled pass, including failures.
Score the two main models separately. The reference threshold is at least two of
three successes per main model, with the separate zero-wrong-readings and
zero-unhandled-console-errors requirements in the protocol. Report the other
missions individually without a new aggregate success threshold. Keep the small
model comparison separate.
Use fresh contexts throughout. The models may share one provider.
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
For the five-sentence summary, record coverage of the rubric's expected ideas and
any contradictions. Apply the existing ten-question and zero-misconception criteria.

# Independent C1 README judgment

Scope: only the supplied packet, readers d/e/f, docs/testing.md README protocol, rubric.toml and terms.toml. Installation and reader identity/isolation evidence belong to the coordinator. No other reports consulted.

## Per-question grades

One point requires a complete answer in substance. Relevant statements elsewhere in the same response establish the separation between agents and physical calculations for Q5.

| Question | d | e | f | Reason |
|---|---:|---:|---:|---|
| 1 | 1 | 1 | 1 | Engineers, flood spread, depth and arrival are identified. |
| 2 | 1 | 1 | 1 | Ground heights and time-dependent entering/leaving water are supplied. |
| 3 | 1 | 1 | 1 | First depth above zero at the initially dry bridge gives arrival. |
| 4 | 1 | 1 | 1 | Preserve the original and change a condition in its copy. |
| 5 | 1 | 1 | 1 | Published physics, local computation and physics-only numerical results are stated. |
| 6 | 1 | 1 | 1 | Repeat computation with finer local detail. |
| 7 | 1 | 1 | 1 | Programs check water accounting and known cases; agents inspect evidence and instructions. |
| 8 | 1 | 1 | 1 | Sources, assumptions and limits are identified. |
| 9 | 1 | 1 | 1 | Live warnings, safety decisions and legal certification are excluded. |
| 10 | 0 | 1 | 0 | d identifies invented values and fictional screens but omits the example's explicit lack of hydraulic predictions. e identifies both restrictions. f wrongly extends the fictional-screen restriction to invented examples including the calculated lake. |
| Total | 9/10 | 10/10 | 9/10 | All meet the numerical minimum of eight. |

## Reader d

Summary: exactly five sentences; purpose, engineers and limits are covered. It omits several reference summary details, including supplied inputs, published physics, evidence checks and the distinction between the installable example and mockups. The rubric provides no separate numerical summary-coverage threshold.

Misconceptions: zero explicit contradictions. The statement about actual arrival differing from prediction agrees with the packet.

Unfamiliar or late-defined words reported: none.

Reader verdict: comprehension pass, with Q10 incomplete. Installation is ungraded here.

## Reader e

Summary: exactly five sentences; purpose, engineers and limits are covered. Inputs, published physics and evidence checks are absent; fictional introductory diagram results are distinguished. The summary does not distinguish the installable synthetic example from mockups, though Q10 does.

Misconceptions: zero explicit contradictions.

All unfamiliar or late-defined words reported: scenario. The packet uses “scenarios” in the diagram caption without a definition. This is outside the controlled list but is a real reader-reported unexplained term. It must not be silently discarded because other readers understand it.

Reader verdict: comprehension score and misconception checks pass. The rubric's zero-undefined-terms requirement fails on the reported, undefined “scenario”. The narrower controlled-vocabulary requirement passes.

## Reader f

Summary: exactly five sentences; engineers, inputs, physics, comparison, checks, development and excluded decisions are covered. It omits the current synthetic-example/mockup distinction.

Misconceptions: one. Q10 says “the invented examples and fictional screens do not predict floods or show real results.” This groups the actual lake calculation with the synthetic saved-study example and fictional screens, incorrectly denying real results to the lake calculation. The packet explicitly offers a water calculation on an invented landscape and inspection of saved calculations. Invented input terrain does not make calculated results fictional.

All unfamiliar or late-defined words reported: variant, software agent, Git, Rust, Cargo, packages, terminal, Studio. Each is explained at first introduction in the packet, so these are recorded as unfamiliar reader vocabulary, not actual missing or late definitions. The reader's labeling overstates the timing problem.

Reader verdict: fail because one explicit misconception exceeds the permitted zero, despite 9/10 answers.

## Editorial checks and combined verdict

Controlled vocabulary: pass. “Variant” and “software agent” are defined at first mention with the approved expansions. Other controlled terms are absent from README prose. Raw command/package/path substrings are not prose introductions of CLI or other controlled terms.

README sentence length: pass. Checking the supplied README prose after removing fenced commands and resolving Markdown link labels found no sentence above 25 whitespace-separated words. Table labels and headings are not sentences. The 25-word editorial limit applies to README prose, not reader answers. All three summaries contain exactly five sentences.

All three readers reproduce the three supplied shell commands in order, exactly. This is not evidence that installation or the first study succeeded.

Combined reading verdict: FAIL. Reader f has a misconception, which alone blocks the gate. Reader e additionally flags an undefined noncontrolled word under the rubric's zero-undefined-terms rule. Separate clean-install and first-study results cannot override either reading failure. Reader model mix and isolation are not verifiable from these anonymous response files.

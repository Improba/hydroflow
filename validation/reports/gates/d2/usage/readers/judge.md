# Independent README reading judgment

Judge: GPT-6, in an independent session. I read only README.md, docs/testing.md lines 346-359, rubric.toml, terms.toml, packet.txt and readers d.md, e.md and f.md. Reader model identities and context isolation were not independently verified.

## Criteria and verdict

The rubric awards one point for each substantively complete answer, with no partial credit. Each reader needs at least 8/10, zero explicit misconceptions and no unexplained controlled terms. Five summary sentences are required; coverage of the five expected summary ideas is reported separately because the rubric sets no summary-coverage score threshold. An omission is not an explicit contradiction.

All three readers pass the numerical comprehension threshold with 9/10, five summary sentences and zero explicit misconceptions. Their summaries omit some expected ideas, and each answer 10 is incomplete under the full reference answer. This is a qualified reading-test pass, not evidence that every expected idea was recalled. Clean installation, successful first study, reader-model diversity and provenance remain separate checks. No commands were executed for this judgment.

## Per-answer scores

| Question | D | E | F | Rationale |
|---|---:|---:|---:|---|
| 1 | 1 | 1 | 1 | Engineers, flood spread, depth and arrival are identified. |
| 2 | 1 | 1 | 1 | Ground heights and water entering/leaving over time are identified. |
| 3 | 1 | 1 | 1 | First positive depth on the graph at the initially dry bridge site. |
| 4 | 1 | 1 | 1 | Copy the study, change one input and retain the original. |
| 5 | 1 | 1 | 1 | Published physics supplies results on the user's computer. Each response also explicitly assigns agents a separate evidence-checking role in answer 7. |
| 6 | 1 | 1 | 1 | Recalculation with finer detail, beyond image enlargement. |
| 7 | 1 | 1 | 1 | Water accounting, known cases and agent inspection/instruction checks. |
| 8 | 1 | 1 | 1 | Data sources, assumptions and limits. |
| 9 | 1 | 1 | 1 | Live warnings, safety decisions and legal certification excluded. |
| 10 | 0 | 0 | 0 | See individual completeness findings below. |
| Total | 9/10 | 9/10 | 9/10 | Each exceeds the 8/10 threshold. |

## Reader D

Summary: exactly five sentences. Idea 1 is complete. Idea 2 is absent. Idea 3 includes comparison but omits published physical laws. Idea 4 includes prohibited uses but omits checks and records. Idea 5 includes development status and local execution, but omits the nonhydraulic installation example and fictional mockup data. The depth-averaging limitation is an accurate additional point.

Answer 10 describes calculated bridge depths, a lake on invented terrain, made-up values used to check file storage, and drawings of planned screens. It therefore distinguishes the activities in substance, but does not state that the mockups use fictional data. Under the complete-answer rule, this missing reference-answer element gives 0. The storage description is consistent with a nonhydraulic test and does not claim that its values predict floods.

Explicit contradictions or misconceptions anywhere: none. Unfamiliar or late-defined terms reported: none. Verdict: passes the reading thresholds, with incomplete summary coverage and answer 10.

## Reader E

Summary: exactly five sentences. Idea 1 is complete. Idea 2 is absent. Idea 3 is complete through physics and comparison across sentences. Idea 4 includes prohibited uses but omits checks and records. Idea 5 includes development status and local calculation but omits the installation example and fictional mockup data. The depth-averaging and license statements agree with the README.

Answer 10 names all four available activities and correctly limits the fictional bridge exercise's real-world relevance. It does not explain that the storage test saves made-up values without calculating water, or that the mockups contain fictional data. Those omissions make the answer incomplete. Calling the bridge and lake outputs calculated depths is correct; synthetic inputs do not make those outputs dummy values.

Explicit contradictions or misconceptions anywhere: none. Unfamiliar or late-defined terms reported: none. Verdict: passes the reading thresholds, with incomplete summary coverage and answer 10.

## Reader F

Summary: exactly five sentences. Ideas 1 and 2 are complete. Idea 3 includes published physics but omits comparing alternatives. Idea 4 includes numerical checks and excluded uses, but omits records. Idea 5 includes development status, invented inputs and real-location limits, but does not distinguish the installation test and fictional mockups. The general physics statement is qualified by answer 10's explicit exclusion of the storage test from water calculation, so it is not an explicit misconception.

Answer 10 correctly explains the nonhydraulic installation test, made-up saved values and the limited meaning of completed. It omits the fictional workflow mockups required by the reference answer. It also omits the currently available calculated bridge and lake examples. The omissions justify 0, without implying that the reader denied those capabilities.

Explicit contradictions or misconceptions anywhere: none. Unfamiliar or late-defined terms reported: none. Verdict: passes the reading thresholds, with incomplete summary coverage and answer 10.

## Terminology and example distinctions

The README defines the controlled prose terms variant and software agent at first introduction. Other controlled terms are avoided in explanatory prose. The cli fragments in commands and link paths are identifiers rather than unexplained prose terminology. No controlled-term definition violation was found. All three readers report none. Reader F uses water balance in its own summary without defining it, but that is reader-authored wording, not an unexplained term introduced by the supplied README.

The README clearly separates three categories: the dummy installation test saves synthetic values without hydraulic calculation; the lake and bridge calculate depths using physics with invented inputs; the mockups are drawings with fictional data. None of the readers explicitly collapses these categories. D communicates most of this separation, E leaves the dummy and mockup qualifications implicit, and F accurately explains the dummy but omits the other categories. The rubric's older generic phrase about an example with no hydraulic predictions should apply to the dummy only, not to the calculated lake or bridge.

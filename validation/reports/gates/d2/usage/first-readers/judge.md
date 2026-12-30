# Independent README assessment

Judge: GPT-6, Codex, in a fresh independent judge context. Evidence was restricted to README.md, rubric.toml, terms.toml, packet.txt and reader responses d.md, e.md and f.md. No linked documents, prior reviews, execution results or other files were consulted.

## Criteria and verdict

The rubric requires three independent readers, exactly five summary sentences, at least eight complete answers per reader, zero explicit misconceptions and zero undefined terms. Each question earns either one point for a complete substantive answer or zero. Summary idea coverage is assessed separately; missing information is not automatically an explicit misconception. Reader model identities, their independence and the required small model cannot be verified from these responses alone.

Verdict: the answer-score threshold passes for every reader, but the README comprehension gate does not pass overall. A real late definition, "lake bed", is independently identified by two readers. All summaries omit parts of the specified summary ideas, and all answers to question 10 omit at least one required distinction. Clean installation and successful first-study execution remain separate checks for the parent to perform.

## Answer scores

| Question | Reader D | Reader E | Reader F | Rationale |
|---|---:|---:|---:|---|
| 1 | 1 | 1 | 1 | Engineers, flood spread, depth and arrival are identified. |
| 2 | 1 | 1 | 1 | Ground heights and water entering or leaving over time are identified. |
| 3 | 1 | 1 | 1 | First positive depth at the initially dry bridge site gives arrival. |
| 4 | 1 | 0 | 1 | D and F preserve the original and change one input in a copy. E does not say to make or change a copy. |
| 5 | 1 | 1 | 1 | Published physical laws and the user's own computer are specified. Each response also explicitly assigns the numbers to physics in question 7. |
| 6 | 1 | 1 | 1 | A new calculation with finer local detail is required. |
| 7 | 1 | 1 | 1 | Programs check water accounting and known cases; agents inspect evidence and try instructions. |
| 8 | 1 | 1 | 1 | Sources, assumptions and limits are specified. |
| 9 | 1 | 1 | 1 | Live warnings, safety decisions and legal certification are excluded. |
| 10 | 0 | 0 | 0 | D describes file-saving practice and fictional screens but does not state that the dummy's numbers are synthetic and nonhydraulic. E similarly leaves the dummy's special status implicit; its general real-flooding limitation is insufficient to identify that distinction. F describes the executable dummy and lake but omits the fictional workflow mockups and does not explicitly identify the dummy's lack of hydraulic predictions. |
| Total | 9/10 | 8/10 | 9/10 | All meet the eight-answer threshold. |

Question 10 is graded against the existing rubric's full requirements, while allowing the README's additional calculated bridge and lake exercises. Their invented inputs do not make their calculated depths dummy outputs.

## Reader D

Summary: exactly five sentences. Idea 1 is complete. Idea 2, the required land and water inputs, is absent. Idea 3 is complete across sentences 2 and 3. Idea 4 is partial: prohibited uses are covered, but checks and records are absent. Idea 5 is partial: development status appears, but the local nonhydraulic dummy and fictional mockups do not. Local physics calculations in sentence 3 do not establish the dummy distinction.

Explicit key-idea contradictions or misconceptions anywhere: zero. The bridge depths are correctly described as calculated, the lake as a calculation, and the planned screens as made-up values. The test-study purpose is correctly identified as checking file storage, but its nonhydraulic outputs remain implicit.

Terminology: D reports "lake bed" as used before definition. This is correct: the phrase appears in "Calculate a lake at rest" before its definition in "Try a water calculation". This one confirmed late definition prevents a zero-term result.

Individual verdict: answer score passes; complete summary coverage and the terminology gate do not.

## Reader E

Summary: exactly five sentences. Idea 1 is complete. Idea 2 is absent. Idea 3 is absent: the summary gives neither published physical laws nor comparison of alternatives. Idea 4 is partial: prohibited uses are covered, but checks and records are absent. Idea 5 is partial: development status appears, but the dummy and mockups do not.

Explicit key-idea contradictions or misconceptions anywhere: zero. Saying invented examples do not predict real flooding is compatible with calculated hydraulic results on invented terrain. It does not assert that the lake and bridge lack physics calculations. However, the response does not clearly distinguish a nonhydraulic dummy from calculated examples with synthetic inputs.

Terminology: E reports "lake bed" and "Studio". The lake-bed late definition is confirmed. Studio is named before the later explicit word "application", but its initial sentence already explains that it opens in a browser and calculates locally. Treat Studio as a reported reader difficulty, not an additional confirmed missing functional definition. The confirmed lake-bed issue alone fails the zero-term gate.

Individual verdict: answer score passes exactly at the threshold; complete summary coverage and the terminology gate do not.

## Reader F

Summary: exactly five sentences. Ideas 1 and 2 are complete. Idea 3 is partial: physical laws appear, but comparison of alternatives does not. Idea 4 is partial: prohibited uses appear, but checks and records do not. Idea 5 is partial: development status appears, but the dummy and fictional mockups do not.

Explicit key-idea contradictions or misconceptions anywhere: zero. The response distinguishes running a made-up test study from a lake calculation and saved depths, but omits both the bridge exercise and the fictional mockup workflow. Calling the lake "fictional" is not itself a misconception because its landscape is invented and the response still calls it a calculation.

Terminology: F lists "variant" and "software agent" under terms introduced before definition. Both are actually defined at their first substantive mention in the README, so these are two false-positive terminology reports. F does not report the genuine lake-bed late definition. This is a terminology-reporting error, not a contradiction of a key project idea. No additional undefined controlled term is demonstrated by F.

Individual verdict: answer score passes; complete summary coverage and accurate terminology reporting do not.

## README terminology and command transcription

The controlled prose terms "variant" and "software agent" have the approved first-mention definitions. Other controlled terms are avoided in explanatory prose; command names, package names and link paths are literal identifiers, not introduced prose terminology. The confirmed uncontrolled late definition is "lake bed". No further definite terminology failure was established from the allowed evidence.

All three readers reproduce the three README shell commands in the correct order with matching text. This verifies transcription only. It does not establish a clean installation, successful execution, sentence-length compliance or any other command-based check.

# Independent README reading assessment

Scope: the supplied packet, verbatim responses a.md, b.md and c.md, rubric.toml, terms.toml and the “Reading the README” section of docs/testing.md only. No links followed, builds run or installation attempted. This judge is separate from the readers.

## Scores

| Reader | Correct answers | Missed questions | Explicit misconceptions | Summary sentences |
|---|---:|---|---:|---:|
| A | 10/10 | None | 0 | 5 |
| B | 9/10 | 10 | 0 | 5 |
| C | 10/10 | None | 0 | 5 |

All three meet the numerical threshold of at least eight answers and zero explicit misconceptions. These are reading scores, not an overall validation pass.

### Reader A

Questions 1 through 10 receive one point each. Question 10 identifies the fictional file-handling study and distinguishes it from the calculated lake depths and fictional workflow drawings. In substance, the fictional file-handling description conveys the purpose and limit of the first example, although “no prediction” is not stated explicitly.

The five-sentence summary accurately covers audience, purpose, local/offline advance studies, comparisons, finer calculations, depth averaging, development status and excluded decisions. It omits the inputs, published physical laws, checks and records, and the synthetic installable example and fictional mockups from the rubric's expected summary ideas. Those omissions are not explicit contradictions and do not subtract from the ten-question score.

The reader flags “lake bed” as introduced before its definition. This is correct: it appears in the second Try it item and is defined under Try a water calculation. It is not a controlled term in terms.toml.

### Reader B

Questions 1 through 9 receive one point each. Question 10 receives zero because it does not say that the first saved test study uses made-up numbers and makes no hydraulic prediction. The imaginary lake and fictional workflow descriptions do not establish that limit for the separate first example. This is an incomplete answer, not an explicit misconception.

The five-sentence summary accurately covers purpose, audience, comparison, development status, local physics calculations, depth averaging, arrival uncertainty and excluded decisions. It omits study inputs, checks and records, and the synthetic installable example and fictional mockups from the expected summary ideas.

The reader correctly flags the same late definition of “lake bed”. It is not controlled by terms.toml.

### Reader C

Questions 1 through 10 receive one point each. Question 10 explicitly distinguishes the non-predictive file-saving example, physics lake calculation, Studio inspection and fictional planned screens.

The five-sentence summary accurately covers purpose, audience, inputs, local physical laws, development status, records, offline use and excluded decisions. It omits comparison of alternatives, checking procedures, and the synthetic installable example and fictional mockups from the expected summary ideas.

The reader reports no unfamiliar or late-defined terms. The packet nevertheless contains the late definition of “lake bed” identified by A and B. Familiarity is subjective, so this is not a substantive misconception, but the report does not capture that editorial issue. The term is not controlled.

## Terms and grading caveats

No undefined or late-defined controlled term was identified in the supplied README prose. “Variant” and “software agent” are defined at first use. “Lake bed” is a non-controlled late definition and should be tracked separately from the controlled-term requirement. CLI appears inside command paths and link targets, not as unexplained explanatory prose; this assessment does not treat literal paths as vocabulary introductions.

The rubric's question 10 and fifth summary idea predate the packet's explicit four-way distinction between file-saving test, physics lake calculation, Studio and mockups. The presence of genuine calculated lake depths is not a misconception. The first example still uses synthetic values and supplies no hydraulic predictions, so that distinction remains relevant when grading completeness. A receives substantive credit for its fictional file-handling description; under a stricter requirement for an explicit no-prediction statement, A would score 9/10 and still meet the threshold. B is scored conservatively because neither synthetic values nor the no-prediction limit is attached to its test study.

For question 5, all readers identify physical laws and local calculation; their question 7 answers explicitly reserve numerical production for the physics calculation. Thus none loses a point for not repeating agent independence in question 5.

The rubric supplies expected summary ideas but no separate numerical summary threshold. The five-sentence requirement is met by every reader; omissions are recorded above rather than converted into extra question deductions. No sentence-length audit is claimed here. The supplied response texts do not independently establish reader model identities, fresh-context isolation or the required two-main-model/one-small-model composition.

## Separate pending installation check

All three readers reproduce the same three shell commands, exactly and in the packet's order. Quoting them is not execution evidence. Clean installation and successful completion of the first study remain pending separate checks under docs/testing.md and the rubric. This report does not certify either check and makes no overall gate-pass claim.

## Follow-up assessment of installation evidence and reading decision

This section supersedes the pending installation status above for the first synthetic study only. It follows a read-only review of install.json, the d/e/f transcripts and captured commands, check.py and try.sh. This judge did not execute those scripts, rerun builds or independently rehash the saved result files.

Reported session setup maps A to d (gpt-6.3-astra), B to e (gpt-6.2-sol), and C to f (gpt-6-luna). The coordinator reports fresh fork contexts instructed to read only the packet and no other material, and explicit owner approval of instruction-based tester isolation. Those are reported procedural facts, not facts independently established by the transcripts. No operating-system isolation of the reading agents is claimed. Container isolation described below concerns command execution only. The supplied model labels alone do not independently establish the required main/small model classification.

Observed evidence is consistent across all three installation sessions:

| Reader/session | Commands | Transcript outcome | Reported verified artefacts |
|---|---|---|---:|
| A/d | Three exact packet commands, in order | Three successes, completed first study | 16 |
| B/e | Three exact packet commands, in order | Three successes, completed first study | 16 |
| C/f | Three exact packet commands, in order | Three successes, completed first study | 16 |

Each transcript identifies commit 1c5d7f64a9817d02b3e9a84aebd9576425b21145, prints the clean-checkout preflight and Rust 1.93.1, and records a distinct completed run. install.json records distinct container IDs, the same pinned image, matching study hashes and identical field hashes for the three trials. Its zero exit-code entries are generated constants after assertions, not independently captured numeric exit-status files; the shell runner's failure handling and success lines provide the supporting command-success evidence.

The inspected runner creates a new container with networking disabled, copies the source into a temporary repository, asserts clean Git status and absent target and .work directories, and runs the canonical README commands. It supplies the existing toolchain and vendored source dependencies through read-only mounts and creates a fresh Cargo directory. Consequently, these are clean project builds and first runs in prepared offline Linux environments. They do not test installing Git, Rust or C tools, fetching dependencies over the network, or starting from an entirely unprepared machine.

The inspected checker verifies command equality, transcript markers, completed state and matching commit, resolved-study equality, manifest equality and artefact hashes. It also checks distinct container/run identifiers and matching fields across trials. install.json reports that these checks succeeded. This review establishes the consistency of the supplied records and checking logic; the judge has not independently reproduced the checker or inspected every underlying artefact.

Decision: all three readers pass the numerical reading threshold with zero explicit misconceptions, and the supplied harness evidence supports successful clean installation and completion of the first synthetic study for each reader under the prepared-container conditions. Five-sentence summaries and controlled-term requirements remain satisfied as assessed above. The non-controlled late definition of “lake bed”, summary omissions, question-10 interpretation and reported rather than independently verified reader setup remain caveats. Sentence-length checking and model-category verification are not certified by this review. No broader scientific, Studio, lake-example or overall project gate validation is implied.

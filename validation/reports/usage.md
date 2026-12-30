# Public Studio assessment, 30 December 2026

**Failed. D2-11 remains open.** Both batches ran on the clean checkout
`b495ae7c6f7687ac6a1e8218ef34087bcea38523`. The [first](gates/d2/usage/baseline.md)
and [second](gates/d2/usage/round-two.md) assessments remain separate.
This is development evidence from agents. Human usability is unknown.
The D2 gate has not started. No reserved task was used.

| Independent batch | Successes | Verified decisions | Incomplete attempts | Wrong readings recorded | Unhandled console errors |
|---|---:|---:|---:|---:|---:|
| [A, study and results](gates/d2/usage/round-three-a.md) | 20/27 | 369 | 6 | 0 | 0 |
| [B, diagnosis and recovery](gates/d2/usage/round-three-b.md) | 23/27 | 331 | 3 | 0 | 0 |

## Findings

- Both main models completed the README workflow three times each. They
  succeeded in all 18 A positions and 17 of 18 B positions. The small
  model succeeded in 2 of 9 and 6 of 9 respectively. A zero count of
  wrong readings does not establish correct interpretation where the
  archive required for scoring is missing.
- **Blocking, test channel.** Seven tool requests by the small model
  were rejected before browser dispatch, in A08, A16, A25 to A27,
  B16 and B18. Each ended the attempt with an execution error. None
  of the replies was used. This does not demonstrate access to files.
- **Blocking, missing evidence.** A07 submitted nulls after scrolling
  the README without producing the original run. B17 submitted an
  incomplete response from bed declaration without the corrected run.
  Both remain unverifiable. A response alone cannot establish completion.
- **Disruptive, navigation.** A09 abandoned the first study. B13 used
  all 30 gestures without completing terrain recovery. Five other main
  model attempts at recovery succeeded. No individual row was retried.
- The [review evidence](gates/d2/usage/review/README.md) and software
  checks are independent of this verdict. Earlier wrong readings remain
  in their original reports. Changes between assessments included both
  UI changes and test apparatus repairs, so causality is unresolved.

## Verification and retention

Each batch used three repetitions per mission and model. Each isolated
tester in the [runner](../usage/runner.md) received the common guide, the assignment, fresh image,
the tester's own previous responses and applicable file chooser labels.
The trusted coordinator checked the file isolation challenge separately
for all three models. It retained session identifiers and response
digests and sealed progress between complete attempts only. Local replay
verified the 54 scores and 700 decisions against the recorded evidence.
The seven rejected requests are outside that decision count.

The linked batch reports contain the compressed Chrome trace hashes.
The matching decision archives on the reference machine have SHA-256
`7801b7cfcc235adddcab7e3d296fe718100bd4e3c7533e0812e6e7963d657bef`
for A and `336a19a134172c7b7fb9dca2f34b89d0b251c42049cc42ba481d4e026a347d79`
for B. Each archive set passed its complete checksum manifest.

## Coordinator decision before any further measurement

[D2-11](../../docs/plans/d2.md#d2-11-usability-runs-fixes-and-guides)
requires fresh public attempts after corrections. The three public
assessments were development checks. None was a clean gate including
reserved tasks. The [mandatory-case rule](../../docs/plans/conventions.md)
allows one bounded correction and one retry after a mandatory gate
failure. That allowance remains unused. A failed gate retry stops
dependent work and requires informing the owner.

Limit this development correction to one transport design, one unrelated
multi-step capability test and one fresh public series conditional on
a successful test and new independent approval. Keep the existing panel,
scoring, budgets, strict rejection, answer vocabulary and all failures.
The design must remove ambiguity about who performs gestures and how a
tester stops without answers. No task hints or repairs to replies are
permitted. If the channel check fails or the new public evidence still
fails, stop dependent qualification and report the obstacle. Do not
repeat unchanged attempts or use the holdouts for development.

# Public Studio assessment, 30 December 2026

**Failed. D2-11 qualification stopped.** The final bounded development
series ran on clean revision `f6480130b1322aabd3ef96a88d092019b5c91a5a`.
The [third assessment](gates/d2/usage/round-three.md) records the stopping
rule and links to the earlier failures. These are agent observations.
Human usability remains unknown. No D2 gate attempt or reserve task was used.

| Independent batch | Successes | Verified decisions | Unverifiable | Wrong readings | Unhandled console errors |
|---|---:|---:|---:|---:|---:|
| [A, study and results](gates/d2/usage/round-four-a.md) | 22/27 | 307 | 4 | 1 | 0 |
| [B, diagnosis and recovery](gates/d2/usage/round-four-b.md) | 23/27 | 305 | 3 | 0 | 0 |

## Findings

GPT-6.2 Sol and GPT-6.1 Terra completed every public task three times
each, including the README workflow. GPT-6 Luna completed 4/9 in A and
5/9 in B. The following nine failures all occurred on that small model.

- **Blocking, interpretation.** In A26 the copy was A and the original B.
  The comparison correctly displayed B minus A as +0.138525594 m. The
  response identified the original as worse but reported +0.14 m when
  asked for copy minus original. Subtracting the archived peaks in the
  requested order and rounding once gives −0.14 m. A sign error fails
  the assessment even when every main-model attempt succeeds.
- **Blocking, channel.** A07, A08, A09, A27 and B18 produced prohibited
  tool events. The coordinator rejected each reply before browser dispatch.
  All five are execution errors. A rejection alone supplies no evidence
  of file access. This channel remains unsuitable for qualification.
- **Blocking, evidence.** B16 and B17 submitted without the required
  completed, corrected terrain run. Neither answer could be verified.
- **Disruptive, navigation.** B27 exhausted its 15 actions on bed
  provenance. Retain the failure even though the other eight passes
  for that task succeeded.

## Verification and next action

A separate, unrelated screen exercise and three file-isolation challenges
passed before the [live assessment](../usage/runner.md). The screen exercise
could not predict compliance over a complete task. Each browser attempt
received a fresh session. Each decision used only the current screenshot,
assignment, the tester's previous replies, neutral response instructions
and available chooser labels. The panel and scorer were unchanged.

The local audit replayed 54 scores and verified 612 decisions against the
Chrome traces. Rejected calls are separate from that count. Four sealed
checkpoints and both archive manifests verified. The batch reports record
the compressed trace hashes. Decision archive SHA-256 values are
`bf94b53ed5c7b22f2be4c44e9696e5cb29426d5b9e0212b674d080c51f319d8b`
for A and `c292581d018b40b46d133b97d2125496961aefd7f4ccef428d63750b65b6f0ce`
for B.

Keep the reserve sealed and the D2 gate closed. The owner was notified.
Show the study names and subtraction order beside the readings and test
both orders against archived peaks. Software checks alone cannot close
this finding. Require a substantive channel correction and an independently
reviewed, bounded plan before collecting any new public evidence. Keep
the panel, isolation, scores, thresholds and earlier failures. The
[gate retry](../../docs/plans/conventions.md#3-phase-gates) remains unused.

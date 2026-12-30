# D2-11 root README review

Six isolated agent sessions read two successive versions. Each round used GPT-6.2 Sol (D),
GPT-6.1 Terra (E) and GPT-6 Luna (F) at medium reasoning effort. Separate GPT-6 Astra
judges evaluated the responses without installation logs or earlier judgments. See
[the reading rules](../../../../../docs/testing.md#reading-the-readme) and the
[fixed rubric](../../../../usage/readme/rubric.toml). Neither the rubric nor its
score threshold changed. Summary omissions are recorded separately from contradictions.

| Revision | D, E, F out of 10 | Explicit misconceptions | Clean installs | Verdict |
|---|---|---|---|---|
| `14e07b9` | 9, 8, 9 | 0 | [3/3](first-readers/install.json) | [Revise](first-readers/judge.md). Two readers flagged “lake bed” before its definition. |
| `44b6074` | 9, 9, 9 | 0 | [3/3](readers/install.json) | [Pass](readers/judge.md). No unexplained controlled term. |

The revised README defines lake bed on first use and explains why saving invented
values tests the installation. Calculations on invented lake and bridge inputs
are separate from both that storage exercise and the fictional design screens.
All three final readers gave incomplete answers to question 10. None earned credit
for it. The omissions matter for onboarding, even though all three cleared 8/10.
The earlier rubric's example without hydraulic predictions describes the storage
test. It does not cover the later lake and bridge calculations.

## Evidence and limits

The [initial](first-readers/packet.txt) and [revised](readers/packet.txt) packets
contain the respective README and the same assignment. Each reader had a new
ephemeral working context with tools disabled and no repository access.
The recorded probes answered the arithmetic control correctly without reading the
isolation marker. Session files list model identities and log digests. Reader
responses and probe outputs are retained, without private transcripts or markers.

The coordinator ran the commands from each reader's shell block unchanged in its
own fresh, network-disabled Linux container with the locked sources available.
The [installation harness](../../d0/usage/try.sh) and [checks](../../d0/usage/check.py)
used a fresh checkout and empty build cache per reader. Only the checker's output
directory changed. Each final installation produced a distinct completed archive.
The checks verified the resolved study, all 16 files per archive and identical
field hashes. These are storage results. They establish neither hydraulic accuracy
nor the experience of people following the instructions on their own machines.

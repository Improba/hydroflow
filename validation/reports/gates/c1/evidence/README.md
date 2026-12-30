# C1 campaign acceptance

The [measured revision](revision.txt) is the merged application after C1-5.
The subsequent reading corrections change prose only. Use a full checkout
including that revision and the reader revisions for the audit.

## Clean replay

On the Linux reference machine, start a clean clone under `.work/gate-clone`.
Use [the basin inputs](../../d1/basins/README.md), registered terrain cache
and [local scheduler setup](../scheduler/README.md). Check the basin fixtures,
then run the commands below in sequence. Save the generated standard report
and pairs before restoring the original tracked standard report from the
measured revision. Verify a clean working tree before each profile.

```sh
CARGO_BUILD_JOBS=6 CI_BUDGET_FACTOR=6 scripts/ci.sh
HYDROFLOW_A12_OUTPUT=.work/pairs.json scripts/validate.sh standard
scripts/validate.sh logiciel
```

- [Basin check](basins.log) and [local checks](checks.log) passed. Smoke took
  11.754 s. The local timing multiplier did not change GitHub timeouts.
- [Standard output](standard.log) records all 29 ready cases passing. The two
  drafts carry no pass claim. The [scientific report](standard.json) matches
  [D1](../../d1/evidence/standard.json) for engine digest, locked cases, case
  identities, metrics, thresholds and verdicts. The [paired convergence
  report](pairs.json) also matches. This establishes regression coverage only.
- The [software report](software.log) completed in 266.510 s against a
  900 s target. It records build hashes, fixture hashes, six verified runs,
  per-entry cost and archive identities. The [console](software-console.log)
  records the integration steps. Machine-specific checkout prefixes in logs
  are replaced with `<clone>`. The software report keeps its original bytes
  and paths relative to `validation/reports/`.
- CLI, HTTP and MCP each completed the same pair in order with a cap of one.
  Each entry agreed across adapters for resolved study and field inventory.
  Two threads per run give twice the elapsed seconds in allocated thread-seconds.
  A malformed second input prevented dispatch. The local copied replay is
  checked by `rejects_bundles_then_validates_campaign_archives_and_replays_a_copy`
  in the local checks. See the [campaign guide](../../../../../docs/guides/campaigns.md).
- [Slurm machine record](slurm.json) covers a single local node, one verified
  two-entry job, a separate cancelled held job, rejection of changed input,
  detection of missing and changed outputs with the sibling preserved, and a
  copied replay matching 13 field chunks. The array took 4.388 s, the
  workflow 8.112 s and the software profile's full scheduler step 188.107 s.
  See also the [12-task scale replay](../dispatch/extended.json).
  No site cluster was used.

Run `python3 -B validation/reports/gates/c1/evidence/audit.py` at repository
root. Two deliberate substitutions were rejected, a failed replay flag
and a duplicate CLI row in place of HTTP. An initial audit assumed that
the two reports' lock fields identified the same file. They identify
`Cargo.lock` for the scheduler and `validation/cases.lock` for science.
The audit now hashes both Git objects separately at the measured revision.

## README sessions

The [reading protocol](../../../../../docs/testing.md#reading-the-readme)
and frozen [rubric](../../../../usage/readme/rubric.toml) were unchanged.
Each round used GPT-6.2 Sol (d), GPT-6.1 Terra (e) and GPT-6 Luna (f) at
medium effort. Each judge was a different fresh GPT-6 Astra session at
medium effort. The coordinator supplied the reader instruction, ten questions,
exact README and request to quote the three commands in order. Readers
received no answer key. Each judge saw only the relevant responses and
packet with the grading instructions.

| Round | Reading evidence | Installation evidence | Disposition |
|---|---|---|---|
| Initial | [Judge](initial/judge.md) | [Checks](initial/install.json) | Fresh native agents flagged unfamiliar wording. The text was simplified. |
| Revised | [Judge](readers/judge.md) | [Checks](readers/install.json) | Fresh native agents passed comprehension. These first two rounds retained tools to open their packet and are diagnostic only. |
| First isolated run | [Judge](blind/judge.md) | [Checks](blind/install.json) | The small reader grouped actual computed lake values with fictional screens. Another reader flagged the word “scenario”. |
| Corrected isolated run | [Judge](verified/judge.md) | [Checks](verified/install.json) | All three scored 10/10 with five sentences each and zero misconceptions. The judge verified definitions at first use, including the two words reported by f. |

The initial session names were `c1_read_d`, `c1_read_e`, `c1_read_f` and
`c1_judge`. The second group used `c1_revised_` with suffixes `d`, `e`,
`f` and `judge`. All native sessions started with no inherited conversation.
The independent technical reviewer requested a verifiable tool restriction.
Both isolated rounds therefore used the [documented command](../../../../../docs/testing.md#isolated-session)
with Codex 0.178.0-alpha.5 in empty directories, ephemeral read-only sessions,
no shell, unified execution, images, apps, web, project instructions or
delegation, and no user configuration. Every model first answered a separate
arithmetic and inaccessible-file probe. A random value was present outside
the reader directory and absent from the model input. Each probe returned
exactly `391 INACCESSIBLE`. New sessions then received only the packet on
standard input. The [first](blind/sessions.json) and [final](verified/sessions.json)
records include model and log hashes. Responses, packets and probe outputs
are adjacent to each judgment. The judges were `c1_strict_judge` and
`c1_verified_judge`.

The [installation harness](../../d0/usage/try.sh) compared each reader's
three commands with the corresponding README. It ran those commands in
a separate empty Linux container without network access, with immutable
toolchain and dependency sources. The [checker](../../d0/usage/check.py)
was pointed at each round's output. Each installation built the application,
validated and ran the exercise, and verified 16 files. These are coordinated
executions of the readers' instructions. The readers had no shell in the
two isolated rounds.

## Resource inventory

[Preview](pre-apply.log), [removal](cleanup.log) and [final inventory](clean-after.log)
show seven Slurm resources removed and zero remaining candidates. Checkout
prefixes are shortened to `$WORKSPACE`. The closure explains retained items.

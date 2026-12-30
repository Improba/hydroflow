# D1 first reading and clean installation

The [unchanged rubric](../../../../usage/readme/rubric.toml) predates the guide.
The test uses isolated agent sessions. It cannot measure human usability.
Each trio uses GPT-6.2 Sol, GPT-6.1 Terra and the smaller GPT-6 Luna in that order.
Each reader received the rubric's reader instruction, a request to quote the
three commands, the numbered questions without answers and the README.
No other project content was supplied.

## Revisions and failed attempts

- At `7f3dc7b`, readers D to F flagged packages, compiling C programs,
  variant and software agent. The last two already had inline definitions.
  We explained the build steps before running an installation.
- At `c399fa1`, [G to I](responses.md#reader-g) ran all commands successfully.
  A separate GPT-6 Astra session graded 10, 6 and 7. H missed questions 3, 5,
  9 and 10. I missed 3, 5 and 10. All three produced five sentences without
  contradictions or unexplained terms. We made the first crossing of zero
  explicit, identified the source of the numbers and grouped the exercises.
- At `bc3faec`, [J to L](responses.md#reader-j) flagged Linux among the build
  terms before installation. We explained it at first use.

## Decision at 4438cdd

A fresh GPT-6 Astra judge approved all [three replies](responses.md#reader-m).
All three summaries had five sentences covering purpose, audience and limits.
No misconceptions or late definitions. No question, threshold or accepted
answer changed.

| Reader | Container slot | Score | Missing detail | Unfamiliar terms |
|---|---|---|---|---|
| M | d | 9/10 | Q10, the saved example cannot predict floods | None |
| N | e | 9/10 | Q10, same omission | None |
| O | f | 9/10 | Q4, preserving the original | Eleven, all explained at first use, listed in the response |

All three supplied the exact same three commands. The coordinator ran them
separately with the [existing offline harness](../../d0/usage/try.sh).
The [records](install.json) show three distinct containers and run IDs,
identical resolved studies and identical field digests. The verifier compared
every published file in the inventory to its recorded hash. These Linux
tests start with a compiler, Git, Rust 1.93.1 and locked sources already
available. They cover neither downloading prerequisites nor a field prediction.

## Reproduction

Follow the [D0 preparation](../../d0/usage/README.md) with a clean shallow
checkout of `4438cdd3f27b9768db3b50f55c6b323fb138980f` in `.work/source`.
For the packet append the following line to `reader_instruction`, a blank
line, then one line per question (`id. question`), a blank line and the README.

```text
Also quote the three shell commands from Try it in order, exactly as written, for a clean installation check. Your commands will be executed in an isolated Linux container.
```

Pass each reader's commands as three arguments after the slot letter.
Use the same [checker](../../d0/usage/check.py) with the output redirected to D1.
From the repository root in a disposable checkout, run

```sh
sed 's@gates/d0/usage@gates/d1/usage@' validation/reports/gates/d0/usage/check.py >.work/check.py
python3 -B .work/check.py
```

New run and container IDs will differ.

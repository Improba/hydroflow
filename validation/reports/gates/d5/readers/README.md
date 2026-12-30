# Reading and running the first study

Three readers received the [same packet](packet.txt) from `1c5d7f6`.
The [rubric](../../../../usage/readme/rubric.toml) and the
[controlled terms](../../../../usage/readme/terms.toml) were fixed
before the trial. A fresh gpt-6-astra judge recorded
[the scoring and installation review](judge.md).

| Reader | Model | Questions | Misconceptions | Installation ID | First study |
|---|---|---:|---:|---|---|
| [A](a.md) | gpt-6.3-astra | 10/10 | 0 | d | completed |
| [B](b.md) | gpt-6.2-sol | 9/10 | 0 | e | completed |
| [C](c.md) | gpt-6-luna | 10/10 | 0 | f | completed |

Each reader used a separate fresh context and received instructions
to open only the packet and follow no links. The owner authorized
instruction-based isolation. There was no OS access restriction specific
to the packet. The responses were saved after each initial answer.
The coordinator reports the models and session setup. The judge did
not independently observe those settings.

The readers supplied the three commands in order. The coordinator
passed them to the [D0 runner](../../d0/usage/try.sh), which compared
them with the README and ran each set in its own clean offline Linux
container. The temporary wrapper selected the lot label, six CPUs and
the local source directory. The [D0 checker](../../d0/usage/check.py)
wrote the [installation results](install.json) here. Each study has
16 verified artefacts. This exercises the synthetic file-saving example.
It does not qualify desktop packaging or the Studio.

All three readers met the reading threshold. Two flagged the late
explanation of “lake bed”, outside the controlled list. One omitted
the synthetic nature of the first study. The rubric predates the separate
lake calculation. Keep these details for the next README revision and
repeat the reading test if that text changes.

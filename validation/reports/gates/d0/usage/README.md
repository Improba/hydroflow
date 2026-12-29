# Clean installation and first study

[Initial reading](initial/README.md) led to clearer build instructions and
a verifiable clean-start record. The original expectations were fixed at
`5ed7106` before the install instructions. The revision retained the
[rubric](../../../../usage/readme/rubric.toml) and
[controlled terms](../../../../usage/readme/terms.toml).

## Method

Three fresh agents received a packet containing only the reader instructions,
the questions without answers and the root README at `0d410e8`. Each supplied
three literal commands to the [runner](try.sh). The runner rejects any
deviation and starts a distinct disposable Linux container with the
`project=hydroflow` and `lot=logiciel` labels and no network. The local image
is the pinned ID of `node:24.21.0` with Git and a C compiler. It uses a
read-only Rust 1.93.1 toolchain and the locked source packages prepared
offline. No host build directory, Cargo home, credentials or binaries from
the project enter a container. The test starts with prerequisites installed.
It does not cover installing Rust or fetching packages from the internet.

The runner requires an empty results directory, creates fresh Cargo and
repository directories and copies a clean, shallow checkout. It checks Git
status and absence of `target` and `.work` before invoking the first command.
A new container ID, toolchain and preflight are recorded for each reader.
The [checker](check.py) requires three successes per container, verifies
saved manifests against standard output and recomputes the study and file
digests. It requires distinct run IDs and equal study and field hashes.

## Replay

From a clean checkout of this report with Rust in the default rustup location
and all dependencies available locally, prepare the archived revision.

```sh
mkdir -p .work
git clone --no-local --no-checkout . .work/source
git -C .work/source checkout --detach 0d410e8
git -C .work/source remote remove origin
cargo vendor --locked --offline --versioned-dirs .work/vendor >.work/vendor.toml
sed 's@^directory = .*@directory = "/vendor"@' .work/vendor.toml >.work/offline.toml
```

Construct `.work/reader.txt` with the literal `reader_instruction`, a newline,
each question prefixed with its decimal ID and `. ` on its own line, a blank
line and the complete README, using UTF-8. Use the README from `.work/source`.
Supply the packet to each new reader, keeping the grading material private.
Run `validation/reports/gates/d0/usage/try.sh` with the reader ID (`d`, `e`
or `f`) and each command as a separate quoted argument. The archived runner
differs from the temporary harness only in its relative path to the root and
line wrapping. Run `python3 -B validation/reports/gates/d0/usage/check.py`
in a disposable checkout of this report to regenerate the installation
record. The README in that checkout must match the one under test.

## Results

An independent gpt-6.1-sol judge in a fresh context graded the
[responses](responses.md) and checked the [installation evidence](install.json).
The minimum is 8/10 per reader, five summary sentences, no misconceptions,
no undefined controlled terms and separate successful installation and first run.

| Reader | Correct answers | Score | Sentences | Misconceptions | Clean build | First run |
|---|---|---|---|---|---|---|
| D, gpt-6.2-sol | 1 to 9 | 9/10 | 5 | 0 | pass | pass |
| E, gpt-6.1-terra | 1 to 9 | 9/10 | 5 | 0 | pass | pass |
| F, gpt-6-luna | 1 to 9 | 9/10 | 5 | 0 | pass | pass |

Q10 was incomplete in each numbered answer. D and E left the limitations
of the example to their summaries. F omitted the fictional screens. All
summaries covered purpose, audience and limits. Both controlled terms in
prose are defined at first use. D flagged “flood scenario”, “terrain” and
“river bed” for editorial follow-up. E reported no late definitions. F
recognised the definitions of variant, software agent, Git, Rust, Cargo and
terminal. The static checks also passed. All three readers passed.

All three builds began in clean containers with prepared prerequisites.
Each validation returned the intended study, each run completed and each
archive passed 16 file checks. The command guard rejected a deliberately
different command and the checker refused to run with assertions disabled.

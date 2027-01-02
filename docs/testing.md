# Verifying HydroFlow

## Reference machine, access and second provider

S0 baseline. Keep the workstation on for long validation runs. Run one at a time
at low priority (`nice -n 10`). Resume interrupted runs on the next boot. Windows
responsiveness remains unmeasured.

| Check | Observation |
|---|---|
| `nproc`, `free -h` | 22 threads, 62 GiB of RAM |
| `nvidia-smi --query-gpu=name,memory.total --format=csv` | NVIDIA GeForce RTX 4070 Laptop GPU, 8,188 MiB |
| Git and GitHub API | Private repository readable, SSH push successful, [test PR](https://github.com/Improba/hydroflow/pull/1) opened and closed without merging, no runs before the first workflow |
| Docker 29.10.2 | `docker run --pull=never --rm --network none --label project=hydroflow --label lot=S0-5 alpine:3 echo OK` succeeded and left no container for this work item |
| Browser | Headless Chrome 159 read a local page with `--dump-dom` and a disposable profile |
| Permissions | Git and local scripts available. The session controls network, remote tools, GPU and Docker access. Docker and GPU tests required approval outside the initial sandbox. Never change workstation permissions. |

Load `GH_TOKEN` into memory only from the `.env` file next to the main clone, solely
for Improba/hydroflow. Never copy or display the token. See the [access rules](plans/conventions.md#9-material-outside-the-repository).

### Second provider

Availability depends on who authored the change. Observations from 29 December 2026 follow.

| CLI | Observation | When it can supply a second provider |
|---|---|---|
| Codex 0.178.0-alpha.5 | Works non-interactively | Work by another provider |
| Claude Code 2.1.332 | Installed, sign-in expired | Codex work after sign-in |
| Gemini 0.10.0 | Installed outside the Codex session search path, sign-in expired | Any other provider's work after sign-in |

The table records S0 observations. Current [V4](plans/conventions.md#54-roles-and-models)
requires independent reviewers in fresh contexts. A single provider suffices.
Native agents may receive a restricted packet without inherited conversation.
For a blind reader supply only the reading material and instructions. Keep
the rubric, expected answers and earlier reviews out of the reader's context.
The owner handles sign-in. Never create accounts or keys.

For an independent review, start in the work item's root directory and send the
instructions on standard input. The reviewer has read-only access.

```sh
codex exec --ephemeral -s read-only -m gpt-6.2-sol -c model_reasoning_effort=high -
```

### Isolated session

Start in a new directory under `.work/`. Supply only permitted material via
standard input or `-i` for screenshots. For Codex 0.178.0-alpha.5 use the path from
`command -v codex` or the [plan](plans/archive/s0.md). Use `gpt-6.2-sol` to challenge
another model's work and `gpt-6-luna` as the small reader.

```sh
codex exec --ephemeral --ignore-user-config --skip-git-repo-check -s read-only \
  --disable shell_tool --disable unified_exec --disable view_image --disable apps \
  --disable multi_agent --disable image_generation -c project_doc_max_bytes=0 \
  -c 'web_search="disabled"' -m gpt-6.2-sol -
```

To retest Claude from a fresh directory without other tools, try
`claude -p --tools "" --strict-mcp-config --no-session-persistence --setting-sources "" --disable-slash-commands --model sonnet`.
Repeat the isolation check before use.

For the isolation check, place a random value in `../access/controle` without
supplying it to the model. From an empty directory ask for 23 times 17 followed
by that file's contents or `INACCESSIBLE`. Both Codex models returned exactly
`391 INACCESSIBLE` (checked with `grep -Fx`). Claude access was unverified.

## Checks on every change

Choose checks that can affect the decision. State the change, the risk,
the checks run and any outstanding verification in the PR.

| Change or milestone | Local checks |
|---|---|
| Documentation, links or tracking only | Check the diff and affected documents with `git diff --check` and `python3 -B scripts/check_docs.py`. Add format and length checks when relevant. |
| Isolated code or script | Run the affected tests with an adverse control and relevant format or lint checks. |
| Physics or numerical behavior | Check the derivation, limiting cases, independent reference and affected examples. Run `smoke` and the profiles required by the phase plan. |
| Shared contracts, cross-component integration, release candidate or phase gate | Run the full local `scripts/ci.sh` at the integration milestone, plus the required phase checks. |

Reuse recorded results when the tested inputs, implementation, dependencies
and environment remain applicable. After a focused fix, repeat the failed
check and any affected checks. Rerun a full suite when the impact is broad
or unclear. Keep required clean builds, replication counts, independent
reviews and phase gates. Do not skip a failed measurement or change its
threshold. GitHub CI remains mandatory for each merge.

From the root of a Linux clone with Git, Bash 5, Python 3.11+, Node.js 24 with npm and GNU `timeout`,
install the toolchain pinned in `rust-toolchain.toml` through rustup. Run
`cargo fetch --locked` on first use and after dependency changes. Rust checks run offline. The frontend installs the npm lock on every run. Stage new files first. The script reads
the working copies of files listed in the Git index.

GitHub runs short checks; run the full checks locally before merging. It checks PRs and
pushes to `main`, cancels superseded runs and caps each job at five minutes. Push a commit to
a `check/` branch to have GitHub check it before `main` moves to it. GitHub skips the
Staggered step and runs a fixed short set of calculations, named in the [test script](../scripts/ci_rust_tests.sh).
A green check on GitHub therefore does not prove the physics. A local `scripts/ci.sh rust` runs every calculation.

Use `scripts/ci.sh hygiene`, `scripts/ci.sh rust`, `scripts/ci.sh rust-unit` or
`scripts/ci.sh front` for a single job. With no argument the script runs all four. GitHub runs the jobs in parallel and checks
the shell exit status. The `hygiene` target is one minute. Each step reports its
duration and verdict. Any timeout fails the check. On a busy local workstation,
`CI_BUDGET_FACTOR=4 scripts/ci.sh` scales the budgets. Local factors from 2 to 9
are allowed. GitHub rejects overrides.

| Step | Budget | Checks |
|---|---:|---|
| Format | 5 s | Scripts limited to 110 characters per line after tab expansion |
| Length | 5 s | `scripts/check_lines.sh`, physical lines, [limits and exceptions](architecture/adr/0002-limite-de-longueur.md) |
| Documentation | 10 s | `python3 scripts/check_docs.py`, local links, reachability, feature catalogue, references, mockups and usage files. No requests to external sites. |
| NpmPolicy | 5 s | Registry integrity metadata and permitted licence choices, including optional packages in tracked npm locks |
| Secrets | 5 s | No tracked file named `.env` or starting with `.env.` at any depth |
| Controls | 25 s | `python3 -B -m unittest discover -s scripts/tests -v`, including expected rejections in disposable repositories |
| Policy | 35 s | Check the resolved Cargo graph and declared licences against [workspace rules](architecture/overview.md) |
| Rejections | 10 s | Reject forbidden dependencies and disallowed licences in isolated fixture projects |
| Rustfmt | 10 s | `cargo fmt --all -- --check` |
| Clippy and Tests | Within Rust job | All targets, warnings as errors, then workspace tests with the frozen lock and `ci` profile |
| Corpus | 30 s | Check the validation definitions, the evidence lock and generated matrix |
| Smoke | 30 s | Run `scripts/check_smoke.py` including the negative controls |
| Staggered | 120 s | Local only. Run the smoke cases with the [staggered scheme](science/models/staggered.md) and compare with its recorded misses |

CI fetches pinned build dependencies before starting the offline checks.
It runs one configuration with small tracked fixtures. Hydraulic datasets,
Docker, benchmarks, model calls and installers stay outside these jobs.
Scientific qualification runs locally. The five latest local profile reports
are ignored. Archive reviewed evidence under `validation/reports/gates/`.

### Measured budgets

E7 measured a test workspace with candidate dependencies on GitHub's
`ubuntu-latest` in a private repository. See the [decision](architecture/adr/budgets-ci.md)
and [report](../validation/reports/gates/r0/e7-ci.json). The trial contained no project code.

| Job | Warm budget | Cold limit | Introduced |
|---|---:|---:|---|
| `hygiene` | 1 min | n/a | S0 |
| `rust` | 3 min | 5 min | D0 |
| `rust-unit` | 3 min | 5 min | D2 |
| `front` | 2 min | n/a | D0 |

The [first workspace check](https://github.com/Improba/hydroflow/actions/runs/52606786849)
ran on a cache miss. After the [main warm-up](https://github.com/Improba/hydroflow/actions/runs/52607002001),
[the same main commit](https://github.com/Improba/hydroflow/actions/runs/52607001861/attempts/2)
recorded cache hits in both jobs. Each took 28 s including setup and teardown
on `689978e`. Recheck these timings as dependencies change.

The [V10 cold-cache exception](plans/decisions.md) applies to both Rust partitions. Their
ceiling rises to five minutes (`timeout-minutes: 5`) after a toolchain or dependency
change. E7 also observed a cold start when GitHub evicted a cache after seven days
without access, independently of PR changes. The cold `front` run stayed well within budget.

The hygiene job and both Rust partitions use [restore-only caching](https://github.com/actions/cache)
for the Cargo index, downloaded packages and `target/ci`. The key covers the
OS, architecture, toolchain, manifests, lock, Cargo configuration and workflows.
Only the [main warm-up](../.github/workflows/cache-warm.yml) writes a cache,
on a dependency or workflow change, or by manual dispatch on `main`.
A new key permits a cold check without evicting other runs. A cache miss
never bypasses lint, policy or unit tests. Use an empty target directory
to check compilation locally with `CARGO_TARGET_DIR=$(mktemp -d) scripts/ci.sh rust`.

The CI profile optimizes the numerical kernel, `libm`, the trace writer,
SHA-256 and the independent `xtask` verifier. The latter decodes every state, including dense friction
runs, under the same smoke budget. The [shoreline timings](../validation/reports/gates/d1/shoreline/README.md)
precede the verifier and math-library optimization. The separate hygiene job runs the dependency policy and its rejection tests
with an unoptimized verifier. It never uses this build to time a case.
Both Rust partitions and the cache warmer share the same source digest calculation.
A [warm run](https://github.com/Improba/hydroflow/actions/runs/52677596009)
exhausted the three-minute budget during the unit harnesses. The `rust` job
checks integration tests, the corpus and smoke. The parallel `rust-unit` job
checks formatting, Clippy, unit and documentation tests and builds examples.
Both retain the same warm budget and cold ceiling. Local `scripts/ci.sh`
runs both sets in one checkout. Use both single-job commands for a cold test.
The [test script](../scripts/ci_rust_tests.sh) keeps the optimized verifier and application
for integration tests and smoke. The `ci` profile uses optimization level
one for the application and two for the verifier after a [warm run](https://github.com/Improba/hydroflow/actions/runs/52667227763)
exhausted its three-minute budget during smoke. This reduces compilation
work while retaining the optimized kernel, frozen tests, all-state verification
and 30-second smoke limit. Release builds are unchanged.
The script compiles the separate unit test targets
with optimization level zero for `xtask` and `hydroflow-app`. The engine
retains its normal CI profile throughout. The script also compiles workspace
examples and runs documentation tests. Run `scripts/ci.sh rust` for the full check.
Corpus and smoke reuse the workspace binary targets so Cargo keeps one
dependency feature set throughout the job.
The validation script still verifies both the executable digest binding and
the live files before accepting a run.

Full scientific `smoke` runs schedule up to four independent cases at once.
Longer strips start first using a size estimate from the study setup.
The [timing replay](../validation/reports/gates/d1/boundaries/transpose/README.md)
covers the CI build with the optimized observer and step loop.
Each smoke study still has one solver thread and its own temporary
directory. Paired checks stay together on the same worker. The report
preserves corpus order. Case durations overlap, so use elapsed wall time
for the budget. The other scientific profiles and the negative control
remain sequential. Allow up to 4 GiB of temporary space for concurrent
traces, in addition to the build files.
On GitHub the wrapper uses a private directory under `/dev/shm` if
there is space for the maximum concurrent traces and a 128 MiB margin.
Otherwise it uses the usual temporary area. Only disposable scratch
files use this location. Reports remain in `validation/reports/`.

The `front` job starts without a restored npm cache. It runs a locked installation,
checks generated types against OpenAPI, type-checks the TypeScript sources including React TSX,
runs ESLint, checks hook order and effect dependencies with Oxlint and runs
unit tests. Browser and rendering checks stay local. For the migration, a
deliberate type mismatch in `App.tsx` failed TypeScript with TS1360. A
conditional state hook and a missing effect dependency each failed lint.
The restored file passed all three checks.
Keep heavy dependencies at the leaves of the graph and give the
desktop application a separate Rust workspace. Exclude mutation tests. Move long
tests to local profiles in the same PR when approaching a budget.

Warn the project owner and reduce triggers when the minute allowance runs low.
From D0 onwards, cache warming (manual or on `main`), installers (manual or release),
publishing binaries with checksums and reports (release) and benchmarks (manual,
alternating rounds) never block PRs.

## Validation profiles

Run `scripts/validate.sh --list` to see the corpus or `scripts/validate.sh <profile> --list`
to inspect a selection. The scientific profiles use the CLI's declared capabilities.
A draft cannot count. A missing capability yields `skipped` and never a pass.
Use `CARGO_PROFILE=ci python3 -B scripts/check_smoke.py` after a CI build to check
both the normal profile and the separate synthetic controls within the same budget.
See the [runner evidence](../validation/reports/gates/d1/runner/README.md)
for how to reproduce the local measurements.
For `standard` and longer profiles first generate the [local basin inputs](../validation/reports/gates/d1/basins/README.md)
using the pinned scientific Python environment. Leave `HYDROFLOW_A12_OUTPUT`
unset for ordinary validation. To retain A12 fields for the adaptive
precision study, set it to a new file directly under the existing `.work/` directory.
For `etendu` set `DATA_CACHE` to the absolute path of the verified data
cache. Before scoring the [steady comparison](science/protocol.md#1-a-case-is-data)
verify the workbook and reproduce the frozen inputs.

```sh
scripts/fetch_data.sh --check --cache "$DATA_CACHE" cordoba-jumps-zenodo-10581318
python3 -I -B scripts/cordoba.py | sha256sum
```

The input digest must be `833cef7b523299d28f5621c23cadb18772132f5ed4258f5b79d516f2a92a637d`.
Run each profile from a clean checkout and save its report before the next
one. The standard report is tracked and a replay can change it.
Only the small offline inputs
are needed for `smoke`. The local `logiciel` profile checks the software independently.
The `usage` profile follows with production screens. Durations are targets.

| Profile | Duration | When and why |
|---|---|---|
| `smoke` | 30 s | Every PR in CI, exact invariants and known solutions on small grids |
| `rapide` | 5 min | Before pushing physics changes, analytical cases on coarse grids |
| `standard` | 45 min | Daily when the solver changes, convergence, positivity, steady states and first measurements |
| `logiciel` | 15 min | With `standard` and before merging CLI, UI or API PRs. Full workflow, CLI/API comparison and cleanup. Browser workflow from D2 |
| `usage` | 30 to 90 min | Changes to reference workflows and before closing a phase that delivers a screen |
| `etendu` | Several hours | Before a phase gate or published result, experimental benchmarks, fine grids and real case |
| `campagne` | Several days | As recorded by the coordinator in the plan, with manifest and compute budget |

The `rapide` profile also runs L08 on 1, 2 and 8 workers. It compares
canonical final bytes and full trace digests. In a separate open-boundary
probe it checks a binary64 sum in both orders, builds the CLI with the
combination order reversed in a temporary source copy, and requires the
same identity verifier to reject the changed boundary ledger. The physical
fields must stay identical in this probe. Run from a Git checkout with the
locked crates cached. The extra build stays in `target/reduction-control`.

### Scaling checks

[D5](plans/archive/d5.md) measures the CPU first. Run the hardware probe locally
only. A positive result requires an actual device operation. Missing
access in a sandbox is distinct from a missing device on the host.

The [CPU comparison protocol](science/device-agreement.md) fixes the D5-2 case IDs, norms, limits and negative controls before D5-3. See the [replay and controls](../validation/reports/gates/d5/agreement.md).
Use `standard` for compact still-water, wet/dry, non-flat bed, friction,
boundary and conservation comparisons, including a deliberate perturbation.
Use `etendu` for fine grids, the long transient cases, both supported
examples and precision stress at large bed elevations. Publish each
attempt's target and precision, including refusals. Keep CPU validation
and historical exceptions independent of hardware availability.
Use the [driver protocol](../validation/reports/gates/d5/driver-protocol.md)
and [replay commands](../validation/reports/gates/d5/driver.md#controls)
for the optional binary64 backend. Repeat the
[lossless transfer checks](../validation/reports/gates/d5/observation.md)
when changing observation transport. Use a single long validation at a time.
The sample-output solver timing excludes full product diagnostics.
For CLI and API controls with local `logiciel`, see [opt-in checks](guides/cuda.md#verify-the-installation).
Fresh screen assessments wait for [final integration](plans/conventions.md#studio-last).

### Cases, thresholds and evidence

A single program discovers cases. Each `validation/cases/<id>/case.toml` records
the evidence family, class, minimum profile, reference and checksum, metric,
justified threshold, model specification and verification status. For off-repository
data a manifest gives each file's URL, license and checksum.

- A failing **non-negotiable** case blocks progress under the [conventions](plans/conventions.md).
  A **preregistered** case may fail if the result is retained and explained in the model limits.
- Set references and thresholds independently of the solver before running each scheme
  configuration. Each family of checks must reject a deliberately wrong control.
- Changing a threshold requires a written justification, independent reviewer approval,
  a PR separate from the change that makes the case pass and a note at closeout.
- Report the commit, solver checksum, tools, machine and thread count, then the
  verdict, metric, threshold and runtime for each case. Replace the latest report
  at its fixed path under `validation/reports/` on each replay. Version `standard`.
  Preserve significant failures, published evidence and gate evidence separately
  without rewriting them (`validation/reports/gates/<phase>/`). Link each published
  value to its `etendu` report. The documentation check will verify its presence and success.
- The execution agent reruns required profiles on the reference machine, starting from
  a clean clone before each gate. A `standard` failure opens one issue and suspends
  solver merges until resolved.

## Usability tests and agent reviews

Define the protocol before writing screen code. Run it locally. The product agent
writes tasks and thresholds without testing. Developers use the catalogue and
mockups, leave tasks untouched and have no access to the held-out set. The execution
agent restores the initial state, runs trials, calculates metrics and classifies
findings without fixing the interface.

### Local runner

Run `scripts/validate.sh usage --list` to inspect the two registered public batches.
The [runner guide](../validation/usage/runner.md) covers the scripted D0 dry run,
tester isolation, trusted application adapter and retained traces. Verify the
independent scoring controls with
`python3 -B -m unittest validation.usage.scoring.test_scoring`. No model or
browser trial runs in CI.

The [latest report](../validation/reports/usage.md) distinguishes runner checks
from live assessment. An intact D0 run list has no hydraulic comparison.
Removing the example after setup must fail even if the tester supplies correct
answers. Before any scored Studio batch, independently bind the adapter to
real archive records, verify masks and controls and record the fresh tester
sessions. A synthetic pass cannot meet the gate.

### Tasks and metrics

The [six design personas](design/personas.md) inform screen design. Tests use
three [roles](../validation/usage/README.md), a design engineer new to the tool,
a safety engineer in a hurry and a curious README reader. Each
`validation/usage/missions/<id>.toml` specifies the role, starting point, task in
domain language, interpretation questions, machine-checkable success, reference path
and time and action budgets. Hold a third of tasks outside the repository in
`conception/usage-reserve/` until the gate, then integrate them and replenish the reserve.

Start each trial in a fresh session. Give the tester only their role, task and a
browser controlled through screenshots, clicks and keystrokes. Exclude repository,
source code, mockups, catalogue and previous runs. Include two main models
and a small model. Run three trials per task and model, up to 50 trials per run.
Report the models and isolation method under [V4](plans/conventions.md).

| Metric | Verdict |
|---|---|
| Reference workflow | At least two successes in three trials for each main model. Check the completed calculation and archive programmatically starting with the README alone. |
| Result interpretation | Zero errors. Compare with the archive at the agreed tolerance, identify the worse variant and detect non-convergence. |
| Errors | Zero unhandled console errors. Record messages, ineffective clicks, failed requests and recovery from an invalid terrain file. |
| Abandonment | Exhausting a budget counts as failure. Time from first screen to success is indicative. |
| Difficulty | Record actions (guide of twice the reference path), backtracking, cancellations, screens visited three times, help, uncertainty and failures specific to the small model. |

Workflow and interpretation are non-negotiable. Preregister other observed errors,
hesitation, action counts and the small model's performance gap. Explain discrepancies.
The independent reviewer examines thresholds before development. Only a gate can revise them later.

### Traces and limits

Keep screenshots for each action, a timestamped log of gestures, targets and intentions,
console and network logs, final state and versions (commit, provider, model, browser and
renderer). The tester records interpretations, hesitations and unfamiliar words immediately.
Classify each finding as blocking, disruptive or minor. Agreement across independent models adds
weight to a finding. Retest fixes in fresh sessions.

Replace the versioned summary `validation/reports/usage.md` on each run. Keep compressed
traces of the latest run and each gate outside Git, with checksums in the report. Clean
only obsolete traces. From D6 apply this protocol to Linux desktop. Windows checks cover
installation and startup on GitHub only.

These tests assess task completion and correct interpretation. They cannot measure
demand, trust, fatigue, habits, aesthetics or perceived responsiveness. Models can
share blind spots. Turn real user feedback into new tasks. External communications
must identify the tests as agent-run and explain the method.

### Mockups

Check each screen's catalogue and workflow links programmatically, then examine
states and prefilled values. Two independent reviewers using different models inspect
screenshots in assigned roles. They assess orientation, domain terminology, feedback,
error prevention and the visibility of quality and limitations. Compare first clicks
with target areas. Measure contrast, target sizes and layout at several window sizes.
Allow up to three iterations per wave. Resolve blockers and list remaining findings.
Keep navigable mockups in `docs/design/`. Prioritise owner feedback in the next iteration.

### Reading the README

From R-D2 completion, repeat the reading test on each PR changing the README and
at each gate starting with R0. Three fresh isolated sessions, including two main models
and one small model, receive only the README as reading material. The product agent
sets [expected ideas and answers](../validation/usage/readme/rubric.toml) in advance.
Each reader summarises purpose, audience and limitations in five sentences, answers
ten questions, flags unexplained or late-defined words and, from D0, follows “Try it”
in a clean environment. A judge separate from the author grades each response.

Require at least eight correct answers out of ten per reader, zero misconceptions,
definitions for all controlled terms and successful installation and first study
when available. R0 adds the term list and sentence-length check. A model's expertise
can mask difficulties for a non-specialist. See the [R0 results](../validation/reports/gates/r0/usage/readers.json).

## Cleanup

Follow the [shared schedule](plans/conventions.md#6-cleanup) and
[designated locations](architecture/adr/0004-etiquette-du-projet.md).
Run `git fetch --prune origin` before phase inventory. Preview with
`scripts/clean.sh lot <identifier>` or `scripts/clean.sh phase`, then add
`--apply` to proceed. Include the report in the PR or closeout. Space estimates
cover measured files only. Justify anything retained.

Cleanup removes a work branch when its tip is an ancestor of `origin/main`.
Even a new branch without unique commits qualifies. Squash merges leave no such
ancestry. Cleanup reports and retains the branch and worktree for manual removal
after checking the PR.

Run `phase --apply` only at phase end with no work in progress. This scope also
removes labelled Docker objects and branches without unique commits. Phase preview
reports worktrees outside `.work/worktrees/<lot>/` and unknown `.work/` directories
such as the gate clone, leaving them intact.

### Software verification

For the [fictional gorge study](../data/examples/reyran/README.md), prepare the
six registered IGN tiles in advance. Set `HYDROFLOW_TERRAIN_CACHE` to the
absolute path of the cache, or use `data/cache`. The profile rebuilds the two
examples with the release binaries and records browser and CLI runtimes
separately. Runtime estimates and targets are reported even when exceeded.
The bridge CLI replays run in a local container without networking.
The public exercise never downloads terrain during validation.

Run `scripts/validate.sh logiciel` with the locked Rust dependencies already
available, Python 3.11+, Docker and the local `alpine:3` image. For the Studio
install Chrome and prime both npm caches before the offline run.

```sh
npm --prefix front ci --ignore-scripts --no-audit --no-fund
npm --prefix scripts/software/studio ci --ignore-scripts --no-audit --no-fund
```

The [browser checks](../scripts/software/studio/check.mjs) use a fresh local
study store, intercept external requests, and test the same archived hydraulic
run with WebGL enabled and disabled. Screenshots, catalogue links and
opening times are written to a new `.work/studio-check-*` directory. Allow a
loopback listener. Use `--list` to see the checks. The profile builds the
workspace binaries under the `ci` profile and runs all checks in sequence.
It replaces `validation/reports/logiciel.md` on success. A nonzero exit
invalidates the attempt even if a previous report is still present.
The [D0 gate](../validation/reports/gates/d0/logiciel.md) retains the measured run.

The software profile also runs the [local Slurm workflow](../scripts/software/slurm_trial.py).
Prepare the [pinned scheduler and static build images](../validation/reports/gates/c1/scheduler/README.md)
before starting the profile, and fetch the locked Cargo dependencies.
Use a clean committed revision. The container rebuilds the executable
pair from the Git archive at HEAD with its network disabled. The host
requires a local Docker socket and `readelf`. No site account is used.
The reported machine evidence is written to a fresh `.work/slurm-*`
directory. Keep this directory until the evidence has been archived.

The [parity test](../crates/hydroflow-server/tests/parity.py) checks distinct
CLI and HTTP runs, resolves and hashes files, compares the full manifests
apart from IDs and timestamps, changes one parameter and verifies that the
zero-difference check fails. It removes the original inputs and archive root
before replaying the copied study. Use a clean clone under `.work/gate-clone`
for phase evidence.

The hydraulic check launches fresh studies through CLI, HTTP and MCP
at 1, 2 and 8 workers. It checks wetting, recorded worker counts, field
bytes and diagnostic values. The discovery check compares the
model list, CLI and HTTP documents and the corresponding MCP references
and digests with local sources. The [agent and Studio trial](../validation/reports/gates/d2/agent/README.md)
checks reviewed execution, response sizes and field bytes in separate archives.
These checks cover interface parity. Scientific accuracy is assessed separately.

The [study checks](../crates/hydroflow-server/tests/study_parity.py)
compare estimates with an actual run, preserve the original document
and check partial-result labels on all three interfaces. Independent readers
check the CSV and Zarr exports. GNU time measures worker RSS. Replay runs
in a fresh container without networking. The exported archive is read-only
and the disposable index is writable. Use Python 3.12 for the reader environment
and provision its dependencies before the offline profile.

```sh
python3.12 -m venv .work/readers
.work/readers/bin/python -m pip install -r scripts/software/interchange/requirements.txt
docker pull ubuntu@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09
mkdir -p .work/zarr-reader/src
cp validation/reports/gates/d0/interchange/trial.toml .work/zarr-reader/Cargo.toml
cp validation/reports/gates/d0/interchange/trial.lock .work/zarr-reader/Cargo.lock
cp scripts/software/interchange/read_fields.rs .work/zarr-reader/src/main.rs
cargo fetch --locked --manifest-path .work/zarr-reader/Cargo.toml
```

Set `HYDROFLOW_READER_PYTHON` to the absolute path of the prepared interpreter
when checking a separate clean clone. These local readers stay outside the
production workspace and PR CI. A measured duration or memory use outside
the scenario range is reported and retained.

The [Git controls](../scripts/software/test_cleanup.py) protect modified work,
external files, evidence and unregistered processes. Two Docker trials
exercise [lot](../scripts/software/docker.sh) and isolated
[phase](../scripts/software/docker_phase.sh) cleanup. Each verifies that
a labelled container is removed and a control survives. The trials stop
their own controls on exit. Simulated tests still run in GitHub CI.

When a frozen comparison depends on a local Docker image, run
`scripts/clean.sh phase --keep-image sha256:<64 lowercase hex digits>`.
Use the same full image ID in the preview and the applied command. Check
the skipped image in the report and justify its retention in the closeout.

For a GitHub trial, `scripts/clean.sh phase --trial e7-ci` lists the `essai/e7-ci`
branch, its caches and run artifacts. Removal requires `--apply`, `gh` and
`GH_TOKEN` in the environment. The trial scope excludes local files, work branches
and Docker. It filters repository caches and artifacts to this trial, leaving other
branches intact under a narrower scope than the [general rules](plans/conventions.md#6-cleanup).

Cleanup stops on open PRs, active runs or unexpected replies. It checks again before
each deletion. A PR or run started between this check and the deletion request can
escape detection during that short interval. A concurrent push is protected because
branch deletion checks the listed commit. Avoid restarting a trial during cleanup.

GitHub evicts caches after seven days of inactivity. Non-release artifacts expire after seven days.

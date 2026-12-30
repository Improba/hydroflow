# Validation protocol

This protocol sets out how HydroFlow checks calculations, what evidence it requires, how thresholds are set, what happens on failure and who verifies the results. The project freezes cases, references and thresholds independently of the engine before assessing it. The generated [validation matrix](validation.md) lists the cases and their status.

The verdict column uses the archived D1 extended report. The generator
requires a full clean scientific run with verified inputs and the matching
case lock. It checks case coverage and recomputes threshold comparisons.
A missing archive or a different case lock leaves ready entries awaiting
results. A malformed matching report stops generation. Replaying a local
profile alone cannot update the published verdicts. For a preregistered
experiment that stops before scoring, the matrix can display the recorded
`execution-error` when the report preserves the run error and its reason.
This never converts an abort into a scored comparison. The raw report
and exit code remain unchanged.

> Claude Opus drafted this document on 29 December 2026 for R-B1 from the R0 plan and the work item specification. The science workstream (Claude Fable) revised sections 3, 5, 9 and 10 after the independent reviewer (Codex, gpt-6.2-sol) withheld approval on five points. Responses to the third independent review address convergence, provenance of evidence and format checks. The [independent review](../../validation/reports/gates/r0/tooling-review/README.md) accepts the tooling and draft format at revision 9d7b803. Thresholds require separate approval.

## 1. A case is data

Each case lives in `validation/cases/<id>/` as a `case.toml` data file. A single executable, `xtask`, discovers cases, checks completeness, maintains the evidence lockfile, generates the matrix and writes profile reports. It never links against the engine. The D1 verifier shares the validated input type with the CLI and invokes it in a subprocess.

For hydraulic verification the [technical CLI](../guides/cli.md) normally writes a complete binary64 trace.
The verifier hashes both the generated [study](../contracts/hydraulic-study.md) and the raw trace,
requires the exact projected initial fields and a contiguous sequence of accepted updates, and checks
the stopping rule against the last record. It rejects trailing bytes, non-finite fields and
missing or reordered updates. A01 and A04 use every state. The two A05 cases compare final
strip orientations or the locked Stoker averages. A12 and L10 report all grid errors and both
adjacent orders. The smaller order controls each verdict. A malformed run yields
`execution-error` and a nonzero exit. Never use sparse display output for these checks.

For the shoreline extension A02 checks the fixed initial wet mask and the
initially dry region. A06 includes the lowest depth across every stored state.
Its additional probes record the first accepted depth above the study threshold
and the peak over all observations. These diagnostics have no acceptance threshold.
L01 reports every adjacent order on five grids for both wet and dry strips.
L09 checks the cell response after one step as well as the dry footprint and volume.

A03 and L07 use closed walls and prescribed Manning coefficients. Check
nonnegative depth, finite fields and volume at initialization and each update.
L07 follows the [frozen draw sequence](../../validation/reports/gates/r0/reproducibility/README.md).
Each draw starts its own trajectory. Neither invariant test can establish
that discharge decays at the right rate. A separate [CLI control](../../crates/hydroflow-cli/tests/verification/mod.rs)
checks the implicit momentum balance against the same step without friction.

A07 and A08 reach their registered stop time without intermediate stops.
The [analytical bed](../../validation/reports/gates/d1/channel-bed/README.md)
supplies A08 center elevations separately from cell-averaged depths.
A09 checks velocity through the two end cells. A10 checks discharge at
the end and sign reversals across all records, including intermediate zeros.
L03 compares five resolutions. L04 checks the shifted seam against the
implicit scalar recurrence using the elapsed time between successive records.
Each strip runs along both axes. Preserve the observed boundary volumes
and first warning times. A free outlet can admit return flow.

A11 and L02 each share one trajectory per basin between the accuracy and
invariant checks. L02 advances between successive tenth-period ticks using
the same autonomous wall problem, restarting the interval clock at zero and
passing the final conserved arrays to the next interval. Every accepted state
contributes to the volume check. The report retains the first input digest,
total update count, interval count and SHA-256 of the concatenated lowercase
hexadecimal trace digests in tick order. See [basin inputs](../../validation/reports/gates/d1/basins/README.md)
before running the local standard profile. L08 additionally requires real
worker-count selection. Its frozen single-thread case requirements alone
do not establish that the comparison ran.

M01 uses the [locked steady comparison](../../validation/reports/gates/r0/cordoba-score/README.md).
The verifier checks the workbook digest and builds all eight initial
profiles before simulation. Each 10 s window runs the autonomous problem
with a local clock starting at zero, unchanged bed, steady forcing and
the previous final binary64 fields as initial data. This schedule imposes
a time step boundary at every window end. The internal `verify-2d-final`
command returns just the initial and final records with their actual
step indices. The verifier checks the initial fields bitwise and carries
volume totals forward. The solver checks boundary admissibility during
the updates. Intermediate fields cannot be recovered from these records.

Use the first three consecutive intervals with both relative L1 changes
strictly below `1e-10`. Stop after 2000 s even if the flow has not settled.
Compare only the 21 held-out sidewall observations per experiment.
Exclude the outlet observation used as forcing. Never infer a score for
a missing steady state. Preserve each history and any failure.

R01 and R02 retain three [archived final states](../../validation/references/regression/README.md).
Replay their original studies with one worker and compare all components
in every cell. These checks detect changes in the solver. Accuracy remains
a separate question answered by independent references.

Run `scripts/validate.sh <profile> [--case <id>] [--list]`. In order of increasing duration, the case profiles are `smoke`, `rapide`, `standard`, `etendu` and `campagne`. Each case declares its minimum profile and runs in that profile and all later ones. See `docs/testing.md` for target durations.

With Cargo and Python 3, the script hashes the build inputs for `xtask`, asks Cargo to build it and verifies that the binary carries this digest. Source modification times alone cannot establish that the binary is current. Without Cargo the script may warn and reuse an existing binary, which cannot supply gate evidence.

| Command | Effect |
|---|---|
| `xtask [--root <path> --no-git] <command>` | Sets the root of an archive outside Git. Defaults to the Git worktree root. |
| `xtask list [--profile <p>] [--json]` | Lists cases. Returns 2 for an unreadable `case.toml`. |
| `xtask check [--allow-empty]` | Checks all cases and the lockfile. Returns 1 on the first defect or if no cases exist, unless `--allow-empty` permits an empty corpus. |
| `xtask lock` | Writes `validation/cases.lock` after successful checks. |
| `xtask matrix [--check] [--allow-empty]` | Runs `check` first. Generates `docs/science/validation.md` or, with `--check`, verifies that it is current. |
| `xtask run <profile> [--case <id>] [--allow-empty] [--cli <path>]` | Runs `check` first, then writes the profile report. |

All commands return 2 for structural errors. Examples include a file in place of `validation/cases`, a symbolic link, a case directory without `case.toml` or a loose file in `validation/cases`. The worktree root from `git rev-parse --show-toplevel` must contain `docs/PRODUCT.md` and `validation/`. Outside Git, supply `--root <path> --no-git`. The output states that Git tracking was unchecked.

In a Git worktree, the index must track each ready case's `case.toml`, local references and model specification, as well as the bibliography, any cited data manifest and the lockfile. Intent to add is insufficient. The gate checks the committed bytes in a clean clone. Reads and writes of generated files (matrix, lockfile, reports) never follow symbolic links. Writers exclusively create a temporary file in the same directory and then rename it. No output subject to rewriting may serve as a local reference or model specification.

The `case.toml` file records the evidence family, class, minimum profile, status, model specification, required engine capabilities, case parameters, reference and file digests, metrics and thresholds by scheme configuration (first order, then second order), and verification record. Write field names, enumeration values, titles, rationales and comments in English. Unknown fields fail validation so a typo cannot masquerade as an omitted field. Keep matrix text on one line. The file disallows em dashes. Use root-relative paths with `/` and no `./`, `..` or `//`. Digests contain exactly 64 lowercase hexadecimal characters.

The format has these specific fields.

- `[setup]` holds physical and numerical parameters such as `manning`, `final_time_s`, `domain_m`, `cells` and `cfl` as scalars or arrays of scalars. Freeze them before any calculation and include them in the lockfile. Empty strings are invalid. Reviewers assess the physical meaning of values because the executable does not interpret them.
- `reference.files` uses `{ path, sha256 }` for a tracked, nonempty regular file under the root without symbolic links. Use `{ manifest, path }` for a file in a dataset from `data/manifest.toml`. Verify its digest with `scripts/fetch_data.sh --check`. The manifest requires `schema_version = 1`, unique dataset IDs and unique paths within each dataset. The declared file digest enters the lockfile.
- `reference.source` identifies a bibliography entry in `docs/science/bibliography.md`. Use an entry heading of the form ``#### `key` `` or the first cell of a Markdown table data row of the form ``| `key` |``. A table needs a header and separator. Comments and code blocks do not count.
- `[[metric]]` has a `name` in identifier form and a `kind` that determines the allowed fields. A `norm` metric specifies `quantity` and `norm` (`l1`, `l2` or `linf`). An `order` metric adds `grids` with at least three strictly increasing cell counts. A `scalar` metric gives an `observable` and an optional `target`. If present, the threshold applies to absolute deviation from the target. A `probe` metric specifies `probe`, `quantity`, `file`, `column` and `uncertainty`. An `envelope` metric gives `quantity`, `lower` and `upper`, with distinct lower and upper files. Each of `file`, `lower` and `upper` identifies exactly one entry in `reference.files`. Allowed quantities are `depth`, `surface`, `discharge`, `discharge-x`, `discharge-y`, `velocity` and `time`. Fields specific to another kind are invalid.
- `[verification]` records `by`, `model`, `date` (YYYY-MM-DD) and `covers`. List the checks performed from `format`, `reference`, `thresholds` and `parameters`.

Every case, regardless of status, must use references and threshold bases compatible with its family.

| Family | Reference | Threshold bases | Threshold type |
|---|---|---|---|
| `exact-invariant` | `exact` | `floating-point` | `max` only |
| `convergence-order` | `analytic` or `exact` | `theory`, `oracle`, `third-party` | Ready cases require at least one `order` metric with a first-order `min` threshold based on `theory` |
| `error-level` | `analytic`, `oracle` or `third-party` | `oracle`, `third-party` | `max` only |
| `measurement` | `measurement` | `measurement-uncertainty`, `intercode-spread` | Either |
| `intercode-envelope` | `third-party` | `intercode-spread` | Either, with at least one `envelope` metric |
| `regression` | `engine-archive` | `engine-archive` | Either |

An `order` metric has unit `1`. Each threshold for this metric is a strictly positive `min` based on `theory`. Its rationale cites the bibliographic source for the bound. The oracle independently checks the series. Supply at least three cell counts in `grids` along each refined axis, keeping physical length fixed. In 2D use the same refinement factor along the refined axes and preserve the ratio of their grid spacings. In an extruded 1D strip, the longitudinal cell count defines refinement.

Keep the scheme configuration, norm, reference solution and physical evaluation time identical. At fixed CFL, refine the time step with the grid spacing and shorten the final step to reach the specified time. To isolate spatial order, prescribe and verify a temporal resolution with negligible time discretization error before rerunning.

For each adjacent grid pair `n_i < n_j`, compute `log(E_i/E_j) / log(n_j/n_i)`. Take the smallest slope as the metric and retain every error and slope in the report. A zero, negative or nonfinite error invalidates the series. Use an invariant metric for an exact fixed point. A `max` threshold bounds a nonnegative deviation. A `min` must never exceed the `max` for the same configuration.

A local probe file is UTF-8 CSV with one row per observation. The header is the first record after any blank lines or comments beginning with `#`. The requested column name must be unique. Require at least one measurement and only finite numbers in that column. The case or its locked reference specifies probe location, units, time origin and uncertainty convention.

A local envelope uses two CSV files with identical headers (coordinate, value) and identical strictly increasing coordinates. At each coordinate the values must be finite and the lower bound must not exceed the upper bound. For files outside Git, check the format, column or alignment against the cached data alongside digest checks. Keep the output with gate evidence.

When a `scalar` metric locates a feature such as a hydraulic jump or a front, document the criterion, cross-section and time or steady regime in `description`. Put numerical parameters in `[setup]`.

## 2. Six evidence families

| Family (`family`) | What it establishes | Example |
|---|---|---|
| `exact-invariant` | The discrete scheme preserves a property such as rest, volume conservation or symmetry without discretization error | A lake at rest over a variable bed remains at rest |
| `convergence-order` | Error decreases under grid refinement at the rate predicted by theory | Observed order for a smooth analytical solution |
| `error-level` | For a known solution on a fixed grid, error stays at the level of an independent reference calculation | Wet-bed dam break |
| `measurement` | The model reproduces published laboratory or field observations within their uncertainty | Experimental setup with measurement files |
| `intercode-envelope` | The result falls within the published envelope of several established codes for the same case | Intercomparison benchmark |
| `regression` | Results remain consistent between engine versions unless a change is justified | Archived engine output |

## 3. Case classes and failure handling

A **non-negotiable** (`non-negotiable`) failure blocks the merge that would introduce it and prevents the phase from passing its gate. Exact invariants and convergence orders are always non-negotiable because a correct scheme respects them by construction. At a gate, section 3 of the [conventions](../plans/conventions.md) permits one correction window, renewable once. If the failure persists, stop dependent work and have the coordinator notify the project owner. Never move a threshold to resume work.

A **pre-registered** (`pre-registered`) case may fail without blocking only if the result is retained and the discrepancy explained in `docs/science/limits.md`. Measurements and intercode envelopes always belong to this class because data and other codes contribute to discrepancies. For error levels and regression tests, select the class case by case and have the independent reviewer check the choice.

The executable rejects incompatible family and class combinations. Retain significant failures under `validation/reports/gates/<phase>/` when they concern a gate. Regardless of case class, a `standard` profile failure opens a single issue and suspends engine merges until resolved, under the [testing rules](../testing.md#cases-thresholds-and-evidence).

A phase passes its gate only if all four conditions in section 3 of the conventions hold. Programs must produce the evidence, the required profiles must run again from a clean clone on the reference machine, the independent reviewer must have no outstanding written blocking objection, and end-of-phase cleanup must be complete with its report attached.

Before rerunning, execute `scripts/fetch_data.sh --check` for the dataset IDs used by the profile's ready cases. Keep the successful output and content checks beside the profile JSON with the commit and lockfile digest. Use `scripts/validate.sh` for the validation binary and require `xtask_build_inputs_verified = true` in the JSON. Every figure published outside the repository must cite the `etendu` report in which the case passed.

## 4. Three case states

- `draft` cases appear in the list. Existing fields are checked, but thresholds and digests can be missing. Drafts contribute to no verdict. The matrix shows “pending” for their thresholds.
- `ready` cases are complete. Each metric has at least one justified first-order threshold. Each tracked reference exists under the root, is nonempty and matches its declared SHA-256 digest. Each external file has a well-formed digest in the required `data/manifest.toml`. The model specification exists and is nonempty. The bibliography includes the source for convergence order and for any reference other than `exact`. Fill in `[setup]` unless the case is an exact invariant. Only an `exact` reference for an exact invariant may omit files. Complete the verification record with all four checks in `covers`. The family must match the class, reference and thresholds.
- `retired` cases remain in the history. Record the reason in `retired_reason`. These cases no longer run and the matrix lists them separately.

The tracked lockfile `validation/cases.lock` records the SHA-256 digest of each ready case's `case.toml` and each of its tracked reference files. For every external file in a ready case it also records the manifest digest under `manifest:<dataset>/<path>`. Use `xtask lock` to write the lockfile. A missing lockfile, an unlisted ready case or a discrepancy fails `xtask check`. Keep the lockfile with its header even if no cases are ready. Any change to a ready case, including a threshold, target, grid, parameter or reference, becomes visible in the PR and follows section 9.

## 5. Setting thresholds

Set each threshold according to its family before seeing any engine output. Record the rationale and `basis`.

1. **Exact invariants** (`floating-point`) use machine precision multiplied by a documented factor accounting for calculation size.
2. **Convergence orders** (`theory`) use a minimum derived from the scheme's theoretical order. Cite the source of the bound in the bibliography.
3. **Error levels** (`oracle`, `third-party`) use the error obtained on the same grid by the oracle prototype and the third-party code, plus a documented margin.
4. **Measurements and envelopes** (`measurement-uncertainty`, `intercode-spread`) use published measurement uncertainty and published spread between codes.
5. **Regression** (`engine-archive`) uses a tight threshold separate from scientific thresholds (section 8).

Take physical parameters, including friction coefficient, geometry and boundary conditions, from the literature and cite the source. Freeze them in `[setup]` **before any calculation**, including threshold calculations. Never tune parameters after seeing results. Corrections follow section 9.

Distinguish a physical experiment from a synthetic verification problem.
For the latter, cite the published governing equations and the registered
mathematical construction that defines its scales, geometry, initial state and
boundary data. For example, `projet2026solutions` and `projet2026vortex` in
the [bibliography](bibliography.md) define analytical solutions rather than
reconstructions of an actual site. Retain the original settings and challenge
the identity independently. Never present project choices as measurements
or substitute them for a missing physical parameter in a field or laboratory
case. Preserve the same advance registration and change controls for both.

For comparisons between a Cartesian and an unstructured calculation, record
both meshes. Use identical physical cell footprints, evaluation times,
coordinate conventions and metric reductions for both error series.
Document and check the projection of the native fields and the initial state.
This compares observables. It does not imply identical control volumes,
timesteps, boundary closures or discretizations. Record a failure on either
side even when only one solver exceeds a limit. An existing limit cannot
be loosened to accommodate a larger third-party error. Document the signed
margin to each solver and why the test discriminates the stated fault.
Treat any unmatched setup or unavailable quantity as a limitation, never
as a passing comparison.

Programs compute numerical thresholds according to the family rules. For error levels they use oracle and third-party outputs. R-B2 writes the values into each `case.toml` and the matrix displays them. Accept an error-level threshold only if a deliberately degraded oracle variant violates it. A threshold that cannot detect a failure provides no evidence.

A `max` threshold sets an upper bound on error. A `min` threshold sets a lower bound on a quantity such as observed convergence order.

## 6. Negative controls

First test each check on a deliberately faulty input and require it to fail. Examples include an altered formula for a residual program, an unbalanced budget for a conservation check and a false digest for a reference. A check that cannot fail proves nothing.

The validation executable tests itself in disposable repositories created by its tests. It rejects a `ready` case without thresholds (`temoin_cas_ready_sans_seuil_refuse`) and a `ready` case whose reference file has an incorrect digest (`temoin_cas_ready_empreinte_fausse_refuse`). Every other format rule also has a failing test input. Keep these controls out of `validation/cases/`.

## 7. Report format

Each full profile run replaces `validation/reports/<profile>.json`. The report records format version, profile, requested filter (`null` for the full profile), commit, changes relative to the commit (`worktree_dirty`, null outside Git), evidence lockfile digest (`lock_sha256`), engine source digest, CLI digest and capabilities when available, toolchain, machine (CPU model and thread count) and UTC date. Each case records its ID, state, verdict, measured metrics, thresholds and duration. A draft receives `draft-not-counted`. A ready case receives `waiting-engine` without a CLI and `skipped` for missing capabilities. Neither counts as a pass.

The wrapper supplies the CLI path. The verifier runs it out of process. Only the
verifier's separate `control-smoke` command simulates full capability coverage.
It checks a deliberately wrong synthetic archive against a zero control and checks
all-step evidence on separate trace fixtures. These tests establish failure detection
only. A scientific claim requires the actual case study, independent reference,
specified metrics and, where required, the actual solver trace. Never substitute
the [synthetic controls](../../validation/reports/gates/d1/runner/README.md) for them.

The report includes the build input digest (`xtask_build_inputs_sha256`, null for a direct build without a digest) and the script's verification result (`xtask_build_inputs_verified`, false when falling back without Cargo). Keep the cache check separately for published datasets cited as evidence.

A run restricted to `--case <id>` writes `validation/reports/partial/<profile>--<id>.json` with the filter recorded. It never replaces a full profile report.

Track the `standard` report in Git. Preserve gate evidence and significant failures separately under `validation/reports/gates/<phase>/` and never overwrite them. Cite the supporting report for every figure in a document.

## 8. Creating a regression reference

Regression references come from engine results and can first be created in demonstrator D1.

1. The corresponding scientific case must first pass its scientific thresholds on an identified commit.
2. Archive the engine output under `validation/references/` with its SHA-256 digest, commit and configuration.
3. Set `family = "regression"` and `reference.kind = "engine-archive"`. Use a tight `engine-archive` threshold separate from scientific thresholds. This detects changes without establishing correctness.
4. Obtain written approval from the independent reviewer in the PR creating the reference.

## 9. Changing the definition of evidence

The evidence definition includes everything that decides a ready case's verdict. Changing the reference, metrics, target, grid, evaluation time, boundary conditions or physical parameters has the same effect as moving a threshold. Never change any of these to make a case pass. Every change requires all five safeguards.

1. Give a written explanation of the defect in the old definition and the source of the new one.
2. Preserve a rerun comparing verdicts and metrics under both definitions on an identified engine commit. Before the engine exists, retain inputs, references, relevant oracle and third-party outputs and negative controls for both definitions. Include versions and dates preceding the first engine result.
3. Obtain written approval from the independent reviewer.
4. Use a dedicated PR separate from the change that makes the case pass. Leave the engine untouched in the evidence PR.
5. Mention the change in the phase closeout.

The `validation/cases.lock` digests of ready cases and their references make changes visible. Any mismatch fails `xtask check`. Only `xtask lock` updates the file. Every PR changing the lockfile changes evidence, including removal of a line. Downgrading a ready case to draft or deleting it follows the same procedure. Keep the lockfile even when no case is ready. Reviewers remain responsible for details outside the case that the lockfile cannot detect. A value in a model specification cannot override the case's `[setup]` table.

## 10. Who verifies the evidence and how

Agents perform verification. Two agents using the same model can share the same error, so the protocol requires four checks independent of the authoring model.

- **Equation checks.** A program substitutes each analytical solution into the equations and checks its residual. An independent reviewer in a fresh session writes it directly from the original paper. Deriving it from the model specification or reference module being checked could reproduce the same transcription error and yield a zero residual. The program independently implements the formula, compares it with the module and checks the residual and jump conditions. Keep it under `validation/references/residuals/`.
- **Third-party execution.** Run an established open-source code locally in a pinned image without reading its source or linking against it. Before supplying expected error levels, it must reproduce a case published by its own authors.
- **Independent agent.** Assign the oracle, residual programs, equation review, threshold challenge and merge approvals to a different model in a fresh context under [V4](../plans/conventions.md#54-roles-and-models). Record the reviewed revision, evidence, limitations and decision. The models may share a provider.
- **Published observations.** Laboratory and field cases use published files with a licence and digest. Models never extract values from figures.

Every case and model specification records who checked what, with which model and on what date. In `case.toml` these are `by`, `model`, `date` (YYYY-MM-DD) and `covers` under `[verification]`. Ready cases must cover format, reference, thresholds and parameters. Every results document must explicitly identify agent verification and the methods used.

These checks cannot replace a hydraulic engineer's judgement about what matters in practice. Incorporate such feedback from real users as new cases.

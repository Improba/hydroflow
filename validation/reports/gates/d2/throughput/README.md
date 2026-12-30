# CPU work on partly dry grids

This technical change keeps the uniform grid, all boundary cells and the
binary64 equations. It does not choose a different hydraulic model or
an accuracy setting. The trial follows the [execution contract](../../../../../docs/architecture/execution.md)
and [western outlet preflight](../../../../../docs/science/gorge-boundaries.md).

## What can be skipped

An interior face with positive-zero depth on both sides takes the emergent
step branch. All four outputs are positive zero. Where all four incident
faces satisfy that condition, a dry cell retains zero depth and projects
both discharges to positive zero. The parallel sweep includes every
nonzero bit pattern, including negative zero and layers thinner than the
velocity cutoff. The support includes neighbours and the previous step.
This refreshes retired fluxes and both state buffers. The first step
refreshes the full grid. The perimeter and periodic seam remain explicit.

On a free outlet with positive-zero depth, the extrapolated velocity
vanishes. After checking both slopes the worker stores zero flux components
and retains the outward sign on the volume ledger. It refreshes the face
even if the previous step was wet. Other outflow states retain the full
trace calculation.

Manning damping follows the projected transport result. The repeated-line
path still checks symmetry before damping. The serial path supplies a
dense reference for general grids. The observer remains on the calling
thread and borrows the same private worker pool for independent 256-cell
blocks. The reduction merges compensated sums in cell order and keeps
the first equal minimum. On error, later blocks restore changed map entries.

A reverted experiment used a bounded Manning path. It accepted normal inputs from 2^-96 inclusive to
2^96 exclusive for time step, gravity, coefficient, depth and largest
absolute discharge. It normalised the two components for the same
`hypot` call as before. In this range the remaining products and division
are normal, so removing exact shifts by powers of two preserves the
rounding points. The final implementation keeps the original scaled arithmetic for all inputs. An
independent test compared 636,916 cases bit for bit, including both
sides of the guard, extreme component ratios and signed zeros. Its full
run took 64.42 s, with no established benefit. An earlier interrupted
attempt ended with signal 15 after the 960 s event. It produced no
completed archive or usable timing.

## Checks

A separate reviewer used a clean context and compared against the dense
implementation. The checks included 540 trajectory and error comparisons
across 180 sparse studies, 150 diagnostic comparisons, 24 interruption
and restart trials and 320 further checks of all-zero blocks, signed
zeros, nonfinite discharges and partial maxima. All passed. These checks
also included 144 outlet cases with eight required slope errors. They
test implementation equivalence. They do not validate field predictions.

## Timing method

Use a release build on the Intel Core Ultra 7 155H reference machine,
Linux, with the fictional gorge input. The [archive check](check.py)
compares all recorded files against their inventories and the complete
manifests, excluding only the build revision, run identity and timestamps.
The three quantities each have 31 saved frames. Keep the 5 m grid,
1,800 simulated seconds and minute boundaries unchanged.

The first run used the earlier implementation during other builds. Subsequent
timings sampled CPU availability for three seconds beforehand. These are
individual observations. The machine was not reserved and CPU power, clock
and thermal state were not controlled. Do not divide timings to infer a
reliable speedup. Runtime here covers blocking CLI execution including
archive publication. The Studio journeys and higher roughness are separate.

The [measurement log](timings.json) includes experiments that did not
meet the target. An alternative that moved the application observer into
a pool job was reverted. It gave no basis for changing the caller-thread
rule. A processor-specific build gave no reason to replace the portable
build. The 14-worker prefix was promising at 120 simulated seconds but
the full run was slower than with 22 workers. Keep the requested count
at 22. For the worker-count control, the resolved input differs only in
that count. All saved field bytes and diagnostics agree.

The sub-minute goal covers a single prepared variant. A correct balance
does not determine whether this truncation is physically appropriate.
The application records approximate outflow and backflow. Inspect the
boundary alternatives separately before interpreting a probe.

## Reproduction

Build the CLI and its runner with
`cargo build --frozen --release -p hydroflow-cli -p hydroflow-app --bins`.
Use the same prepared input at each recorded revision. Start with a
fresh directory for every run. Compare two single-run archive roots
after completion.

```sh
nice -n 10 /usr/bin/time -v target/release/hydroflow --root .work/sample run .work/baseline.json
python3 validation/reports/gates/d2/throughput/check.py .work/reference .work/sample
```

The timing trials predate the final merge. The [study digest and archive
inventory](archive.json) identify the exact baseline. The example generator
is maintained with the Studio exercises. Use that checkout to generate
the input before checking out the engine revisions. A different commit
in the manifest is expected on a new build.

## Results

The earlier dense implementation (`4819343`) took 242.82 s with other
builds running. Its engine sources match those on `dba7096`. The application
had since gained operation previews and launch checks. The usable comparison
concerns the outputs. The timing wrapper recorded 95,092 KiB peak RSS
in that earlier run.

The retained implementation (`a923bed`) took **61.75 s**. It missed the
60 s target. The wrapper recorded 98,672 KiB peak RSS. The original and
new runs each took 30,383 updates and stored 32,426,960 field bytes.
All 97 field files matched, including the 93 compressed binary64 chunks.
The complete common manifest also includes the two boundary warnings.
The [full inventory](archive.json) preserves both identities and the
common values. The trial did not establish the public-data example's
eligibility as the ready-to-run fallback.

Rebasing onto `dba7096` changed the commit identifiers. For replication,
the corresponding engine and application changes on this branch end at
`552b6a2`, `49c4c47`, `051c899`, `c505984`, `2475b4c` and `2c24433`
in trial order. The 14-worker sample reuses `49c4c47`. The final reversal
at `f08aadb` restores the same `crates` tree as `a923bed`
(`c43d2eb4731dad4222ff1a0e122cd3b8a5d5eb57`).

The [short](rapide.json) and [standard](standard.json) scientific runs
use the rebased tree. The [D1 comparison](parity.json) uses the
[frozen metric check](../outlet/audit.py) and includes both adaptive error
pairs and draft dispositions. The [negative control](reduction.json)
tests a deliberately changed order of summation. Preserve the existing
qualification limits, including the missing transient comparison.

The first standard run passed 28 ready cases. A12 could not write its
auxiliary record because the requested path was nested too deeply.
The corrected run wrote the pairs directly under `.work` before copying
them into the local evidence store. No scientific input, tolerance or
check changed. Both raw reports are retained locally.

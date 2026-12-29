# Collective freeze readiness

**Hold R-B2.** This snapshot describes the inputs at `466acf9`, before the subsequent research reports. All 28 definitions pass the draft checks. Promoting all 28 in a disposable copy makes
`xtask check` exit 1 with 182 diagnostics. Every case verifies format alone. Twenty-one cases lack
a first-order threshold for at least one metric, 73 metrics in total. Seven cases contain first-order
candidates for every metric. Written independent acceptance is still outstanding. The
[replay output](results.json) gives each case digest, class, missing metric names and exact validator
messages by zero-based index. It records 126 case diagnostics and 56 lock diagnostics, including
the lock reminder. The existing lock describes the draft corpus correctly.

## Reading the evidence

The [protocol](../../../../../docs/science/protocol.md) makes all eight exact-invariant and three
convergence-order cases non-negotiable and all four measurement cases pre-registered. Within
error-level, A05, A06, A10, L03 and L04 are non-negotiable. The three A07 variants, A08, A11,
L02, L05 and L06 are pre-registered. Section 3 permits these choices individually and asks the
independent reviewer to check each. Section 5 requires equal-grid oracle and third-party errors,
a justified margin and a failing degraded oracle for each error-level limit. Class selection cannot
give an embedded exact invariant a floating-point basis inside an error-level case. Decide the
representation of those mixed metrics before computing or approving their thresholds.

The table describes scientific work beyond the machine diagnostics. It draws on the
[corpus review](../corpus-review/README.md), [degraded witnesses](../threshold-review/README.md)
and the later case-specific reports linked below. The error-level requirement above applies to
every error-level row. Each row also requires independent review of reference, thresholds and
parameters before those checks can be entered in its verification record.

| Case | Evidence to complete or review |
|---|---|
| A01 | Review stage and discharge scaling and the two wet-cell perturbations. |
| A02 | Review the corrected fixed initial dry mask, wet-stage bound and paired shoreline witness. |
| A03 | Review the volume budget, positivity and the balanced perturbation separating them. |
| A04 | Review the three depth symmetry bounds against the off-axis perturbation. |
| A05 | Resolve Cartesian versus triangulated mesh equivalence and the transposition invariant. The external run matched physical spacing, time and averaging. [Comparison](../equal-grid/README.md) |
| A06 | Resolve the same mesh issue, transposition and all-step positivity. Saved samples do not cover every step. [Comparison](../equal-grid/README.md) |
| A07 fluviale | Verify prescribed discharge and stage regimes, establish the comparison time and compare cell discharge. |
| A07 ressaut | Verify downstream jump extraction and comparison time. Show the degraded state is steady before using it as a steady witness. |
| A07 transcritique | Check wet startup, free outflow, outlet Froude target and final time. |
| A08 | Verify boundary regimes through startup, stationarity and full-channel jump location with friction. |
| A09 | Review the velocity bound, literal relative error and paired open-face correction in both orientations. |
| A10 | Check both copied ends, final discharge error and the separate every-step sign invariant. |
| A11 | Compare all three area integrals after one period. Address volume and positivity as invariants. |
| A12 | Review and register the finite-grid bound for identical rows, active depths and the specified arithmetic. Check that the implementation contract satisfies its hypotheses. [Certificate](../order-certificate/README.md) |
| L01 | Review and register the wet-bed finite-grid proof and independent series. Establish a dry-front depth-only bound on the registered grids. The analytical cutoff-tail estimate does not bound that order. [Wet shock](../wet-shock/README.md), [dry tail](../ritter-tail/README.md) |
| L02 | Reproduce both ten-period reference hashes. Resolve cell and row ties, sampling and volume invariants. |
| L03 | Supply independent Bernoulli cell means and residual checks on all five grids at 4 mm. The historical 20 mm setup differs. |
| L04 | Match the shifted periodic bed, rest start, eight ratios and row means. Retain the failed imposed-stage trials. |
| L05 | Attach fine-grid discharges for both amplitudes. Define both deviations from unity and zero-denominator handling. |
| L06 | Match both baselines and both cutoff changes. Define handling of zero baseline error. |
| L07 | Deterministic draws, positive-volume anchors and incomplete-step controls exist. Derive and challenge the three first-order invariant bounds. [Generator](../reproducibility/README.md) |
| L08 | Review the zero mismatch candidate and binding to A11. Byte serialization and synthetic thread-count controls exist. Actual threaded solver identity is a D1 measurement. [Comparator](../reproducibility/README.md) |
| L09 | Review the raised-bed footprint, roof leakage witnesses, wall treatment and scope of the non-overtopping test. [Obstacle controls](../isolated-building/README.md) |
| L10 | Resolve parameter provenance, independent residual review, smoke cost and three finite-grid order bounds with an independent series. [Manufactured field](../manufactured/README.md) |
| M01 | Steady workbook is registered. Choose outlet treatment, hold boundary observations out of scoring, define roller mask and jump extraction and qualify uncertainty. [Measurements](../measurements/README.md) |
| M02 | Register both Liège manifest entries, inspect district HDF5 signals and geometry, verify forcing, friction conversion, separate units and uncertainties. [Measurements](../measurements/README.md) |
| M03 | Register all 18 processed references. Establish common datum, geometry, downstream forcing and the applicability of the mean-depth uncertainty to surface errors. [Measurements](../measurements/README.md) |
| M04 | Local observation digest exists. Historical terrain and observation rights, coordinates, datum and uncertainty remain unresolved. Keep outside D1 site selection. [Rights](../../../../../docs/data/malpasset.md) |

## Order of work

1. Submit the seven complete invariant candidate sets and the deterministic L07 contract for independent
   review. Replay the archived controls, preserving defects and corrections. Review the error-level
   class choices and agree how to represent mixed metrics in parallel.
2. Check the A12 and wet Stoker proof hypotheses and source registration. Continue the Ritter and
   manufactured-vortex finite-grid work. Confirm the error-level setups and degraded witnesses
   before extending matched-grid third-party comparisons. Qualify the steady Córdoba observables
   first. Its separate transient workbook serves a distinct dam-break study.
3. Once evidence exists, record the independent checks performed on each case. Present the collective
   freeze in its dedicated evidence PR, regenerate the lock and matrix, verify the external cache
   and repeat the prescribed profiles from the clean commit on the reference machine. Keep the
   threshold commit before all engine results. A ready case will report waiting-engine until D1.

## Reproduce the status-only check

Use the archived inputs with Python 3.11+, the repository toolchain and cached Cargo dependencies.
From the repository root with full history, first export the exact cases and checker used here.
Omit the export to diagnose the current working tree instead. Differences are expected after case edits.

```sh
mkdir -p .work
snapshot=$(mktemp -d "$PWD/.work/readiness-XXXXXX")
git archive 83d480d8926d04ff8181e6d53e55149798210b82 | tar x -C "$snapshot"
cd "$snapshot"
cargo build --offline --locked --manifest-path xtask/Cargo.toml --target-dir .work/readiness/target
python3 validation/reports/gates/r0/readiness/replay.py |
  diff -u validation/reports/gates/r0/readiness/results.json -
```

Codex ran this check against the case bytes identified in the JSON. It copies docs, data (excluding the cache) and
validation into a disposable archive, checks the baseline and changes only the 28 status fields
there. Archive mode omits Git tracking checks. The unchanged lock exposes the consequences of
promotion. Neither run executes an engine, qualifies cached external files or supplies review
approval. The normative requirements are in the [R0 plan](../../../../../docs/plans/archive/r0.md) and protocol.

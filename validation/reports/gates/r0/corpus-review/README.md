# Corpus decision before the first engine result

**Hold the freeze.** The [inventory](candidates.json) records the inputs at
`9d7b803c01785f4403e4e97bdc8fa8371fafaad4`. All 26 definitions are drafts.
Five have invariant thresholds to review. A sixth needs a separate correction to
the property under test. The other twenty lack sufficient evidence for a preview.
The [tooling review](../tooling-review/README.md) concerns the draft format.

Verification agent, Codex (GPT-6), 29 December 2026. Methods include digest checks,
replay of the project's research oracle, deliberately damaged snapshots and independent
reduction of adjacent orders. Second provider unavailable for this review. Threshold
approval remains outstanding. No engine, external solver or third-party source was
used in this review.

## Candidate decisions

The [protocol](../../../../../docs/science/protocol.md) specifies the family and
class in sections 1 and 3, the ready state in section 4, thresholds and negative
controls in sections 5 and 6, and evidence changes and independent review in
sections 9 and 10. The [R0 plan](../../../../../docs/plans/archive/r0.md) requires a
single ready commit for the corpus before any engine result (R-B2, step 8).
Keep the existing verification records, lockfile and status until review.
Each record currently covers only format. Verify parameter sources, including
the provenance of synthetic setups, and obtain written agreement on references,
settings, thresholds and classifications before that commit.

The [invariant preview](candidates.json) uses the [existing rule](../seuils/CHALLENGE-SEUILS-2.md)
and [auditor](../../../../references/thresholds/apply_thresholds.py). Round
`10 × steps × 2.2e-16 × scale` upward to a power of ten. Replacing the rounded
epsilon with binary64 epsilon gives identical caps. Use the initial stage above
the lowest bed point for height, that height times its gravity wave speed for
discharge, and unity for relative deviations. Exact counts and negative depth
have zero allowance. The thresholds are independent of observed error.

| Draft | Disposition and evidence |
|---|---|
| A01 | Review stage and discharge caps. The [controls](controls.json) perturb a wet depth and discharge. |
| A02 | Review separately after correcting the dry-area check. See the [paired replay](shore.json) below. |
| A03 | Review volume and positivity caps. Removing one wet cell breaks the budget. A balanced pair of positive and negative changes leaves volume unchanged and trips positivity. |
| A04 | Review the three depth-symmetry caps. An off-axis cell perturbation breaks all three. No momentum symmetry is measured. |
| A09 | Review the original velocity cap with the [open-face correction](../../../../../docs/science/models/shallow-water-2d.md). Both orientations fail without it and meet the same cap with it. The [controls](controls.json) evaluate `abs(u - u_n) / u_n` literally. The [earlier replay](../threshold-review/README.md) divided before subtraction. This changes rounding. |
| A12 | Hold the historical smooth-wave proposal. The [wall series](controls.json) clears it. Equalizing the first two errors produces a failing first slope while the last still clears the proposal. A finite-grid justification remains missing. |
| L01 | Hold both orders. The [wall series](controls.json) uses all five grids. Stoker's minimum occurs before the last pair. Ritter's occurs at the last pair. The [order review](../order-review/README.md) describes the missing bounds for L01 and A12. Oracle order minus a margin cannot supply a theory threshold. |
| L07 | Hold until the generator, distributions, deterministic sampling procedure and positive initial-volume guarantee are specified. The seed alone cannot reproduce a bed. |
| L08 | Review the zero mismatch cap. Equal buffers and a signed-zero change exercise the comparator only. Bind the A11 setup to the final freeze and specify serialization before checking real thread counts in D1. |

### A02, missing dry-area check

The original draft of [A02](../../../../cases/a02-lac-au-repos-ile/case.toml) described dry
banks. Its outermost cells are wet. Initially dry cells lie on the exposed cone
and block. The wet stage, discharge and negative-depth checks all miss water
added there with zero momentum. The [paired replay](shore.json) records both
failures of detection, one on the block and one below the velocity cutoff on
the cone. Each fault affects only the middle observation in a copy of the
trajectory. The unmodified trajectory is preserved.

Keep the bed, initial state, existing metrics and historical caps unchanged.
Correct the description and add `max-depth-initially-dry`, the maximum stored
depth over every step and every cell where the initial depth was zero. Keep
that mask fixed. Apply the same height rule as for wet stage. The new check
rejects both faults and accepts the unmodified snapshots. It tests a discrete
rest equilibrium. A dry outer bank would require another geometry.
The [preview](candidates.json) lists the original metric count and the proposed
bounds including the extra metric. Review this change separately under section 9.

## Error levels and measurements

For **each error-level row**, sections 1, 5 and 6 require a same-grid research
oracle and qualified third-party comparison, matching evaluation conditions
and reductions, a justified margin and a deliberately degraded oracle that
exceeds the proposed threshold. Check each metric. The [old crossings](candidates.json)
exclude CFL sensitivity runs. The [later witnesses](../threshold-review/README.md)
include corrupted states, which establish sensitivity of particular metrics.
They do not supply a third-party error scale. A separate exact-invariant case
with matching setup is one option for mixed metrics. Retain the invariant
basis and mandatory class. The current error-level schema cannot encode them.

| Draft on the reviewed commit | Additional work before review |
|---|---|
| A05 | Match the wall strip at the fixed time. Separate the transposition invariant. |
| A06 | Match the dry front on the same wall strip. Separate transposition and positivity. |
| A07 fluviale | Verify prescribed discharge and stage regimes and fixed comparison time. Compare cell discharge, distinct from face flux. |
| A07 transcritique | Check wet startup and the free-outflow branch. Verify the outlet Froude target and final time. |
| A07 ressaut | Verify downstream-only jump search and fixed time. The altered downstream level tests sensitivity at the old time. It does not establish a steady degraded solution. |
| A08 | Verify the boundary regime throughout startup, stationarity and full-channel jump location with friction. |
| A10 | Check both copied ends, the final discharge error and a separate every-step sign invariant. |
| A11 | Compare all three area integrals at one period. Separate volume and positivity. |
| L02 | Regenerate and hash both large ten-period references. Define the central-cell and nearest-row tie rules, sample at the agreed times and separate volume invariants. |
| L03 | Generate independent Bernoulli averages and residual checks for the 4 mm sheet on every grid. The historical 20 mm run has different inputs. |
| L04 | Match the shifted periodic bed, rest start, eight ratios and row means. Preserve the [failed imposed-level experiments](../seuils/README.md) separately. |
| L05 | Attach fine-grid oracle outputs for both amplitudes. Define a deviation from unity for both ratios and handle zero denominators before calculation. |
| L06 | Match both baseline cases and both cutoff changes. Define handling of a zero baseline error. |
| M01 | Register the licensed workbook and hashes, check the crest and contraction, columns, jump detector and uncertainties. |
| M02 | Register both archives and hashes, source the friction conversion, and separate depth and discharge-share units and uncertainties. |
| M03 | Register all processed files and hashes. Verify geometry, stage datum, columns and how published depth uncertainty applies to the reported surface deviations. |
| M04 | Exclude from the D1 selection pending historical terrain rights, observation rights, coordinates, vertical datum and uncertainty. A matching local digest establishes file integrity only. |

Measurements use the preregistered class, licensed files, manifest and cache
checks, and published uncertainty or spread. These rows describe the input
snapshot in the inventory. Later evidence must be assessed against the exact
inputs it covers. Resolve two [plan](../../../../../docs/plans/archive/r0.md) coverage
questions explicitly. A12 uses a simple wave instead of the listed manufactured
solution. The urban district in M02 does not supply an isolated-building test.

## Replay and scope

The [integration record](integrated.json) binds the reviewed inventory to the six
updated drafts, regenerated matrix and review notes in the protocol and model
at `366cdbfc5b2862d573cfe1a7e794933823a41d26`. Applying both previews to the
original inputs reproduced all case and matrix bytes at that revision.
The original inventory and controls remain intact. None of these candidates
is frozen.

From the repository root, run the following read-only check with Python 3.11
or later against those integrated inputs.

```sh
python3 -B validation/reports/gates/r0/corpus-review/verify.py
```

The [checker](verify.py) checks snapshot hashes, local reference digests, the
invariant bounds and their witnesses, and all adjacent orders from archived
errors. It makes no writes and needs no research environment. By default it also checks the [updated M01 digest](measured.json) from the
[measurement review](../measurements/README.md). To check revision 366cdbf
alone, pass `--invariants --root` with its checkout directory.
Use `--original --root` followed by the directory of the pre-preview revision
to verify the original inputs instead.

The [controls](controls.json) identify the original research scripts and the
case digests. The disposable drivers in `.work/corpus/` ran with the scientific
environment and the same project oracle as the [targeted replay](../threshold-review/targeted-replay.json).
For the square cases they used the auditor's sampled bed functions, the draft
disk tests, the prescribed number of steps and a reduction over every snapshot.
A09 used the replay's subcritical checks and slope switch. For each convergence
grid they loaded the digested CSV cell averages, ran both orientations with
walls at fixed CFL and shortened the last step. The reported error is the
maximum row integral over both orientations. L08 used synthetic binary64
buffers of the A11 shape. This historical oracle uses its own shoreline
reconstruction and dry conventions. Its outputs supply diagnostic evidence,
without certifying equivalence to the proposed D1 implementation.

`controls.py` and `shore.py` emitted the corresponding JSON. `candidates.py`
emitted [the inventory](candidates.json) and produced two disposable previews,
`invariants.patch` and `shore.patch`, in the same workspace. Both preserve draft
status. The latter includes the generated matrix change. The program checked
patch applicability, ran `xtask check` and regenerated and checked the matrix
in a disposable copy with Git tracking unchecked. The unchanged lockfile has
no ready entries. No gate run or freeze follows from these checks.

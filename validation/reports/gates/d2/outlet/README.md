# A wall beside a free outlet

This check concerns F-2D-002. The [preflight](../../../../../docs/science/gorge-boundaries.md)
explains why the western boundary of the fictional gorge cannot be treated
as a single open or closed edge. These tests use small synthetic domains.
They do not determine the effect of truncating the actual river valley.

## Independent calculation

For a uniform initial discharge, a mirror wall cancels its normal volume
flux. A free outlet preserves it for the first update. The
[independent oracle](../../../../../crates/hydroflow-engine/tests/outlet_balance.rs)
sums closed-face corrections cell by cell, including both faces at corners.
It checks each normal direction, segment ordering and thread count, whole
edges, rest and dry states and invalid inputs. The prescribed step in this
test follows from the uniform wave speeds and CFL condition.

| Quantity | Expected on the first update |
|---|---:|
| Time step | 0.25 s |
| Inflow, entirely through free outlets | 0.75 m³ |
| Outflow | 0.875 m³ |
| Volume change | -0.125 m³ |

The independent reviewer rederived the values and reran all five integration
tests and three partition unit tests. The production restart test also checks
that a run resumed from an interrupted archive reproduces the fresh run.
The Study keeps its original segments and geometry. The technical
`verify-2d` format still represents whole sides.

## Regression evidence

Revision `4819343c72831141fd34976d07b18047a95a6371` passed
[rapide](rapide.json) and [standard](standard.json) from a clean checkout.
The [comparison](parity.json) records identical metrics, thresholds, verdicts,
reasons and capability gaps against D1. All 24 ready rapid cases and all
29 ready standard cases passed. Two standard drafts remain outside the
score. The adaptive-error [A12 record](../../d1/evidence/pairs.json)
was byte-identical. This establishes regression parity with the depth-averaged
reference. It cannot establish the validity of a multilayer extension.

The first rapid run stopped when compiling its isolated negative control.
The source copy lacked the data manifest that the terrain catalogue now
embeds. After copying that single additional input, the [mutant](reduction.json)
still produced the same field trace but failed the worker identity check
when its boundary ledger differed by one floating-point increment.

Use [Testing](../../../../../docs/testing.md) to prepare the basin data.
Run `scripts/validate.sh rapide` and then
`HYDROFLOW_A12_OUTPUT=.work/pairs.json scripts/validate.sh standard`.
Save both JSON reports and `pairs.json` together outside the tracked
tree before restoring the D1 reference report. Run
`python3 -B validation/reports/gates/d2/outlet/audit.py DIRECTORY` from
the repository root to compare the saved records.

## Studio

[Browser evidence](outlet.json) from `651c710` checks the original study
and a reopened copy. A [40 m northern wall](outlet-north-wall.png) and
[80 m southern outlet](outlet-south-free-outflow.png) share the west side.
The [edited northern segment](outlet-reopened-north-free-outflow.png) is
open after saving and reopening. The browser test checked the full study
against the expected single edit and rechecked the original. The
[engineer](engineer.md) and [newcomer](newcomer.md) independently accepted
the three visible states. There is no map highlight for an individual
segment. Use the span, direction and coordinates beside the selector.

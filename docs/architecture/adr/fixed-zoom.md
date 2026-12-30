# Fixed horizontal zoom on a fully wet strip

**Q7 decision.** Retain uniform production grids. A one-way local replay
improved accuracy on this request but failed the preregistered cost test.
The independent D3 reach investigation may proceed after review. No change
to the production model, input format or refinement controls follows.

## What was compared

The [protocol](../../../validation/reports/gates/d3/zoom/protocol.md)
requires one outgoing wave, two placements and identical observations.
Both zooms run a fresh 1 m donor over the whole strip. Each then replays
the actual accepted flux history on a 0.25 m grid downstream of its cut.
At the cut both removed and admitted histories count separately. The
complete request includes both calculations, storage, replay and
publication. A previous donor run cannot be reused.

## Evidence and decision

The [trial record](../../../validation/reports/gates/d3/zoom/README.md)
contains the controls, archive checks, timings and error histories.
The 1 m uniform study misses required signals. The 0.25 m uniform
study passes and therefore sets the cost baseline. Both placements pass
the accuracy and improvement requirements. Their mean normalized
downstream depth errors are 0.0503 and 0.0633, compared with 0.1123
on the coarse grid and 0.0309 on the uniform fine grid.

The respective median paired time ratios are 1.026 at 128 m and
0.926 at 160 m. Both exceed the 0.80 limit. The second placement wins
each pair but saves too little. This compares the measured implementations
for this strip. It establishes no general lower bound on local refinement.

## Limits

The outgoing branch requires a positive characteristic margin and a
separate finite-jump screen. The wall challenge demonstrates why a
returning wave must exclude a one-way replay. Matching discharge alone
does not determine the downstream surface history in the subcritical
challenge. Neither a shared vertical state nor support for moving regions,
dry fronts, laboratory flows or operational forecasts was tested.

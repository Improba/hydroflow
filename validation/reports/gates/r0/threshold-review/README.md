# Review of validation candidates

The [targeted replay](targeted-replay.json) checks the declared boundaries, grid counts and metric reductions for A09, L04 and A12. It also checks the seven weakly discriminating metrics identified in the [second threshold challenge](../seuils/CHALLENGE-SEUILS-2.md). The earlier reports preserve the original failures and candidate values. The checks were performed by an agent reusing the independent research oracle. The replay has no written independent acceptance.

| Case | Replay | What remains to qualify |
|---|---|---|
| A09 | The specified strip, with subcritical prescribed inlet discharge and outlet stage, reproduced the historical drift when the open-face slope source was omitted. The limited correction in the 2D model restored the Manning fixed point to roundoff on both axes. | Accept the boundary convention and the invariant threshold through independent review. |
| L04 | The eight values of `r = S * dx / h` were tested in both orientations, with a shifted periodic bed, zero initial discharge and a final time of 100 s. Depth stayed positive. Longitudinal row averages reached the Manning normal velocity. | The original results use a different parameter sweep, imposed levels and nonzero initial discharge. Keep the two experiments separate. An equal-grid external comparison is still absent. |
| A12 | The wall-bounded 200-, 400- and 800-cell strips and the historical longitudinal free-outflow strips produced the same row-wise L1 errors for this final time. The smaller of the two adjacent orders is the reported metric. | The numerical result supports the existing candidate. The theoretical bound and the case still need independent acceptance. |

The closed longitudinal boundaries in A05 and A06 reproduce the historical open-boundary L1 depth and discharge errors to roundoff at 6 s. Norms on all strips integrate along each row and retain the largest result across rows and orientations. A11 integrates over the whole 2D grid. L04 uses the mean velocity along a row, with the largest deviation across rows, orientations and bed-step ratios.

| Metric | Fault used to exceed the historical candidate |
|---|---|
| A05 and A06 transposition | Reran the second orientation with the initial dam shifted one cell, modeling an indexing defect. |
| A07 jump position | Reran one orientation with a downstream level deliberately 10% above the case value. Used the historical comparison time, without claiming stationarity for the altered run. |
| A10 sign changes | Reversed the sign of the first Manning update and monitored longitudinal discharge on every step of one orientation. |
| A06 and A11 negative depth | Injected a negative depth in one cell of the computed state to test the metric separately. |
| A11 volume drift | Removed water from one computed wet cell to test the volume reduction separately. |

The last three witnesses test metric sensitivity to a corrupted state. They give no evidence that one of the previously tested alternative numerical schemes produces such a state. The equal-grid external comparisons, the interpretation of floating-point invariants in mixed error-level cases, and written acceptance remain open. No candidate threshold or ready status was recorded.

The replay script and raw output are in the project experiments workspace under `conception/essais/science/threshold-review/`. From the worktree root, run the script with the existing isolated scientific Python environment and arguments `a09 l04 a12 witnesses shock`. The JSON report records the inputs and replay script by hash. The fixed-point and strip tests use the in-house research oracle. They do not execute or inspect a third-party hydraulic implementation.

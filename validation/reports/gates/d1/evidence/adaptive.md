# How well does the grid difference predict the error?

Agents replayed the [predeclared experiment](../../../../../docs/science/precision-adaptable.md#4-proposed-cap-6-experiment-for-the-future-2d-solver)
at the final time of A12, before the smooth wave breaks. On this one
problem the estimator met its research target. It underestimated the mean
absolute depth error on both pairs, but the proposed envelope of twice
the estimate covered it. This result is limited to discretisation error
in the strip average of absolute depth discrepancies.

The [six runs and all row decisions](pairs.json) retain the final
depth and both unit discharges with the [smoke run](smoke.json)
digests. The estimate uses the mean absolute difference between coarse
depth and the average of each pair of corresponding fine cells. It does
not use the analytical depths. The independent score uses the fine-grid
analytical cell averages. The four transverse rows gave the same numbers
within each orientation. They are repeated checks of a uniform strip.

| Axis | Cells along the strip | Estimate (mm) | Fine error (mm) | Ratio | Twice the estimate (mm) |
|---|---|---:|---:|---:|---:|
| x | 200 to 400 | 0.982704 | 1.149936 | 0.855 | 1.965407 |
| y | 200 to 400 | 0.982704 | 1.149936 | 0.855 | 1.965407 |
| x | 400 to 800 | 0.549521 | 0.602571 | 0.912 | 1.099042 |
| y | 400 to 800 | 0.549521 | 0.602571 | 0.912 | 1.099042 |

For a requested tolerance, accept if the envelope is at most that
tolerance. Count a true success if the fine error is also at most
the tolerance. Across all nonnegative tolerances there are no false
acceptances or abstentions for the four pairs or their 16 rows.
There are false rejections in the interval from the fine error
inclusive to the envelope exclusive for each pair. A request for 1 mm
would reject both 800-cell solutions even though both meet it.
Use the exact endpoints in the archive for comparisons.

## What a common error hides

In a separate artificial control agents added one metre to depths on
both grids without changing the reference. The difference between
the grids barely changed. At a requested tolerance of 2 mm every
pair was accepted despite a mean absolute error of about 1 m.
The control tests the estimator only. It simulates no hydraulic process.

The experiment cannot establish the adequacy of the vertical physics,
terrain, boundary data or roughness. It does not locate where to refine
a mesh or certify peak stage or arrival at a front. Keep the 2D
hydrostatic solution as a reference when testing more vertical detail.
A future proposal to refine a region remains subject to engineering review.

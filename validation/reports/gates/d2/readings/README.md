# Reading archived hydraulic results

[Chrome evidence](readings.json) at `ae592b93ec85b5c73a39bdb680b3da627e9d47fd`
covers four synthetic archives. The [browser checks](../../../../../scripts/software/studio/read-check.mjs)
read the CSV and Zarr exports separately from the interactive views. All 77
screenshots and eight exports were rehashed against the record. The selected
screens below illustrate the checks. The JSON retains the complete inventory.

| Check | Observation |
|---|---|
| Saved peaks | 360 cells × depth and speed × four archives gave 2,880 comparisons. The baseline had 86 all-dry cells and 274 wetted cells. The complete series spans 0 to 40 s at 2 s intervals. |
| Map | Both Giro3D and Canvas passed the 360-cell test on depth, speed, extent and both peaks, for 3,600 cell comparisons. The [missing field](read-canvas-missing-missing-peak_depth.png) has its own pattern. |
| Applicability | A registered exclusion was visible over depth and speed. Transparent gaps retained field colours. The [Relief hatch](read-giro3d-registered-exclusion-relief-speed.png) and [edge warning](read-giro3d-registered-probe-edge.png) both identify a limit on interpretation. Absent and uncertain registration showed no invented geometry. |
| Time and profiles | [Plot selection](read-giro3d-registered-plot-to-timeline-and-map.png) moved the map clock. Timeline changes moved the plot. A [profile](read-giro3d-registered-section-profile.png) distinguishes assumed bed and calculated surface. The [partial archive](read-canvas-partial-partial-section-and-profile.png) contained one of 101 scheduled frames. |

The initial engineer review accepted the presentation. The
newcomer review at `cdb3df6` blocked acceptance because profiles lacked bed
provenance and the registered exclusion lacked a spatial marker. Adding
the new key to the field legend then covered eight measured cells. The
key moved to the upper margin. The original pixel checks remained in force.
The final [engineer](engineer.md) and [newcomer](newcomer.md) reviews accepted
the corrected 77 captures. The independent reviewers used GPT-6.1 Terra and
GPT-6 Astra at high effort, respectively.

Important limits remain. A completed run can omit an output quantity.
The point status uses the full grid even when the map texture downsamples
a very small area. The screenshot reviews assess visible presentation.
They do not measure user success, qualify hydrodynamics or replace the
two-example verification. No display interpolation or continuous maximum
is inferred. A terrain view switch keeps the same computed fields.

Run `scripts/validate.sh logiciel` with the prerequisites in
[Testing](../../../../../docs/testing.md). Inspect `readings.json` in the
reported Studio directory. Run IDs and image hashes can vary across runs.

# 0011. Third-party solver as a reference

**Status** Proposed for O7 at the R0 gate. The number is provisional until merge.

## Context
The R0 plan calls for a recognized open-source solver to establish reference error levels. Run it locally in a pinned image. The engine agent must never read its source. Before qualification, it must reproduce a case published by its own authors within a tolerance set before execution. The assessment covered nine candidates (`validation/reports/gates/r0/code-tiers/instruction-candidats.md`).

## Decision

- The first candidate, SERGHEI-SWE (BSD 3-Clause, same scheme family, different flux), **did not qualify**. It remains available for informative cross-checks. Its results cannot determine any threshold.
- TELEMAC-2D v9.1.2, run solely under GPL v3, reproduced the three published reference files. Use it for the two Ritter cases and Malpasset within the [tested scope](../../../validation/reports/gates/r0/code-tiers/telemac/README.md).
- The [Stoker A05 and Ritter A06 comparisons](../../../validation/reports/gates/r0/equal-grid/README.md) match spacing and metrics after projection. TELEMAC uses triangular elements and HydroFlow specifies square cells. The [extended comparisons](../../../validation/reports/gates/r0/freeze/README.md) use the same physical observation cells for the other selected analytical error levels. Preserve negative margins. Keep all third-party solver files and examples outside the repository.

## SERGHEI findings

See `validation/reports/gates/r0/code-tiers/serghei/RAPPORT-QUALIFICATION.md` for the report and `validation/references/oracle/serghei/` for the image definition and scripts.

- The code builds and runs offline. Versions 2.1.0 and 1.0 (the version used in the paper) produce bitwise identical results from the same inputs.
- Level 1 passed. The lake at rest with an emergent hump had zero discrepancies against a tolerance of 1e-12.
- Level 2 failed. For the dry-bed dam break on 1,000 cells, the authors' table (`caviedes2023serghei`) reports an error of 0.00396 m. The measured error was 0.0101 m, a 156% difference against a 15% tolerance. The convergence rate was 0.63 against 0.76 ± 0.10.
- Level 3 failed. The maximum difference from the reference files distributed with the authors' test cases was 1.4e-2 m against a tolerance of 4e-6 m.
- Negative controls failed as expected. No tolerance changed after a run. Level 3 was specified after level 2 failed and before running the level 3 case.
- In an exploratory cross-check, the dry-bed error on 1,000 cells was 0.87 times the independent reviewer's reference error on 800 cells, within 1% of the effect expected from the grid spacing. On a wet bed the ratio was 0.79. Two independently implemented flux families give similar errors. Qualification still requires the separate tests above.

The discrepancy with the published table remains unexplained. Applying the paper's norm definition to our outputs does not recover the reported values. The reference files do not identify the version that produced them. These findings do not establish whether the solver itself is correct.

## Consequences
Keep the SERGHEI failure in the [limitations](../../science/limits.md). For each new grid, compare the independent reference solver and the third-party solver with the same reference solution using the same metric. Thacker has its own projection and comparison. The comparison with field observations at Malpasset remains separate.

The independent V4 review accepted this scope for planning at `8822827`. Second provider unavailable. No corpus thresholds were approved.

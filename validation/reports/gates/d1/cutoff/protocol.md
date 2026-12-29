# Momentum cutoff sensitivity protocol

Research only. Freeze the protocol and reference hashes, record the reviewer and date, and obtain written agreement on initialization and cutoff placement before the first successor run. Preserve the existing L06 draft. This proposal sets no acceptance threshold.

## Matched nominal triplets

Use the complete frozen A06 and A11 case inputs, reference CSVs and hashes identified in validation/cases/l06-sensibilite-seuil-sec/case.toml. For each case, run 1e-9, 1e-6 (baseline) and 1e-3 m with identical binary64 inputs, first-order configuration, CFL 0.9 and boundary conditions. Only the momentum cutoff varies. Recompute the CFL step normally and end exactly at the specified time. Record actual step histories.

For Ritter, use the 400 by 4 closed strip in both orientations. At 6 s compute each longitudinal row's sum of absolute cell-average depth differences times 0.025 m. E is the maximum over eight row/orientation combinations. For Thacker, use the 100 by 100 square and sum absolute cell-average depth differences times 0.0016 square metres over every cell at 4.485701465466374 s. Apply no wet mask to either integral. Retain all E values and signed differences. For each case separately compute max over the two alternate settings of abs(E(s)-E(b))/E(b), where b=1e-6 m. A missing or nonfinite observation, or nonpositive baseline error, leaves the spread unavailable.

## Initialization and operator audit

Start each arm from identical unmodified A06 or A11 conserved cell averages. Archive component-wise hashes of bed, h, qx and qy and volume before any cutoff operation. Distinguish that raw state from the solver's effective state for its first flux. The ADR specifies retaining depth and zeroing discharge at or below the cutoff after a step. Apply the same projection once to the working copy before the first flux. Record the post-projection state and hashes separately. Never silently compare runs with different first-flux conventions.

For Thacker use the locked cell-centre bed and analytic initial conserved cell averages, including partially wet cells. At each projection preserve h bit for bit and set both discharge components to zero where h <= s. Preserve both above s. Compare raw and projected discharge explicitly since shoreline cells can carry momentum. Keep analytic reference fields untouched. Use a single effective s everywhere in both cases. This is a momentum-only convention in the sense that it never removes stored depth. It changes momentum sources as well as momentum projection. It does not isolate a projection operation in an otherwise fixed recurrence.

- Apply the projection before the initial state is observed and after every accepted Euler update. The case inputs themselves remain unchanged.
- For both CFL and reconstruction recover velocities only at cell depth h > s. Otherwise use zero velocity, retaining the wave celerity from the nonnegative depth.
- Reconstructed traces inherit the cell velocity when the reconstructed depth is strictly positive. Zero trace velocity only at exactly zero reconstructed depth. Never apply s to a positive trace a second time.
- In the model sheet section 5.4 use each arm's s for both neighbouring cell-centre tests selecting DbG and DbD. This changes the momentum source branch on a sloping bed but does not clip depth. Use the same rule with the same s on both axes. Record the effective s with the implementation revision for every arm.

## Discriminating controls

1. Replay the baseline with identical inputs. Exercise the projection separately with depths immediately below, equal to and immediately above each s and both momentum components nonzero. Record exact component changes and masked-cell counts. For each run retain pre/post projection depth hashes and counts of nonzero momenta suppressed at initialization. Verify finite fields and zero discharge for inactive cells on every recorded update. This checks stored states only. Use separate engine projection tests to check the pre/post operation directly. These observations distinguish an unused setting from similar final errors.
2. Run an additional Ritter arm at s=0.01 m, twice the entire initial reservoir depth of 0.005 m. Model a misplaced decimal in the largest cutoff setting. Keep every other input and operation identical. This deliberately suppresses momentum in the reservoir-depth regime, where the release should accelerate. Test the directional hypothesis that its final depth L1 exceeds the largest of the three nominal E values and its downstream transported volume at 6 s is smaller than at 0.001 m. Record those quantities, final longitudinal discharge and inactive cell counts in both orientations. Downstream volume is the sum of stored depths in the downstream half of the grid times cell area. Require the predicted ordering separately for each orientation. Pressure-driven numerical mass flux may still carry water across the dam. A stationary front is not assumed. If the predicted ordering fails or the nominal and fault results coincide, report the control as inconclusive and retain the data. Exclude this arm from the nominal spread and keep Thacker's settings unchanged.
3. In a separate ignored-setting control, label the same three nominal settings but deliberately hold the effective cutoff fixed at b throughout both cases, including initialization, CFL and reconstruction velocity recovery, both neighbouring-depth bed-source tests and post-step projection. Keep the strictly-zero trace rule unchanged. Predict identical final arrays and zero spread for deterministic matched runs with a valid baseline. This tests the metric pipeline. Archive the effective settings separately from their labels.

## Evidence and interpretation

The R0 steep-bed archive gives nominal spreads 5.16338 (Ritter) and 0.0148774 (Thacker). Its Audusse comparison left Ritter unchanged and produced 0.0811079 for Thacker. The 5 percent pressure gain produced 4.32493 and 0.0165271. These controls changed numerical physics. They cannot establish a cutoff-only margin. TELEMAC returned identical Ritter outputs with clipping disabled. With clipping enabled the initial volume changed from 0.0025 to 0.00299875 cubic metres. Neither result qualifies as an independent matched momentum-cutoff trial.

Archive input and output hashes covering all conserved fields, effective initial-state hashes, accepted times, mass changes and per-arm metrics, including failures. Retain the commands to regenerate the fields. Seek independent matched-cutoff evidence and written interpretation before any proposal to freeze a successor case. See the [R0 comparison](../../r0/steep-bed/README.md) for those historical results.

## Input binding

| Repository path | SHA-256 |
|---|---|
| validation/cases/a06-rupture-fond-sec/case.toml | 5521a77b7d3afbdb6616b69ac398073f74f71f0b64df6fe5879d223b3a17c26e |
| validation/cases/a11-thacker-plan/case.toml | 0f3fb5d0e97a1a6778ad3c1de72fe42fbe7a0880326c61056436284508405f4b |
| validation/cases/l06-sensibilite-seuil-sec/case.toml | 9bf917b0f148d64f5adcbe6654106505610cebf2adf16e2c12c7fd23fcd71308 |
| validation/references/analytic/thacker_planar.py | fcc2b73e1b24e6fb5945aba4310fdd7c0c8df3899ccf49c915d959fc8fed9d77 |
| validation/references/analytic/data/ritter.csv | c6636142fe1a78ed99cb982c9dc91ad98b05d26d358e49a99991d6a51bcdaebc |
| validation/references/analytic/data/thacker_planar.csv | d34ae4fd618496a552924bf2ba8c5de982969c459c528d2883431877a629c167 |
| validation/references/requirements.txt | a60a07cd480fdc014b4e12c1ef24c01c4e7db82acbd3da2e33a5ef9c653b60c1 |

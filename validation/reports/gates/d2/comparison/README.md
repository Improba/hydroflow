# Variant comparison and exports

The [browser record](comparison.json) from Chrome 159 at
`f035daa9947d1d94a30f31c4881a22161cb80ac1` covers a copied fictional study,
not the two demonstrator exercises. It includes the inventory of 35 images,
the paired observations and the hashes of four downloads. Rehashing the
images and downloads matched all 39 recorded digests.

## Reading the comparison

- The copy kept the original intact. The browser independently checked
  the two depths and row/column for each of the 16 edited cells across
  [page one](compare-assumptions-changes-first-page.png) and
  [page two](compare-assumptions-changes-last-page.png). Eight increased
  and eight decreased. The first implementation displayed one changed
  entry without disclosing the other 15. Both reviewers blocked that version.
- Displayed field statistics matched the CLI. The check compared signed map
  values and painted classes to archived data on all five shared depth frames.
  At the eastern clear probe, the saved maximum for A was 2.904 m at 0 s.
  For B it was about 2.8511 m at 2 s. The [difference in saved peaks](compare-saved-peak-difference.png)
  was about -0.0529 m. None of the five simultaneous differences equals
  this value. The chart and shared time control moved together.
- [Excluded observations](compare-probe-excluded.png), mask edges, unverified
  registration, partial records and incompatible quantities prevent unsupported
  local differences. The all-grid CLI aggregate has a separate scope.
  The controls include real disjoint outputs and an unconverged computation.
  A delayed local request and an intentionally aborted call exercised loading
  and recovery. The retry succeeded.
- CSV, Zarr and [replay ZIP](compare-export-complete-study.png) downloads matched
  the corresponding CLI files. The fourth download exercised the partial CSV.
  The [independent readers](../../../logiciel.md) check interoperability
  separately.

## Presentation

The [engineer](engineer.md) and [newcomer](newcomer.md) reviews use separate
contexts and the fixed screen rubric. The first rerun verified the changed
assumptions table and readable exclusion information. Additional captures
cover the limits dialog, non-convergence, disjoint outputs, network failure,
loading and the corrected [narrow layout](compare-narrow-390.png). Initially
the selectors stretched a 390 px window to 762 px. Document widths now match
the 390 and 320 px viewports. Tested controls reached 44 CSS px and the
lowest sampled text contrast was 5.61:1. These samples do not certify every
colour pair, device or target. The detailed table may require local scrolling.
[WebGL Relief](compare-relief-giro3d.png) changed the pixels in all three
panes and retained the sample. Canvas stayed in Plan.

Reproduce with `scripts/validate.sh logiciel` after the prerequisites in
[Testing](../../../../../docs/testing.md). The [comparison journey](../../../../../scripts/software/studio/compare-check.mjs)
writes `comparison.json` in the Studio evidence directory. Timing, IDs and
image hashes depend on the session. Scored usability remains a separate test.

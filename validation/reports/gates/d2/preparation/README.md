# Studio preparation and launch

[D2-6](../../../../../docs/plans/d2.md#d2-6-preparing-and-launching-a-run-in-the-studio)
covers F-STU-003 and the Studio workflow from terrain import through local
run history. The screenshot review records mockup conformance for F-STU-002
and F-QUA-007 within this workflow. Results and provenance captures show the
handoff to D2-7.

## Independent screenshot review

The engineer (GPT-6.1 Terra high) and newcomer (GPT-6 Astra high) each
reviewed all 22 initial and 30 final captures against the
[design references](../../../../../docs/design/mockups/README.md)
using the five dimensions in the
[review protocol](../../../../../docs/plans/archive/r0-produit.md).
Each continued their own independent review after the corrections.

- **Initial disposition, blocked at `a718462`.** The engineer found that
  the supposed empty terrain screen showed a populated grid with an empty
  replacement-file chooser. The set lacked terrain decoding evidence and
  could not establish complete default rationales. The newcomer also
  found inconsistent identification of prefilled run values and no advanced
  setting counts. The set lacked successful local validation without
  external services and empty, interrupted and queued history states.
  See the [22 initial image hashes](initial.sha256).
- **Corrections.** An actual [empty terrain study](prepare-study-without-terrain.png)
  offers import and explains its inherited assumptions. A separate
  [decoding capture](prepare-terrain-import-loading.png) shows pending
  work and disabled progression. The run settings label inherited values
  and give rationales. The collapsed advanced disclosure shows four total
  and zero changed. The [edited view](prepare-run-settings-advanced-edited.png)
  shows one changed, the edited Courant value and Apply and Discard.
  Local validation success and the three missing history displays were
  captured.
- **Final disposition, both accepted at `dd0f092`.** The reviewers
  resolved the initial blockers within screenshot scope. Full capture
  sets are retained outside Git. The [30 reviewed image hashes](reviewed.sha256)
  and initial inventory were independently recomputed from the PNG bytes
  and matched against the browser manifests. Run `sha256sum -c` with the
  relevant inventory from the directory containing its complete capture set.

| Dimension | Engineer | Newcomer |
|---|---|---|
| Orientation | The five-step menu, map, next action and history orient preparation and launch | Empty screens explain how to start. History still relies heavily on IDs |
| Professional terminology | CRS, datum, Manning friction and simulated time are identifiable | Hydraulic terms and units are consistent. Technical error details can obscure the recovery action |
| Feedback | Terrain and validation loading, rejected input and distinct execution states are visible | Running, cancelled, interrupted, failed and unconverged states remain distinct from result quality |
| Error prevention | Missing cells block preparation, crop requires application and failed validation gates launch | Prefilled and Edited labels, counts and Apply and Discard make pending settings visible |
| Quality and limitations | Terrain and crop provenance, bed assumption and research limits appear before and after the run | Diagnostics and retained warnings explain limits even after completion |

Both reviewers noted the raw path and HTTP status in the cache-miss
message. The newcomer also suggested clearer hydraulic warnings, study
names and warning summaries in history, an explicit input-validation
label and a direct route from the name error to Run settings. The review
covers visible screen conformance. Usability measurements, accessibility
measurements and scientific verification are outside its scope.

## Browser evidence

The [Studio browser driver](../../../../../scripts/software/studio/check.mjs)
exercises local GeoTIFF import and provenance, domain drawing, probes and
sections, conditions, save and reopen, validation, estimates, launch,
simulated-time progress and cancellation. The
[preparation checks](../../../../../scripts/software/studio/prepare.mjs)
assert markers and visible rationales for displayed defaults in the
exercised panels and check the advanced disclosure and edit counts.
[Selected machine observations](checks.json) record the browser, renderer,
checked control counts and run outcomes without the full input or trace
payloads.

The [history check](../../../../../scripts/software/studio/history.mjs)
opens an empty run list and submits a real local run with a 1 ms runtime
limit. It requires the archived manifest to report interruption and a
runtime-limit warning, and the browser row to show
[Interrupted and Partial results](prepare-history-interrupted.png).
The [Queued capture](prepare-history-queued-fixture.png) comes from an
intercepted browser list response that substitutes Queued and Pending for
the displayed row. It exercises only the waiting message and Monitor run
action. The server and archive retain the actual interruption.

The [validation check](../../../../../scripts/software/studio/prepare-runs.mjs)
aborts one local validation request to exercise the unavailable-service
message. With the local service reachable again and the basemap off,
validation and estimation succeed. The preparation browser blocks
requests outside its local origin and records zero such attempts.
The successful capture matches the ordinary estimate capture byte for
byte. This shows a local validation and estimate path with external
requests blocked. Cache evidence in this set is limited to the cache-miss
screen.

## Separate positive IGN cache exercise

The [supplemental result](registered-cache.json) covers a fresh start from terrain
at `dd0f092`. Chrome 159 applied the Reyran sample extent from two
[registered tiles](../terrain-cache/README.md), with downloads disabled and
no downloader on the server search path. All 24 page requests stayed on loopback.
After the assumed bed was declared, a fresh browser context reopened the saved
study with identical grid, licence, source digests, edition, datum and bed.
All 36 five-metre averages matched a separate Pillow reduction of 100 native
pixels each. This checks data handling only. It does not establish bathymetry
or hydraulic accuracy. Reproduce through **Start from terrain**, **Get IGN terrain**,
**Use Reyran sample extent** and **Use verified cache** with the two recorded
sources available. Apply the grid, save a named study and reopen from Saved studies.

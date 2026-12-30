# Studio foundations and mockup conformance

D2-5 supports F-STU-001, F-STU-002, F-STU-008, F-STU-010, F-DIS-001,
F-DIS-002 and F-QUA-007. This review covers the initial workflow and
reading an existing local run. Launch, full result analysis, comparison,
offline distribution and scored user sessions have separate checks.

## Independent screenshot review

Two fresh sessions used separate personas and the five dimensions in the
[review protocol](../../../../../docs/plans/archive/r0-produit.md).
They compared screenshots against the
[design references](../../../../../docs/design/mockups/README.md).
Each reviewer inspected the 23 states under both renderers, including the
narrow layout, each example and panel, input rejection, an archived run,
view changes and basemap controls. Both used paired overview sheets and
full-size inspection. Both rendered all nine local HTML mockups offline
for the comparison. The first engineer pass used written references only.
The final engineer pass included the visual comparison.

- **Initial disposition, blocked.** Front tree `b82402a2f4f262529dadf2177abbb7662b99a665`,
  [46 initial image hashes](initial.sha256). The [rejected Plan](rejected-plan.png)
  showed an apparently dry valley at 2 s. The last frame filled the grid
  with one colour. The selected cell reading alone could not detect this.
  Basemap action text also had insufficient contrast.
- **Correction.** The accelerated renderer initially allocated a one-pixel
  target while waiting for archive bytes. It now allocates the registered
  dimensions from the start and signals completion after painting the current
  content. The basemap uses the same protection. Buttons now have explicit
  contrast. Evidence and technical labels were revised.
- **Final disposition, accepted with observations.** Front tree
  `3f4de28348e2415cc430ce38e75aab34c1c2fb4d`, [46 reviewed image hashes](reviewed.sha256).
  The full capture sets are retained outside Git under `.hydroflow-evidence/studio/`
  beside the shared checkout. The later terrain integration in `front/` changed only generated API types. The initial directory is `studio-check-iyVzom`
  and the accepted directory is `studio-check-Rp7bjp`. Check each inventory
  with `sha256sum -c` in its corresponding directory.

| Dimension | Engineer, GPT-6.1 Terra high | Newcomer, GPT-6 Astra high |
|---|---|---|
| Orientation | Stable study tree, map, properties and timeline | Clear [home](giro3d-home.png), breadcrumb and narrow layout. A study title beside each run ID would help |
| Professional terminology | Depth, units, research status and diagnostic labels visible | Field names and explanations of coordinates, elevations, roughness and volume residual now readable |
| Feedback | Water extent and bands now consistent in [Plan](giro3d-plan.png) and [Relief](giro3d-relief.png) | Final frame and earlier footprint agree visually. [Fallback](canvas-relief.png) explains unavailable Relief |
| Error prevention | Consent, rejection and outage states visible | [Consent](giro3d-consent.png) identifies extent and destination. Enable and disable labels and file recovery guidance are readable |
| Quality and limitations | [Evidence](giro3d-example-evidence.png) includes an applicability summary. Detailed limits still require scrolling | Formatting, navigation and close action improved. Evidence can require scrolling in Overview, with links also available in Diagnostics |

The observations on run names, scrolling and evidence discovery remain open.
Neither screenshot review measured numerical accuracy or user task completion.

## Programmatic verification

Run the [software profile](../../../../../docs/testing.md#software-verification).
The [browser driver](../../../../../scripts/software/studio/check.mjs) launches
the real local service and calculates the synthetic release. It rejects a
foreign Host header and unknown or missing product entries. It opens each
example, creates and reopens a study, rejects an invalid file, imports a
valid one, and reads the 21-frame archive in Chrome with and without WebGL.

The [pixel test](../../../../../scripts/software/studio/pixels.mjs) checks the
colours in a screenshot against the stored binary64 depths. Blank and
uniform fields must fail. At 2 s and 40 s the unobscured Plan cell centres
are checked in each renderer. The marker covers the remaining centre, whose
reading is checked against the archive. The oblique view has a separate
water footprint check and a [registered grid and picking witness](registration/README.md).
These checks exercise rendering. They cannot establish hydraulic accuracy.

The optional WMS test intercepts the exact [Plan IGN](../../../../../docs/data/sources.md)
request. It checks the layer, bounds, dimensions and absence of cookies and
referrer. A second opt-in simulates an outage. No external tile is fetched.
The initial view, disclosure before consent and local playback after
disable make no imagery requests. No live service availability is inferred.

## Supplemental velocity-only review

The independent technical review rejected the first velocity-only display.
A second release archive at the same grid and output times stores eastward
velocity without depth. All 360 initial velocities are zero, including both
wet and dry cells. Treating every zero as a wet reading misrepresented the
flooded area. The corrected [Giro3D](giro3d-velocity-only.png) and
[Canvas](canvas-velocity-only.png) views show terrain, retain the raw point
value and unit and explain why wetness is unknown. Both independent screenshot
reviewers accepted these two additional states at the velocity correction (rebased as `7a4482e`). The technical
reviewer independently checked the saved field hashes and approved the fix.

The [latest replay](checks.json) also requires that imagery changes a dry
16 by 16 pixel patch and that disabling the layer restores its original pixels.
The [opening-time log](measurements.jsonl) records one observation per
example and renderer from the click to map availability, with no speed
threshold. Canvas rows can include an early fallback while the browser
determines that WebGL is unavailable.

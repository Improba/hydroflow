# D2-11 implementation review

The coordinator assigned the two visual roles and a separate technical reviewer.
The visual reviewers saw the screenshots and design references independently.
They did not run the scored missions. Earlier first-click predictions remain
predictions. These reviews do not establish usability or numerical accuracy.

| Assignment | Initial assessment | Follow-up at `b36d120` |
|---|---|---|
| First-time user, GPT-6.1 Terra | [Blocker](newcomer-initial.md) | [No blocker](newcomer.md) |
| Hydraulic engineer, GPT-6.2 Sol | [Blockers](engineer-initial.md) | [No blocker](engineer.md) |
| Technical review, GPT-6 Astra | [Reject](technical-initial.md) | [Approve implementation](technical.md) |

## Changes and checks

The initial 12 images used front tree `e4ad3f4`. The 11 follow-up images used
`8f9872e`. The [interrupted calculation](read-giro3d-partial-partial-peak-series-last-saved-frame.png)
shows why a raw field can remain available for diagnosis without supporting a comparison.

- Mark retained peak readings and selected or previewed samples as diagnostic
  where the location is excluded or unverified, or the record is incomplete.
  Keep a separate outline within the exclusion at sufficient raster resolution.
  Withhold the frame view's summary peak without verified coverage and location.
- Distinguish the saved frame time from the peak time. Format the summary depth
  using the same two decimals as the probe. The browser check verifies the
  displayed depth, unit and time against an independent field reduction.
  This is display precision only.
- State the model's research scope beside the individual run and give direct
  access to limitations. Test opening and closing that evidence in Chrome.
- Type checking, lint, 73 frontend tests and Chrome journeys with and without
  WebGL passed. The earlier integrated run on `44b6074` passed functional
  checks in 910.099 s, 10.099 s over the local 15-minute target. Its report
  is archived separately from the corrected version.

The remaining observations include dense labels near probe markers, ambiguous
one-frame interval wording, other overly precise readings, narrow comparison
tables and terrain replacement guidance. Retain them for subsequent usability
work. The corrected states have no outstanding visual blocker in either review.

## Evidence custody

The [initial](screens-initial.sha256) and [follow-up](screens.sha256) inventories
cover every reviewed image. The reference machine retains both sets and the
earlier profile report in its private `usage/d2-11-work` evidence directory.

| Local file | SHA-256 |
|---|---|
| `mission-frames.tar.gz` | `5e4f7f8a39a18f8fedfdce32c00c7ffd4ce2ed4656e14973a4af3b3b427a2267` |
| `mission-followup.tar.gz` | `f650b0ed696d4cf43fb08b0ce6473ade90a93c29cbdff97a83101b67c9f56321` |
| `logiciel-44b6074.md` | `aee487833b97fc58eca091fce4c35c1b9bc290ddba09cc52aa05584d14fa51be` |

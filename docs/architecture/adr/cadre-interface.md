# Choosing the UI framework

**Decision (O4).** On 29 December 2026 the owner selected React, TypeScript
and Vite after D0. Start with the [local run list](../../guides/run-list.md).
Keep maps, time and plots independent of React. Retain the HTTP contract.

**Earlier trial.** E0 initially selected Vue for team experience and download size.
The [inventory](../reuse.md) found 39 of 45 GazFlow components tied to Quasar.
D0 started fresh. The review at `8822827` covered E0, before the React migration.

The [measurements](../../../validation/reports/gates/r0/e0-interface.json) compare the same screen.
All twelve workflows passed the functional checks. axe detected no violations on the small synthetic field.

| Framework | Screen lines | Gzipped JS (kB) | Faults detected out of 13 | Median local build (s) |
|---|---:|---:|---:|---:|
| React | 162 | 93.5 | 11 | 1.35 |
| Vue | 175 | 51.3 | 12 | 2.05 |
| Svelte | 151 | 42.8 | 9 | 2.77 |

Across three retained passes, targeted updates used a median of 1.60 ms per frame
on the main thread in Vue, 1.69 ms in React and 1.66 ms in Svelte. The ranges overlap.
HTTP diagnostics identified a missing icon on first load, with no page exception.
The React compiler brought the payload to 95 kB. Mapping and plotting libraries build
separately. Isolated payloads ranged from 136 to 1,653 kB for rendering and 22 to 175 kB
for plotting. Verify that these modules stay outside the framework render loop.

**Limits.** Local builds on a shared machine do not measure CI cost. Vue checks returned
five diagnostics. React checks skipped sources by default in the disposable directory.
The GazFlow copy lacked a test fixture. Keep these failures. The React migration explicitly checks TSX coverage.
Recheck real-field performance and accessibility during D2.

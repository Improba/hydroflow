# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `c1b40ba61af045c223d1e75282db9e35102a26f0`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `0031312499f3b02471a535a69220916148e82be3fb1811ff1697fe72faa754b2`.

The scripted browser control uses the D0 run list and a synthetic scoring fixture.
The second route hides the example after successful preparation.
Both attempts submit the expected answers. Neither supplies the required hydraulic archives.
The removed example fails independently of any submitted answer or claimed result.
A passing dry run requires both observations and two failed missions.
There were no blind testers or scored Studio missions.

| Control | Example visible | Route witnessed | Mission success |
|---|---|---|---|
| example-present | True | True | False |
| example-removed | False | True | False |

**Dry-run checks passed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| example-present | submitted | 1 | 1.550 | False | 0 | False |
| example-removed | submitted | 1 | 1.536 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

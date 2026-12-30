# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `68d247548f3b0654a74988e54295b15ae4c99431`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `88b830ab4c92bff9f3b4fdc74bd88423f79b382d57292d05c5a64319efdf1990`.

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
| example-present | submitted | 1 | 1.549 | False | 0 | False |
| example-removed | submitted | 1 | 1.552 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

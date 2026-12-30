# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `18e82b801fc9c9de765c2920b8f2c0ef80089333`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `702571b46721309b1119cd978216c0b78493d81a40ac4b0b350d9d1b19a1a8b5`.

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
| example-present | submitted | 1 | 1.540 | False | 0 | False |
| example-removed | submitted | 1 | 1.550 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

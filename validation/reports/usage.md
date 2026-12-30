# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `533918f0d383f01183c783a073eda1880b5eaa83`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `305943478b5eecaa3f79de883f4e4b7033151f1501ced5d001d127a329e9eb37`.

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
| example-present | submitted | 1 | 1.542 | False | 0 | False |
| example-removed | submitted | 1 | 1.549 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `768fc1203fdec17659a92fbace38a7c390166960`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `cdcb2335d71fb52d4b3f5334a9655a0421906dac5882b741cd810c5ee6d0aa71`.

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
| example-present | submitted | 1 | 1.545 | False | 0 | False |
| example-removed | submitted | 1 | 1.536 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

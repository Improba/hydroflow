# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `0aaf3caa2104a9d33ade9539853859b53fcce165`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `af7c33a614d0f01d1704fb2fd5c7ac3d5267283ec4331b7b61eaf18df0fd19e5`.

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
| example-removed | submitted | 1 | 1.545 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

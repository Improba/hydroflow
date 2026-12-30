# Studio runner dry run

Local execution with the [usage runner](../usage/runner.md).

- Revision `c4587bf2e3425f9445a2b3b5d231c63dbbd8b5ca`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `7e8add24a9f7627613c660ead92daff93c4a034fb6aa8e2751873c17d5a56b42`.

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
| example-present | submitted | 1 | 1.563 | False | 0 | False |
| example-removed | submitted | 1 | 1.554 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

The intact screen lacks the hydraulic run pair. The broken route fails the example availability check.

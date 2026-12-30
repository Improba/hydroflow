# Studio mission batch

Local execution with the [usage runner](../../../../usage/runner.md).

- Revision `f6480130b1322aabd3ef96a88d092019b5c91a5a`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `695b9c94bb1101495094c5e606d5c2ab92289545e529d3be1862e980c3ad7944`.

Wrong readings 0. Unhandled console errors 0.
Unexecuted or unverifiable attempts 3.
The assessment concerns these agent attempts only. Human usability remains unmeasured.

| Mission | Model | Tier | Successes | Attempts | Abandonments |
|---|---|---|---|---|---|
| review-quality | gpt-6.2-sol | main | 3 | 3 | 0 |
| review-quality | gpt-6.1-terra | main | 3 | 3 | 0 |
| review-quality | gpt-6-luna | small | 3 | 3 | 0 |
| recover-terrain | gpt-6.2-sol | main | 3 | 3 | 0 |
| recover-terrain | gpt-6.1-terra | main | 3 | 3 | 0 |
| recover-terrain | gpt-6-luna | small | 0 | 3 | 0 |
| bed-source | gpt-6.2-sol | main | 3 | 3 | 0 |
| bed-source | gpt-6.1-terra | main | 3 | 3 | 0 |
| bed-source | gpt-6-luna | small | 2 | 3 | 1 |

Small-model-only failures include recover-terrain, bed-source.

**Batch checks failed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| 01-review-quality | submitted | 1 | 10.905 | False | 0 | True |
| 02-review-quality | submitted | 1 | 9.088 | False | 0 | True |
| 03-review-quality | submitted | 1 | 10.539 | False | 0 | True |
| 04-review-quality | submitted | 1 | 8.959 | False | 0 | True |
| 05-review-quality | submitted | 1 | 8.409 | False | 0 | True |
| 06-review-quality | submitted | 1 | 8.163 | False | 0 | True |
| 07-review-quality | submitted | 1 | 9.264 | False | 0 | True |
| 08-review-quality | submitted | 1 | 9.669 | False | 0 | True |
| 09-review-quality | submitted | 1 | 10.708 | False | 0 | True |
| 10-recover-terrain | submitted | 24 | 153.322 | True | 0 | True |
| 11-recover-terrain | submitted | 27 | 169.994 | True | 0 | True |
| 12-recover-terrain | submitted | 28 | 182.833 | True | 0 | True |
| 13-recover-terrain | submitted | 24 | 130.182 | True | 0 | True |
| 14-recover-terrain | submitted | 25 | 134.987 | True | 0 | True |
| 15-recover-terrain | submitted | 25 | 129.219 | True | 0 | True |
| 16-recover-terrain | submitted | 5 | 82.547 | False | 0 | False |
| 17-recover-terrain | submitted | 11 | 162.867 | False | 0 | False |
| 18-recover-terrain | execution_error | 3 | 54.686 | False | 0 | False |
| 19-bed-source | submitted | 4 | 30.062 | False | 0 | True |
| 20-bed-source | submitted | 4 | 24.662 | False | 0 | True |
| 21-bed-source | submitted | 4 | 27.080 | False | 0 | True |
| 22-bed-source | submitted | 2 | 35.474 | False | 0 | True |
| 23-bed-source | submitted | 2 | 13.742 | False | 0 | True |
| 24-bed-source | submitted | 1 | 9.245 | False | 0 | True |
| 25-bed-source | submitted | 2 | 12.380 | False | 0 | True |
| 26-bed-source | submitted | 2 | 11.708 | False | 0 | True |
| 27-bed-source | budget_exhausted | 15 | 66.620 | True | 0 | False |

The private trace contains the detailed metrics and immediate observations.

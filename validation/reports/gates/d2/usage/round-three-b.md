# Studio mission batch

Local execution with the [usage runner](../../../../usage/runner.md).

- Revision `b495ae7c6f7687ac6a1e8218ef34087bcea38523`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `b222f12d0a534968fdb7f97fe6183764a0711c502553185b174378f37c5c7f07`.

Wrong readings 0. Unhandled console errors 0.
Unexecuted or unverifiable attempts 3.
The assessment concerns these agent attempts only. Human usability remains unmeasured.

| Mission | Model | Tier | Successes | Attempts | Abandonments |
|---|---|---|---|---|---|
| review-quality | gpt-6.2-sol | main | 3 | 3 | 0 |
| review-quality | gpt-6.1-terra | main | 3 | 3 | 0 |
| review-quality | gpt-6-luna | small | 3 | 3 | 0 |
| recover-terrain | gpt-6.2-sol | main | 3 | 3 | 0 |
| recover-terrain | gpt-6.1-terra | main | 2 | 3 | 1 |
| recover-terrain | gpt-6-luna | small | 0 | 3 | 0 |
| bed-source | gpt-6.2-sol | main | 3 | 3 | 0 |
| bed-source | gpt-6.1-terra | main | 3 | 3 | 0 |
| bed-source | gpt-6-luna | small | 3 | 3 | 0 |

Small-model-only failures include no missions.

**Batch checks failed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| 01-review-quality | submitted | 1 | 9.115 | False | 0 | True |
| 02-review-quality | submitted | 1 | 11.304 | False | 0 | True |
| 03-review-quality | submitted | 1 | 10.337 | False | 0 | True |
| 04-review-quality | submitted | 1 | 9.166 | False | 0 | True |
| 05-review-quality | submitted | 1 | 8.214 | False | 0 | True |
| 06-review-quality | submitted | 1 | 11.729 | False | 0 | True |
| 07-review-quality | submitted | 1 | 15.012 | False | 0 | True |
| 08-review-quality | submitted | 1 | 8.106 | False | 0 | True |
| 09-review-quality | submitted | 1 | 9.859 | False | 0 | True |
| 10-recover-terrain | submitted | 25 | 151.233 | True | 0 | True |
| 11-recover-terrain | submitted | 24 | 139.436 | True | 0 | True |
| 12-recover-terrain | submitted | 25 | 145.063 | True | 0 | True |
| 13-recover-terrain | budget_exhausted | 30 | 142.970 | True | 0 | False |
| 14-recover-terrain | submitted | 26 | 135.607 | True | 0 | True |
| 15-recover-terrain | submitted | 27 | 137.010 | True | 0 | True |
| 16-recover-terrain | execution_error | 3 | 112.653 | False | 0 | False |
| 17-recover-terrain | submitted | 6 | 122.716 | False | 0 | False |
| 18-recover-terrain | execution_error | 5 | 190.328 | False | 0 | False |
| 19-bed-source | submitted | 4 | 27.115 | False | 0 | True |
| 20-bed-source | submitted | 1 | 8.908 | False | 0 | True |
| 21-bed-source | submitted | 1 | 13.470 | False | 0 | True |
| 22-bed-source | submitted | 1 | 7.656 | False | 0 | True |
| 23-bed-source | submitted | 3 | 20.181 | False | 0 | True |
| 24-bed-source | submitted | 2 | 13.072 | False | 0 | True |
| 25-bed-source | submitted | 2 | 21.832 | False | 0 | True |
| 26-bed-source | submitted | 2 | 16.917 | False | 0 | True |
| 27-bed-source | submitted | 1 | 15.308 | False | 0 | True |

The private trace contains the detailed metrics and immediate observations.

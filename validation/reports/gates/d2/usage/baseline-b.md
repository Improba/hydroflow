# Studio mission batch

Local execution with the [usage runner](../../../../usage/runner.md).

- Revision `cd1bf736c11e1e64528ae1ba652ba471433ad6e1`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `b2035ca4d9c67a59bde82bbfc6a046cfcd11f627c33a76835d93f4169b10df42`.

Wrong readings 1. Unhandled console errors 0.
Unexecuted or unverifiable attempts 4.
The assessment concerns these agent attempts only. Human usability remains unmeasured.

| Mission | Model | Tier | Successes | Attempts | Abandonments |
|---|---|---|---|---|---|
| review-quality | gpt-6.2-sol | main | 3 | 3 | 0 |
| review-quality | gpt-6.1-terra | main | 3 | 3 | 0 |
| review-quality | gpt-6-luna | small | 0 | 3 | 0 |
| recover-terrain | gpt-6.2-sol | main | 0 | 3 | 3 |
| recover-terrain | gpt-6.1-terra | main | 0 | 3 | 3 |
| recover-terrain | gpt-6-luna | small | 0 | 3 | 1 |
| bed-source | gpt-6.2-sol | main | 3 | 3 | 0 |
| bed-source | gpt-6.1-terra | main | 3 | 3 | 0 |
| bed-source | gpt-6-luna | small | 0 | 3 | 3 |

Small-model-only failures include review-quality, bed-source.

**Batch checks failed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| 01-review-quality | submitted | 3 | 19.806 | False | 0 | True |
| 02-review-quality | submitted | 2 | 11.392 | False | 0 | True |
| 03-review-quality | submitted | 2 | 13.941 | False | 0 | True |
| 04-review-quality | submitted | 3 | 15.794 | False | 0 | True |
| 05-review-quality | submitted | 2 | 11.136 | False | 0 | True |
| 06-review-quality | submitted | 2 | 10.802 | False | 0 | True |
| 07-review-quality | execution_error | 0 | 5.949 | False | 0 | False |
| 08-review-quality | submitted | 1 | 16.231 | False | 0 | False |
| 09-review-quality | submitted | 0 | 3.633 | False | 0 | False |
| 10-recover-terrain | budget_exhausted | 30 | 180.153 | True | 0 | False |
| 11-recover-terrain | budget_exhausted | 30 | 156.206 | True | 0 | False |
| 12-recover-terrain | budget_exhausted | 30 | 172.804 | True | 0 | False |
| 13-recover-terrain | budget_exhausted | 30 | 118.318 | True | 0 | False |
| 14-recover-terrain | budget_exhausted | 30 | 130.909 | True | 0 | False |
| 15-recover-terrain | budget_exhausted | 30 | 130.837 | True | 0 | False |
| 16-recover-terrain | submitted | 2 | 37.635 | False | 0 | False |
| 17-recover-terrain | execution_error | 0 | 5.524 | False | 0 | False |
| 18-recover-terrain | tester_abandoned | 0 | 12.140 | False | 0 | False |
| 19-bed-source | submitted | 5 | 46.760 | False | 0 | True |
| 20-bed-source | submitted | 4 | 27.560 | False | 0 | True |
| 21-bed-source | submitted | 9 | 67.068 | False | 0 | True |
| 22-bed-source | submitted | 4 | 18.567 | False | 0 | True |
| 23-bed-source | submitted | 2 | 10.121 | False | 0 | True |
| 24-bed-source | submitted | 2 | 10.525 | False | 0 | True |
| 25-bed-source | tester_abandoned | 1 | 21.331 | False | 0 | False |
| 26-bed-source | tester_abandoned | 2 | 19.595 | False | 0 | False |
| 27-bed-source | tester_abandoned | 2 | 11.637 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

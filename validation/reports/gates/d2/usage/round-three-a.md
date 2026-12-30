# Studio mission batch

Local execution with the [usage runner](../../../../usage/runner.md).

- Revision `b495ae7c6f7687ac6a1e8218ef34087bcea38523`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `587e9fdd8094f4045a0fb7d04cbf5aa49722ffee3a8e3814e7629f880514b754`.

Wrong readings 0. Unhandled console errors 0.
Unexecuted or unverifiable attempts 6.
The assessment concerns these agent attempts only. Human usability remains unmeasured.

| Mission | Model | Tier | Successes | Attempts | Abandonments |
|---|---|---|---|---|---|
| first-study | gpt-6.2-sol | main | 3 | 3 | 0 |
| first-study | gpt-6.1-terra | main | 3 | 3 | 0 |
| first-study | gpt-6-luna | small | 0 | 3 | 1 |
| bridge-peak | gpt-6.2-sol | main | 3 | 3 | 0 |
| bridge-peak | gpt-6.1-terra | main | 3 | 3 | 0 |
| bridge-peak | gpt-6-luna | small | 2 | 3 | 0 |
| compare-depths | gpt-6.2-sol | main | 3 | 3 | 0 |
| compare-depths | gpt-6.1-terra | main | 3 | 3 | 0 |
| compare-depths | gpt-6-luna | small | 0 | 3 | 0 |

Small-model-only failures include first-study, bridge-peak, compare-depths.

**Batch checks failed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| 01-first-study | submitted | 27 | 206.408 | False | 0 | True |
| 02-first-study | submitted | 27 | 174.751 | False | 0 | True |
| 03-first-study | submitted | 27 | 192.703 | False | 0 | True |
| 04-first-study | submitted | 23 | 136.831 | False | 0 | True |
| 05-first-study | submitted | 23 | 133.155 | False | 0 | True |
| 06-first-study | submitted | 20 | 132.611 | False | 0 | True |
| 07-first-study | submitted | 5 | 59.446 | False | 0 | False |
| 08-first-study | execution_error | 4 | 122.673 | False | 0 | False |
| 09-first-study | tester_abandoned | 4 | 121.921 | False | 0 | False |
| 10-bridge-peak | submitted | 2 | 21.815 | False | 0 | True |
| 11-bridge-peak | submitted | 2 | 18.988 | False | 0 | True |
| 12-bridge-peak | submitted | 2 | 21.206 | False | 0 | True |
| 13-bridge-peak | submitted | 2 | 16.864 | False | 0 | True |
| 14-bridge-peak | submitted | 2 | 20.598 | False | 0 | True |
| 15-bridge-peak | submitted | 2 | 17.161 | False | 0 | True |
| 16-bridge-peak | execution_error | 4 | 55.096 | False | 0 | False |
| 17-bridge-peak | submitted | 2 | 27.784 | False | 0 | True |
| 18-bridge-peak | submitted | 2 | 20.928 | False | 0 | True |
| 19-compare-depths | submitted | 5 | 38.865 | False | 0 | True |
| 20-compare-depths | submitted | 5 | 32.095 | False | 0 | True |
| 21-compare-depths | submitted | 5 | 34.327 | False | 0 | True |
| 22-compare-depths | submitted | 5 | 28.673 | False | 0 | True |
| 23-compare-depths | submitted | 5 | 39.680 | False | 0 | True |
| 24-compare-depths | submitted | 5 | 39.539 | False | 0 | True |
| 25-compare-depths | execution_error | 1 | 25.512 | False | 0 | False |
| 26-compare-depths | execution_error | 2 | 21.781 | False | 0 | False |
| 27-compare-depths | execution_error | 5 | 70.938 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

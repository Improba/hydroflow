# Studio mission batch

Local execution with the [usage runner](../../../../usage/runner.md).

- Revision `cd1bf736c11e1e64528ae1ba652ba471433ad6e1`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `ee70e30a2fc6937e8ad1f599daba23f59bc3de7ccf74b3791e907363c87840b0`.

Wrong readings 0. Unhandled console errors 0.
Unexecuted or unverifiable attempts 4.
The assessment concerns these agent attempts only. Human usability remains unmeasured.

| Mission | Model | Tier | Successes | Attempts | Abandonments |
|---|---|---|---|---|---|
| first-study | gpt-6.2-sol | main | 3 | 3 | 0 |
| first-study | gpt-6.1-terra | main | 2 | 3 | 1 |
| first-study | gpt-6-luna | small | 0 | 3 | 3 |
| bridge-peak | gpt-6.2-sol | main | 3 | 3 | 0 |
| bridge-peak | gpt-6.1-terra | main | 3 | 3 | 0 |
| bridge-peak | gpt-6-luna | small | 0 | 3 | 0 |
| compare-depths | gpt-6.2-sol | main | 3 | 3 | 0 |
| compare-depths | gpt-6.1-terra | main | 1 | 3 | 2 |
| compare-depths | gpt-6-luna | small | 0 | 3 | 2 |

Small-model-only failures include bridge-peak.

**Batch checks failed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| 01-first-study | submitted | 24 | 194.304 | False | 0 | True |
| 02-first-study | submitted | 24 | 181.418 | False | 0 | True |
| 03-first-study | submitted | 26 | 165.471 | False | 0 | True |
| 04-first-study | submitted | 40 | 189.262 | True | 0 | True |
| 05-first-study | submitted | 25 | 129.047 | False | 0 | True |
| 06-first-study | budget_exhausted | 42 | 207.036 | True | 0 | False |
| 07-first-study | tester_abandoned | 0 | 2.591 | False | 0 | False |
| 08-first-study | tester_abandoned | 2 | 12.497 | False | 0 | False |
| 09-first-study | tester_abandoned | 0 | 2.451 | False | 0 | False |
| 10-bridge-peak | submitted | 3 | 20.201 | False | 0 | True |
| 11-bridge-peak | submitted | 3 | 19.892 | False | 0 | True |
| 12-bridge-peak | submitted | 3 | 18.179 | False | 0 | True |
| 13-bridge-peak | submitted | 11 | 57.498 | True | 0 | True |
| 14-bridge-peak | submitted | 11 | 53.538 | True | 0 | True |
| 15-bridge-peak | submitted | 3 | 19.362 | False | 0 | True |
| 16-bridge-peak | execution_error | 1 | 7.468 | False | 0 | False |
| 17-bridge-peak | execution_error | 3 | 18.305 | False | 0 | False |
| 18-bridge-peak | execution_error | 1 | 7.273 | False | 0 | False |
| 19-compare-depths | submitted | 11 | 62.854 | False | 0 | True |
| 20-compare-depths | submitted | 13 | 89.321 | False | 0 | True |
| 21-compare-depths | submitted | 11 | 64.163 | False | 0 | True |
| 22-compare-depths | submitted | 16 | 91.399 | True | 0 | True |
| 23-compare-depths | tester_abandoned | 5 | 29.215 | False | 0 | False |
| 24-compare-depths | budget_exhausted | 21 | 116.972 | True | 0 | False |
| 25-compare-depths | tester_abandoned | 0 | 7.371 | False | 0 | False |
| 26-compare-depths | tester_abandoned | 1 | 11.492 | False | 0 | False |
| 27-compare-depths | execution_error | 1 | 15.247 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

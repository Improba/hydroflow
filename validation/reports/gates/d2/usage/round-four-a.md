# Studio mission batch

Local execution with the [usage runner](../../../../usage/runner.md).

- Revision `f6480130b1322aabd3ef96a88d092019b5c91a5a`, clean tracked checkout. Browser Chrome 159.0.8154.107.
- Local compressed trace SHA-256 `e0d2c920eb2892fcdb071cf72cf80f4760bcdf834bb0f3fcbcc6902d623157d1`.

Wrong readings 1. Unhandled console errors 0.
Unexecuted or unverifiable attempts 4.
The assessment concerns these agent attempts only. Human usability remains unmeasured.

| Mission | Model | Tier | Successes | Attempts | Abandonments |
|---|---|---|---|---|---|
| first-study | gpt-6.2-sol | main | 3 | 3 | 0 |
| first-study | gpt-6.1-terra | main | 3 | 3 | 0 |
| first-study | gpt-6-luna | small | 0 | 3 | 0 |
| bridge-peak | gpt-6.2-sol | main | 3 | 3 | 0 |
| bridge-peak | gpt-6.1-terra | main | 3 | 3 | 0 |
| bridge-peak | gpt-6-luna | small | 3 | 3 | 0 |
| compare-depths | gpt-6.2-sol | main | 3 | 3 | 0 |
| compare-depths | gpt-6.1-terra | main | 3 | 3 | 0 |
| compare-depths | gpt-6-luna | small | 1 | 3 | 0 |

Small-model-only failures include first-study, compare-depths.

**Batch checks failed.**

| Attempt | Status | Actions | Seconds | Difficulty flag | Console errors | Success |
|---|---|---|---|---|---|---|
| 01-first-study | submitted | 28 | 210.840 | True | 0 | True |
| 02-first-study | submitted | 23 | 174.577 | False | 0 | True |
| 03-first-study | submitted | 27 | 201.646 | False | 0 | True |
| 04-first-study | submitted | 20 | 132.104 | False | 0 | True |
| 05-first-study | submitted | 22 | 145.128 | False | 0 | True |
| 06-first-study | submitted | 20 | 125.378 | False | 0 | True |
| 07-first-study | execution_error | 1 | 10.528 | False | 0 | False |
| 08-first-study | execution_error | 2 | 14.900 | False | 0 | False |
| 09-first-study | execution_error | 2 | 28.294 | False | 0 | False |
| 10-bridge-peak | submitted | 2 | 18.800 | False | 0 | True |
| 11-bridge-peak | submitted | 2 | 18.549 | False | 0 | True |
| 12-bridge-peak | submitted | 2 | 24.184 | False | 0 | True |
| 13-bridge-peak | submitted | 2 | 16.691 | False | 0 | True |
| 14-bridge-peak | submitted | 2 | 16.798 | False | 0 | True |
| 15-bridge-peak | submitted | 2 | 15.866 | False | 0 | True |
| 16-bridge-peak | submitted | 3 | 24.927 | False | 0 | True |
| 17-bridge-peak | submitted | 4 | 29.823 | False | 0 | True |
| 18-bridge-peak | submitted | 4 | 24.211 | False | 0 | True |
| 19-compare-depths | submitted | 5 | 40.356 | False | 0 | True |
| 20-compare-depths | submitted | 5 | 37.791 | False | 0 | True |
| 21-compare-depths | submitted | 5 | 36.928 | False | 0 | True |
| 22-compare-depths | submitted | 5 | 30.444 | False | 0 | True |
| 23-compare-depths | submitted | 5 | 29.227 | False | 0 | True |
| 24-compare-depths | submitted | 5 | 32.764 | False | 0 | True |
| 25-compare-depths | submitted | 5 | 34.414 | False | 0 | True |
| 26-compare-depths | submitted | 6 | 72.345 | False | 0 | False |
| 27-compare-depths | execution_error | 2 | 38.600 | False | 0 | False |

The private trace contains the detailed metrics and immediate observations.

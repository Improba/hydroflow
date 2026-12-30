# Córdoba steady comparison, no stage score

Agents ran the eight registered experiments with the [frozen settings](../../../../cases/m01-ressauts-obstacle/case.toml).
The [extended report](etendu.json) retains `execution-error` and an empty
metric list. The profile returned exit code 2. M01 is a preregistered
measurement comparison. Its result is unsuccessful and cannot support
a numerical assertion about the 0.2 mm target. A comparison of the last
available surfaces would change the experiment.

## No qualifying windows in experiments 1 to 7

Every 10 s the verifier compares the entire depth field and the two
discharge components against the previous fields. The joint change here
means the larger of the two relative L1 changes. At each of three
consecutive observations this value must be strictly below 1e-10.
The [ledger audit](audit.py) rechecks the decisions and volume arithmetic
from the archived summaries. It does not recompute the intermediate
fields or infer why the remaining changes persist.

| Run | Accepted steps | Smallest joint change | Peak relative volume residual |
|---|---:|---:|---:|
| 1 | 813204 | 7.522e-09 | 4.597e-14 |
| 2 | 786732 | 3.408e-09 | 5.335e-14 |
| 3 | 753836 | 7.169e-09 | 3.648e-14 |
| 4 | 716761 | 9.823e-10 | 1.292e-12 |
| 5 | 689981 | 6.232e-09 | 5.889e-13 |
| 6 | 813633 | 6.097e-09 | 3.303e-14 |
| 7 | 766007 | 1.891e-07 | 3.896e-14 |

Across 5,340,154 accepted updates in 1,400 complete windows, no
individual window qualified. Even the smallest joint change exceeded
the limit by a factor of 9.82. The maximum absolute volume residual
was 1.98e-10 m³. A small global residual can coexist with local
changes. These histories alone cannot distinguish transient dynamics,
changes in step size, or numerical oscillation. Treat all seven final
profiles as diagnostic only. No steady observation has been compared
to a station.

## Experiment 8 stopped in the first window

An independent reviewer rebuilt the input from the verified profile and
repeated the failure with the identical release CLI. The [full message](outlet.txt)
identifies the east boundary at cell 995, step 1119, at 3.949652706848168 s.
The interior normal Froude number was 0.9990143. At the prescribed face,
normal speed was 1.2165725 m/s and wave speed was 1.2164679 m/s.
The resulting ratio of 1.0000860 violates the requirement for a
strictly subcritical trace. Prescribing a stage assumes an incoming
characteristic. Here both acoustic characteristics at the trace point
outwards. Stopping protects the validity of the boundary calculation.
Silently changing to a free outlet would change the registered case.

The summary counts steps and elapsed time only in complete windows.
For this experiment both counters are zero, and the saved sidewall
profile is the initial one. The failure time is in the diagnostic.
The archive includes the error returned by the verifier, which truncates
long messages. Its temporary file names identify no reusable inputs.

## How to check

Use the [verified workbook](scope.md) with `DATA_CACHE` set. From the
repository root, write the generated input to a new local file.

```sh
mkdir -p .work
python3 -I -B scripts/cordoba.py >.work/cordoba-inputs.json
python3 -B validation/reports/gates/d1/evidence/audit.py .work/cordoba-inputs.json
```

The [scope review](scope.md) distinguishes steady and transient data.
Investigate convergence and compatible outflow regimes separately.
Retain these results unchanged if an improved comparison is registered.

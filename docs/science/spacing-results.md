# One launch, two accuracy requirements

In the [fixed two-band experiment](packet-spacing.md), one vertical
coefficient met all seven requirements at the far probe and failed four
at the near probe. Both two-coefficient choices and the three-coefficient
control met every requirement at both probes. This warrants a cost test.
It leaves the [shared-state transition rejection](patch-trial.md#decision-on-30-december-2026)
in force and the accuracy indicator deferred.

## What changed with distance?

The near window includes a large short-wave contribution. At the far
probe the long wave dominates the same window. The [Airy reference](../../validation/reports/research/spacing-reference.json)
bounds the short contribution throughout the distant region under the
stated binary64 assumptions. No band was removed from any scored signal.

| Uniform space | Coefficients | Near elevation error | Near pressure error | Far elevation error | Far pressure error |
|---|---:|---:|---:|---:|---:|
| One | 1 | 1.5403 | 1.4993 | 0.02124 | 0.01512 |
| Reduced | 2 | 0.01715 | 0.01628 | 0.000226 | 0.000158 |
| Cubic | 2 | 0.01003 | 0.00831 | 0.000163 | 0.000052 |
| Quintic | 3 | <0.00001 | <0.00002 | <0.00001 | <0.00001 |

These are relative L2 errors in right-going elevation and raw bed
pressure, each limited to 0.35. At the near probe the one-coefficient
peak ratio was 0.855 against a minimum of 0.90. Its best correlation
lag was +27.125 s, about 4.75 short carrier periods against a limit of
one eighth. A small pressure RMS difference alone would miss the error
in the pressure history. The [complete results](../../validation/reports/research/spacing-results.json)
include both successes and misses for all gates.

## Independent calculation

The [primary calculation](../../scripts/research/measure_spacing.py)
integrates monomial products as fractions before solving the vertical
energy problem in binary64. Each mode starts at the same Airy elevation
and discharge. Both propagation directions are retained when the model
speed differs from the Airy speed. The [independent replay](../../scripts/research/spacing_replay.py)
uses six-point Gauss quadrature and real travelling waves. The largest
launch discrepancy was below 3e-17 in single-band units. All modal and
probe discrepancies were below 1e-13 against the fixed limit of 1e-10.

Reproduce from the root with Python 3.12.3 and NumPy 2.6.0 on Linux.
The script checks the frozen records, reruns the reference and scorer
controls and exercises six additional fault checks.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python3 -I -B scripts/research/measure_spacing.py > spacing-results.json
cmp spacing-results.json validation/reports/research/spacing-results.json
```

## Limit of the decision

Each run uses one space over the entire periodic domain, with analytical
horizontal and time evolution, linear waves and zero current and shear.
The distant result says nothing about the error accumulated before a wave
enters that region in a mixed calculation. No change of detail, coupling,
runtime advantage or production solver is qualified. The [next test](../plans/adaptive-physics.md#spatial-need)
must compare costs at matched requirements before considering a switch.

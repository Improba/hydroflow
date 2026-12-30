# Second-order trial

The [decision](../../../../../docs/architecture/adr/0014-second-order.md)
keeps the existing first-order solver. The [generated table](table.md)
records every paired comparison. The [protocol](protocol.md) was frozen
at `30bb7a45ec9838bb235024145b366cdfcd7aaa3b` before any trial run.
The engine base was `1c12d2681ef855913be95a5f181ac6e048741e08`.
The local disposable build used `c45359fa230f505e94cbc6db652ab76c6256f345`.
Its code does not ship. The [manifest](manifest.json) preserves source,
binary, toolchain, input, control and output identities.

## Read the comparison

O1 means the reference discretization. O2 means a limited two-stage
prototype for wet cells. Both solve the same depth-averaged equations.
The test changes spatial resolution and the numerical method. The A12
strip has four rows at each spacing. L10 covers a fixed square.
The elapsed times include integration setup, both stages and retries
but exclude loading input, the verification of final fields and writing
output. Each timing used one worker in the same release process.

All 21 configurations completed. The nine analytical O1 runs reproduced
the accepted step counts. The 100 positive timing observations came from
five paired repetitions at each of 20 configurations. O2 was slower in
every paired repetition for each A12 comparison, even though its depth
error fell. Such timings depend on this implementation and machine.

At Córdoba the first experiment supplies measured forcing and bed data.
The test compares bed representation at 174 stations, numerical fields
and conservation during the first simulated second. The finer numerical
reference shares biases with O1. On a common grid, the maximum discrepancy
in longitudinal discharge increases with O2 while the depth discrepancy
decreases. The [failed steady comparison](../evidence/steady.md) stands.
There is no observed stage at this numerical startup time. The trial
cannot establish improved agreement with measured water levels.
Attribution and licence for the derived data appear in the [table](table.md).

## Verification and replay

Independent agents reviewed the protocol, solver and driver separately
before execution. The initial driver checked volume alone at step zero.
The reviewer required bitwise checks on all three input fields, verification
of all reference bytes, inclusion of setup in timing and retention of
unaffected metrics when another timing or grid fails. The revised driver
rejected twelve adverse fixtures and two native initial-state faults.
An independent reviewer recomputed errors from the final fields, both
slopes, time ratios, bed differences and restricted-grid comparisons.
See the [review record](https://github.com/Improba/hydroflow/pull/47).

The archive supports independent analysis without the disposable solver.
It contains the [studies](inputs.json.gz), [step histories, times and final
fields](engine.json.gz) and [analysis inputs](analysis-inputs.json.gz).
The program verifies compressed and uncompressed bytes, reruns the Python
controls and checks the recorded native rejections. It reconstructs the
table from the observations. It does not repeat the timing measurements.
From the repository root with Python 3.11 or later run

```sh
d=validation/reports/gates/d1/order
python3 -B "$d/replay.py" | diff -u "$d/table.md" -
python3 -B "$d/replay.py" --json
```

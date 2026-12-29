# Audit proposed thresholds

`apply_thresholds.py` audits the order-one proposals for A1 through A12 against the oracle JSON. It reports the input hash and proposes no changes to the cases.

```sh
python3 validation/references/thresholds/apply_thresholds.py <oracle-thresholds.json>
```

The program recomputes the candidate values and checks the metric names, inequality direction, threshold basis and proposed comparison times for steady cases. For A12 it uses the minimum order across all adjacent grid pairs. For error-level cases it records whether at least one deliberately degraded oracle run crosses a candidate and calls out the missing equal-grid comparison with a third-party code.

A mixed case retains the floating-point basis of its invariant metrics. Resolve how to represent those metrics before recording thresholds. Use the same grid, boundaries and norm as the case, collect the evidence required by the [protocol](../../../docs/science/protocol.md), and obtain written agreement before setting thresholds or marking cases ready.

Requires Python 3.11 or later.

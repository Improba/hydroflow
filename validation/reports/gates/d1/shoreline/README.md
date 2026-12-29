# Verification of advancing and retreating shorelines

Agent verification of the locked cases using the technical CLI on the
reference workstation. The engine author worked in a clean room. Separate
agents prepared studies, checked the full traces, and compared the
results with the independently frozen references. No threshold changed.

| Report | Coverage |
|---|---|
| [Smoke](smoke.json) | Existing wet controls plus A02, both A06 and both A11 verdicts |
| [Rapid](rapide.json) | Five grids for both L01 dam breaks and the L09 building |
| [Standard](standard.json) | L02 accuracy and full volume history over ten periods for both basins |
| [Reference inputs](../basins/README.md) | Source hashes, exact initial fields, time sampling and adverse controls |
| [Unscored sensitivity](../cutoff/README.md) | Varying the dry convention without changing stored depths |

## A probe can miss the front

The [sample comparison](probes.json) uses the exact Ritter cell means at
the same accepted times as A06. It uses the same strict 1 micrometre depth
criterion on each side. The script checks the reference at six seconds
against the locked CSV and matches each solver trace to its sensitivity
baseline by hash. Each probe samples the first row or column of its strip.

The original probe at 7.5125 m remained dry through six seconds in both
orientations. The exact cell average ended at about 6.65 micrometres.
The first observation prompted the additional probe at 6.0125 m. Here the
simulated arrival was about half a second later than the analytical arrival
on this sampling schedule. Both probes are exploratory. Neither enters
the pass criteria. A small integrated depth error cannot guarantee a
correct arrival time. No field data or transient qualification is implied.

## Replay

From the repository root at the source revision in the reports, fetch
the locked dependencies and prepare the [basin inputs](../basins/README.md).
Use the pinned Python environment for the analytical comparison.

```sh
export CARGO_PROFILE=release
scripts/validate.sh smoke
scripts/validate.sh rapide
scripts/validate.sh standard
```

Run the following from the checkout containing the archived evidence.

```sh
report=validation/reports/gates/d1/shoreline
python3 -B "$report/probes.py" "$report/smoke.json" | diff -u "$report/probes.json" -
```

The execution report covers the initial state and all accepted updates.
For L02 the CLI shortens the last update of each tenth-period interval.
The final state becomes the next input. The [protocol](../../../../../docs/science/protocol.md)
defines the trace hash chain and volume accounting. L08 awaits worker
selection. Other skipped cases lack the capabilities listed in the reports.

## Interpreting the results

The [standard report](standard.json) records about 0.6% planar and 53.9%
radial amplitude error in the last period. Both remain within their frozen
first-order limits. Excellent volume conservation does not imply reliable
amplitude over many cycles. Do not extrapolate to field forecasts.

One local timing sample at the same revision took 9.14 s through the
[wrapper](smoke-1.json) and 9.39 s for the [executable](xtask-1.json).
The [negative control](control-1.json) failed as intended. Only the smoke
times in the [measurement log](../../../measurements.jsonl) cover real
hydraulics. The archive throughput and memory sample uses the synthetic
worker. These single observations serve as a trend check.

# R-D3 probe applicability correction

The [third mockup review](../usage/README.md) found that the fictional bridge peak
could be mistaken for an applicable result. This correction addresses that single
finding after the three design iterations. The historical review and its recordings
remain available at the same links.

## Bridge and comparison

The original 181 bridge samples per scenario are retained. The peak and its
applicability appear together in [Results](results.png) and in both variant rows.
Both runs lack an exclusion mask. Variants shows their recorded peaks for inspection
and blocks their comparison by withholding the difference. [Lightweight Plan](plan.png)
carries the same applicability warning in either projection.

The Variants selector operates on a separate unitless test grid. The excluded
square spans 1 to 3 on each axis. Point A stays at (4, 2). The selector moves
point B or removes the mask. Only a pair outside the square passes this mask
check. A pass establishes only the two positions relative to this square and
cannot change the Arvenne readings or their comparison status.

| Control | Expected position of B | Expected mask check |
|---|---|---|
| [Mask missing](compare-plan-missing.png) | Unverified at (2, 2) | Blocked |
| [Inside](compare-plan-inside.png) | Inside at (2, 2) | Blocked |
| [Edge](compare-plan-edge.png) | On the right edge at (3, 2), treated as excluded | Blocked |
| [Outside](compare-plan-outside.png) | Outside at (4, 2) | Passes the synthetic check |

The [layout measurements](measurements.json) record 228 observations on the nine
static mockups at 1280 × 720, 1440 × 900 and 1920 × 1080. The browser exercised all
four mask cases and the return to a missing mask in both projections. It checked
that both recorded Arvenne peaks stayed unverified and the comparison remained
blocked. Every observation passed the existing minimum contrast, target size
and viewport fit criteria. An intermediate run found 9 CSS px of vertical
overflow on Variants at 1280 × 720. Reducing the padding of the synthetic panel
at short desktop heights resolved it.

## Reyran

The Reyran extract has no exclusion mask. [Plan](reyran-plan.png) and
[Relief](reyran-relief.png) label the selected map probe, depth and speed charts,
selected sample, hover preview and map cell readout as unverified. The
[field replay](field-witnesses.json) checked all three probes in both projections
at 1440 × 900 and 390 × 844. It checked the archived sample at 155 s against the
original series and the map cell at 150 s against the independent values in the
extract manifest. The same replay exercised timeline and chart interactions
and recorded zero external requests or browser errors.

## Replay

From the repository root, use the [pinned field dependencies](../../../../../docs/design/mockups/field/README.md)
and write captures into the ignored work directory:

```bash
HYDROFLOW_LOT=R-D3 node validation/reports/gates/r0/probe-review/measure-layout.cjs
HYDROFLOW_CHROME_ANGLE=swiftshader HYDROFLOW_LOT=R-D3 \
  node docs/design/mockups/field/serve.mjs .work/probe-review/field
```

These checks cover the missing-mask behavior of the two studies and the four
cases on the synthetic grid. The archived results remain unsuitable for
engineering decisions. Independent review is tracked separately.

## Disposition after independent reading

A separate GPT-6.1 Terra reader examined screenshots only (V4, second provider
unavailable). The reader identified the four synthetic states, understood that
passing the outside test says nothing about other limits and saw the time and
validity warnings in both field views. The correction addresses the specific
display ambiguity. This reading cannot test other selections or validate the data.

Keep the bridge comparison unavailable. Both archived studies lack real exclusion
masks. The changed inflow also prevents attributing a difference solely to the
reservoir level. The reader flagged excess numerical precision as a residual risk.
In D2, test the labels with real masks and limit displayed precision to what the
evidence supports. Retain the original third review as the baseline.

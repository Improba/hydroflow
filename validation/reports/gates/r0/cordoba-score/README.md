# Steady surface upstream of the Córdoba obstacle

M01 is a preregistered measurement comparison. It asks how far the measured
and computed steady surfaces differ before the roller. It cannot certify
the simulated jump toe, turbulence or loads. Preserve the full profile and
the diagnostic regime crossings from the [station audit](../steady-profiles/README.md).
The earlier draft combined stage and jump position despite the lack of
independent toe locations for these eight runs. Keep toe scoring in research
until independent annotations and a defensible uncertainty model exist.

## Definition before computation

Use all eight Table 2 inflows divided by the physical width of 0.405 m.
Retain the complete 15 m apparatus for evaluating the cantilever correction.
Place the last computational face at the last corrected station, prescribe
its measured stage and remove this entire station from scoring. The grid
is 996 by 27 squares of side 0.015 m, with the inlet shifted by less than
half a cell from the physical end. Use the measured x coordinate system and
retain the original geometry. A prescribed discharge fixes the volume rate
at the inlet. Check subcritical applicability on both ends at every step.

Initialize discharge uniformly with zero transverse component. Up to x=8.5 m
start with stage B, the greater of the outlet stage and the sum of the
analytical crest bed elevation and 1.5 times the critical depth. The latter
is the minimum specific energy for rectangular flow at the imposed rate.
Interpolate stage linearly between B at 8.5 m and the outlet value. Use
cell-center bed and stage. These are numerical initial conditions, independent
of the scoring observations. Every ten seconds compare depth and both
discharges with the previous sample. Require relative L1 change below 1e-10
for three consecutive intervals for depth and discharge separately. Use the
sum of absolute changes in both components for discharge. Normalize by the
previous L1 magnitude, reject a zero denominator and shorten steps at sample
times. Fail if no qualifying observation by 2,000 s. Record the first qualifying
time. Report mass imbalance and the time history alongside the score.

Score the 21 corrected M/N stations in window 3 of each run, identified by
x below the midpoint of the opaque join at 5.624 m. Linearly interpolate the
simulated sidewall row stage (h + bed) along x between cell centers. Use the
first transverse row, adjacent to the observed side in model coordinates.
Report signed differences and run means. The score is the largest absolute
difference over 168 comparisons. No station can be replaced or dropped.

Set a strict 0.0002 m comparison target from the reported digitalization
agreement in the [companion article, Technical Validation](https://pmc.ncbi.nlm.nih.gov/articles/PMC10966036/).
The authors compared upstream steady readings with point gauges and report
the numerical agreement in a separate steady calibration series. Verify
that local measured secant angles stay below the stated 10 degree slope
limit, checking even the secant across the internal window gap. This is a measurement-scale
target, not an instrument guarantee for each experiment or a bound on total
hydraulic uncertainty. Model discrepancy, bed and forcing errors may exceed
it. No published spread among solvers on these precise observations is
assumed. Retain every discrepancy, including a failure. No model result
was used to choose the target.

## Reproduction

Codex (GPT-6, 29 December 2026) checked the published workbook digest,
station assignment, secants and initial states from the original observations.
[Recorded checks](results.json) include a two-target offset in one station
and rejection of a missing run and nonfinite measurement. The initial check
used an incorrect 5 mm bound on the offset of the inlet from the physical end.
Experiment 4 gives 5.62217 mm. The actual grid uses the same 996 cells,
within half a cell of the physical end for every experiment. This correction
affects only the geometry check. Neither the score nor its target changed.
The trace test covers startup. Monitor later states during D1 execution.

```sh
p=validation/reports/gates/r0/cordoba-score
python3 -B "$p/check.py" "${DATA_CACHE:-data/cache}" | diff -u "$p/results.json" -
```

Cite Francisco Nicolás Cantero-Chinchilla and Óscar Castro-Orgaz, ROLLER v.2,
[Zenodo 10581318](https://doi.org/10.5281/zenodo.10581318), CC BY 4.0.
The tables here are derived from the steady workbook. See the [source
manifest and setup](../../../../../docs/data/sources.md).

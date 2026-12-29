# Hydraulic simulation on a GPU

**Accepted for further research in D5.** Which precision and grid traversal options should proceed to D5?

The [GPU report](../../../validation/reports/gates/r0/gpu.json) compares single and double
precision on a laptop GPU with a third approach that stores depth as integers and computes
in single precision. The latter can process the whole grid or skip dry tiles.

Keep wgpu on Vulkan as a candidate for D5. In the mostly dry synthetic valley,
skipping dry tiles increases nominal throughput. That measure also counts skipped cells.
The cost of double precision warrants further study of both alternatives.
The experiment did not compare libraries.

All three variants reached the final time on the Reyran. Local depth differences remain
against the [CPU vertical slice](../../../validation/reports/gates/r0/fil-vertical.json).
Intermediate output times, wall treatments and rounding differ.
Volume conservation alone cannot establish equivalence.
The report retains failures in the lake-at-rest and volume balance tests and the interruption
of the first suite. The Audusse checks ran to completion after recompilation and isolation.
The source of the termination signal is unknown.

The synthetic measurements cover short sequences. Timings exclude data preparation
and field retrieval. CAP-1 still requires a full flood simulation.

Revisit at D5 entry with physical thresholds set in advance, identical output times
and boundaries, integer overflow checks, a second GPU and measurements of sustained
throughput, data transfers and output costs.

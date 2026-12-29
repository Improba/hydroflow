# Sizing the first example with the vertical slice

**Accepted as R0 sizing evidence.** What will it cost to simulate a dam-break wave on present-day terrain?

The [CPU report](../../../validation/reports/gates/r0/fil-vertical.json) covers the disposable
first-order kernel on the Reyran. A hypothetical reservoir drains into an initially dry gorge.
Over water the survey records the surface on the flight date. The depths represent no historical event.

The `sites` section uses the same P-core scenario as the site assessment.
The `sites_e` section reports a second measurement on an E-core. Active throughput counts
cells in tiles processed by one double-precision thread, including maxima and arrival times.
Peak memory covers the whole process. The raw archive contains depth and velocity components.
Nominal grid throughput also counts cells in skipped tiles.

Both series are indicative on this shared machine. The E-core has no competing hardware
thread on the same core. The two series cover different simulation windows, so they cannot
establish a speed ratio between cores. The active fraction and mean time step for the full
wave depend on terrain and flow regime. Transferring them to another valley is an assumption.

The contract must specify the grid corner, row order, missing values and boundary segments.
The masked column on the west acts as a wall here. Free outflow can set the time step
for the whole domain.

Xia still fails the preset threshold against a second scalar kernel. The report retains
depth and discharge discrepancies and earlier failures. This experiment does not validate
the scheme. Repeat the benchmark in D1 on an idle machine with the engine, its outputs
and the actual conditions at each site.

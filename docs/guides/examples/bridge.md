# Compare two inflows at a fictional bridge

How much does the highest saved depth at Bridge change when less water enters
the channel? Start the [local Studio](../getting-started.md#start-the-studio)
and leave the basemap off. The exercise uses bundled inputs and works offline
after setup.

## Run the original

If you already ran the original in the getting-started guide, reopen its
results from **Run history** and start at step 3.

1. Under **Studies**, open **Fictional bridge flood**. The **Bed elevation
   source** in Properties describes the invented channel and raised approaches.
   Open **Terrain & bed** for information about the grid and its source. In
   **Flow conditions**, review the assumed resistance to flow, the west inflow
   and the prescribed water level at the east edge. The Bridge probe marks a
   point in the grid. The model leaves the bridge deck and piers unresolved.
2. Select **Prepare study** → **Check & run** → **Validate and estimate**.
   Keep the example inputs, choose **Start local run**, and select **Open
   results** when it completes. Record the run ID for comparison.
3. Select **Water depth** on the map and **Bridge** under
   **Saved points**. Use **Peak depth** below the observation to jump to that
   point's highest saved depth. The map menu also has a **Peak depth** option.
   That map shows each cell's largest depth over all saved frames, and those
   peaks can occur at different times. Expand **Exact saved peak depth** to
   see the stored value with more digits. A click on a cell also shows
   its depth at the selected frame and, when supported, the highest
   saved depth with its own time. Use the named point for comparison.
4. Open **Diagnostics**. Check **Simulated time**, the recorded warnings and
   the volume residual. For this exercise, use complete results that cover all
   360 simulated seconds. A small residual shows that water volumes balance
   closely across the grid. It cannot establish the accuracy of local depths.
   Check the message beside the peak for the probe's exclusion status. A point
   outside the exclusion mask still depends on the assumptions of the study.

## Make and compare the variant

1. On the original results page, choose **Copy as variant**, tick **Reduced
   incoming flow**, give the copy a distinct name and select **Create variant**.
   The preset reduces the west inflow from 0.9 to 0.5 m²/s at 126 and 156 s.
   These units give the volume entering per second for each metre of boundary.
   The flow varies linearly between input samples.
2. On the copy, repeat **Prepare study** → **Check & run** → **Validate and
   estimate** → **Start local run**. Open the results and check its status and
   diagnostics as before.
3. Choose **Compare run**. In **Recent saved runs**, select **Use as A**
   for the original and **Use as B** for the copy. Use the menus to select
   older runs. Check each run ID, then select **Compare runs**.
   In the input differences, check that only the west inflow series changed
   among the physical inputs.
4. Under **Probe readings**, choose **Bridge**. Read each run's recorded peak
   depth and time, then the **Saved peak depth difference**. The difference
   is B minus A. Check both probe status messages. If a probe is excluded or
   its status is unverified, the local comparison is withheld.

The [measured replay](../../../validation/reports/gates/d2/examples/README.md#results)
found about 1.37 m for the original and 1.23 m for the reduced inflow, both at
204 s. The signed difference was about −0.14 m. This means the reduced inflow
produced a lower highest saved depth at Bridge in the fictional exercise. In
general, two peaks may occur at different times. Use **Difference at each
saved time** to compare depths at the same instant.

Both runs save frames every six seconds. The peaks may miss an extreme
between outputs. The difference measures sensitivity to the chosen inflow
change. It gives no uncertainty interval and cannot establish the depth,
clearance or capacity of a real bridge.

To keep a table for later, choose **Export** → **Series CSV** on the run or
its card in the comparison. Download the file when it is ready. Keep the
[quality report and file inventory](../../contracts/exports.md) with the export.

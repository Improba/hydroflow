# Get started with HydroFlow Studio

Run a flood calculation in an invented channel and compare the highest saved
water depth at a bridge location under two inflows. The Studio opens in your
browser and runs the calculation on your computer. The bridge example includes
its terrain and flow inputs.

## Start the Studio

Use a local copy of the project on Linux with Node.js 24 and npm, Rust 1.93.1
with Cargo, and the system C build tools. Open a terminal in the top folder
of the project and run these commands in order.

```sh
npm --prefix front ci --ignore-scripts --no-audit --no-fund
npm --prefix front run build
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-server --bins
target/ci/hydroflow-server --root .work/runs --port 0 --studio-dir front/dist
```

Setting up dependencies can require internet access. Once built, the Studio
and bridge exercise work offline. Leave the optional IGN basemap off.
Open the address printed by the server and keep the terminal open while you
work. The server stores studies and runs locally under `.work/runs`.
To restart with the same studies and results, use the same `--root`.

## Run and read your first study

1. On **Studies**, open **Fictional bridge flood**. The study is called
   **Fictional bridge tutorial**.
2. Select **Prepare study**, then **Check & run** and **Validate and estimate**.
   Review the assumptions and resource estimates. **Input checks passed**
   means the study can be submitted. Accuracy depends on the inputs and model.
3. Select **Start local run**. When it finishes, choose **Open results**.
   You can also find the run later in **Run history**.
4. Choose **Water depth** in the map, then **Bridge** under
   **Saved points**. The **Observation** menu lists all points and sections. Move the timeline to see depth change, or use the
   **Peak depth** button below the observation to jump to the highest saved
   depth at that point. Each frame is six seconds apart, so a higher depth
   could occur between frames.
   When you select a cell on the depth map, compare the **Frame water
   depth** at the selected time with the **Saved peak water depth** and
   its time. The summary withholds the peak when it cannot verify coverage or location.
   On a peak map or in a plot, **Diagnostic** values help explain the calculation.
   Do not use them to compare studies. Excluded points include the mask boundary.
   **Run completed** describes execution only. Check availability for the selected
   quantity and open **Model evidence and limits** beside the map before interpretation.
5. Follow the [worked bridge example](examples/bridge.md) to create the reduced
   inflow variant, compare both peaks and check the results before using them.

## What the calculation represents

The calculation uses two-dimensional shallow-water equations. Each
grid cell has one water depth and one horizontal velocity averaged over the
water column. **Plan** looks down on the map. **Relief**, where available, tilts
the view of the same calculation. The results describe depth and average flow
and leave the variation in velocity from bed to surface unresolved.

HydroFlow's research goal is one model for large and small scales. An engineer would set
an accuracy target, approve or adjust the proposed areas for finer calculations
and see how reliable the error estimate is. This remains an open research question. See the [product goals](../PRODUCT.md)
and [model limits](../science/limits.md).

Use the results for research and practice. For real flood studies, bed
elevations, resistance to flow and conditions at the edges all affect the
answer. The bridge exercise gives no prediction for a real bridge. Keep
HydroFlow out of live warning, safety and regulatory decisions.

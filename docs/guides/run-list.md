# Explore a study in the local Studio

Use Linux with Node.js 24 and npm, plus the [build tools](../../README.md#save-your-first-study).
From the project root, follow the [service setup](../contracts/studio.md#local-studio-service).
Open the address printed by the server. Keep that terminal open.
To inspect existing runs, use their parent directory as `--root`. For
the [lake guide](cli.md#run-and-compare-the-example), use `.work/cli-example/runs`.
The server accepts connections from this computer only. Stop it with Ctrl+C.

## Open or create a study

For a first calculation, [start with the bridge](getting-started.md).
For the bridge and the Reyran, follow the [local exercise guide](examples/local-studies.md).

- Open **Fictional dam-break wave** to see a synthetic valley and the initial water release.
  The terrain and location are for practice. The home illustrations are decorative.
- **Start from terrain** opens an empty map. Import a local grid or select
  registered IGN data before saving or running. The new grid starts dry with
  closed edges. Review the lake example's initial run settings and assumed
  friction for your site. The study retains the source and each crop operation.
- **New study** saves a named copy of one of the examples in the local store.
  Reopen it from **Saved studies**. **Open study file** imports a valid
  [study JSON file](../contracts/README.md) into that store.
- Check **Terrain & bed**, **Flow conditions** and **Output fields** in the study tree.
  **Bed elevation source** in Properties shows the study's bed declaration when
  one is recorded. **Terrain & bed** also shows any recorded raster sources.
  **Overview** links to the model sheet, limits, validation matrix and report.
  Opening a study leaves it unchanged. Choose **Prepare study** on a hydraulic
  study to edit a working copy or use the [CLI](cli.md).

## Prepare and launch a calculation

Start with **Synthetic lake at rest** to learn the controls without downloading
any data. Use the map to check the location of each change. Each side panel
explains its starting values. Apply or discard pending edits before moving on.
The original file remains available.

1. In **Terrain & bed**, decide whether to keep the current elevations.
   To keep them, use **Declare bed** or **Edit bed declaration** to describe
   how the grid represents the riverbed. Save or discard these edits before
   switching to another grid. To use a survey file, open **Replace terrain**
   and choose **Import local terrain**. Select a [local elevation file](../contracts/terrain.md)
   that already contains the surveyed bed elevations. Enter the producer’s
   edition date as `YYYY-MM-DD`. Check the coordinate system, vertical
   reference, gaps, licence, source and recorded transformations.
2. **Use verified cache** reads the registered Reyran terrain from the local
   server. Only **Download missing IGN tiles** authorises a request to IGN.
   The server requests registered tiles and clips the selection locally.
   Check the replacement grid before accepting it. Replacing the grid removes
   previous observations and cell-specific settings, closes the boundaries
   and starts the water at rest with zero depth. Review the flow inputs again.
3. In **Domain & probes**, select two opposite cells to crop the grid. Check
   the preview before applying the crop. Place a named probe or a directed
   section by picking cells or entering projected coordinates. Positive flow
   crosses to the left when looking from start to end.
4. In **Flow conditions**, check initial depth, inflow or outflow at the edges
   and the resistance to flow. Record the source of each roughness value.
   A dry domain with closed edges will stay dry.
5. In **Run settings**, name the copy and check the time window, output interval,
   worker threads and fields. Saving less often can miss a peak. Keep depth
   and both velocity components for section flow. **Advanced settings** also
   exposes the full study document. **Apply settings** updates the working copy.
6. **Save as new study** writes a local snapshot. **Saved locally** opens that
   snapshot. Save again after changing inputs. Leave the workspace only after
   saving any changes you want to keep. In the discard dialog, press Escape
   or choose **Keep editing** to return to the draft.
7. In **Check & run**, choose **Validate and estimate**. Check the bed,
   model limits and [resource estimates](../contracts/study-estimate.md).
   Runtime and memory can fall outside these ranges. A successful input check
   does not establish accuracy. **Start local run** submits the checked version.
   After an edit, check the study again before starting another run.

Follow the reported simulation time. To stop a calculation, request cancellation
and wait for a terminal state. Use **Monitor run** in **Run history** to return
to an active job. An interrupted or cancelled result is partial. A failed
calculation or one that reaches its step budget cannot provide a complete result.

## Inspect a run

Select **Run history**, then the run ID. **Refresh** updates the list.
Check the model and status. Synthetic software tests have artificial values.
For a completed hydraulic run, choose **Water depth**, select a grid cell and
move the timeline. Each reading comes from a saved frame. Check
**Diagnostics** for warnings. An interrupted run may have only part of its
timeline. If velocity was saved without depth, the Studio displays terrain
and allows individual velocity readings. A zero value can mean still water or
a dry cell. Save depth as well to see the velocity map. A run with no published fields can show its record alone.

**Plan** opens looking down with north at the top. **Relief** shows the
terrain at its actual vertical scale. Both use the same cell, time and field.
The calculation describes flow averaged over depth. Rotating the view
cannot reveal currents at different depths. Without WebGL, the browser's
accelerated graphics interface, the local Plan remains available.

The background map is off by default. When coordinates are in Lambert-93,
**Basemap off** shows the exact rectangle that enabling [Plan IGN](../data/sources.md)
would send to IGN. **Enable Plan IGN** sends one image request. **Disable basemap**
removes the image and stops any pending request. It cannot retract a request
already sent. The local terrain and results remain usable without this service.

## Frontend development

Use Linux, Node.js 24 and npm. In one terminal start the
[local API](../contracts/http.md) with the directory you use in the
[CLI guide](cli.md). Use the same checkout for both executables.

```sh
cargo build --locked --profile ci --workspace --bins
npm --prefix front ci --ignore-scripts --no-audit --no-fund
npm --prefix front run build
target/ci/hydroflow-server --root .work/cli-example/runs --port 0 --studio-dir front/dist
```

In a second terminal replace the example port with the port printed by
the server. Both commands start at the repository root.

```sh
HYDROFLOW_API_ORIGIN=http://127.0.0.1:49152 npm --prefix front run dev
```

Open `http://127.0.0.1:5173/#/runs`. Select **Refresh** after starting a run.
If the list is empty, the service has no runs in this directory. If the
request fails, check the API and port and select **Retry**. Stop each
development process with Ctrl+C.

The React application uses TypeScript and Vite. It reads the same archive
as the CLI through the local service. The view cancels any outstanding
request when it unmounts. Refresh and Retry request the current list.
Vite handles TSX directly. Editing a component reloads the page in development.

The development proxy accepts the Studio routes on the configured local service.
Use the server setup above for a built frontend.

## Keeping the contract current

After a change to [OpenAPI](../contracts/openapi.json), run
`npm --prefix front run generate:types` and commit the regenerated file.
Use `scripts/ci.sh front` to verify the lock installation, generated types,
type checks, lint and unit tests. See [testing](../testing.md) for budgets.

## Follow a recorded result

Open a saved hydraulic run and check its status, warnings and time coverage.
A partial result covers only the saved part of the run. A failed or unconverged
calculation requires investigation even if some fields can be displayed.

1. Choose water depth, a velocity component, speed or inundation extent in
   **Map quantity**. The extent uses the study's dry threshold. Select a cell
   or choose a saved probe under **Observation**. The map and plot use the same
   recorded time. The time slider and playback advance through saved frames.
2. Select a plot sample to move the map. A time between samples uses the last
   saved instant at or before that time. The displayed value comes from that
   sample. Switch between **Plan** and **Relief** to inspect the same result
   from another angle. A change of view never changes the physics.
3. Choose **Draw section** and pick two cells across the flow. A positive
   discharge crosses to the left when looking from start to end. Choose
   **Profile** to inspect the ground and water across that line. Use
   **Draw profile** along the channel for a longitudinal view.
4. Choose **Peak depth** or **Peak speed** for a map over all available frames.
   It stays fixed as you move the timeline. Different cells can reach their
   peaks at different times. The probe peak buttons jump to the earliest saved
   time of that maximum. Return to an instantaneous field to inspect that frame.
5. Check the [mask decision](../contracts/exclusion-mask.md) beside the point
   peaks. An unverified or excluded peak cannot support a comparison. Even
   outside the mask, check model assumptions, bed provenance and diagnostics.
   A supplied elevation grid or assumed bed is an input. Hydraulic fields are
   calculated values. A saved maximum is not a continuous-time measurement.

Read the bed declaration beside the profile. A supplied bathymetry source,
a stated bed assumption and an undeclared origin have different meanings.
Water surface comes from the calculation. A registered mask uses yellow
hatching in Plan and Relief. Its edge counts as excluded. With an absent
or uncertain mask, the point stays unverified and there is no hatch.
A small excluded area may be hard to see, especially on grids wider or
taller than the 2,048-pixel display texture. Check the point status, which
uses the archived grid. A completed run can lack the selected output field.

## Compare two variants

Open the study and choose **Copy as variant**. Give the copy a distinct name,
then choose **Create variant**. Use **Prepare study** on the copy, apply the
changes, validate the inputs and launch it. The original remains available.

1. Open a recorded run and choose **Compare run**. Select the original as A
   and the copy as B. Check their status, then choose **Compare runs**.
2. Check the differing assumptions first. Expand a changed array to inspect
   all edited entries. The summary shows a selection when many values differ.
3. Check the study name beside each probe reading. The displayed
   difference always subtracts **Run A from Run B**. With the copy in B,
   a positive depth difference means the copy is deeper. Swapping the
   runs reverses the sign. Check the names above the signed values before
   reporting a change.
4. Move the shared timeline. The difference map and plot use the same
   saved time. The difference **between saved peaks** subtracts A's maximum
   from B's maximum. The two maxima may occur at different times. This value
   can differ from every point on the instantaneous difference plot.
5. Check the warnings beside each reading. All-grid statistics include
   excluded cells. They cannot establish that a local difference is usable.
   Resolve missing or uncertain masks before drawing a conclusion at a probe.
   On narrow screens, scroll the **Numerical summary** horizontally to
   bring each column into view. Its quantity and unit stay on the left.
   With a keyboard, tab to the table and use the left and right arrows.
   Read the entire number, including any sign and exponent.

## Export a run

Choose **Export** on a run or its comparison card. **Series CSV** provides
tables, **Fields Zarr** packages the saved spatial fields and **Replay package**
collects the portable study and archive. Use the download link when ready.
Keep the [result quality and file inventory](../contracts/exports.md)
with the files. A successful export of partial output still covers only part
of the intended duration.

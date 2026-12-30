# Explore a study in the local Studio

Use Linux with Node.js 24 and npm, plus the [build tools](../../README.md#save-your-first-study).
From the project root, follow the [service setup](../contracts/studio.md#local-studio-service).
Open the address printed by the server. Keep that terminal open.
To inspect existing runs, use their parent directory as `--root`. For
the [lake guide](cli.md#run-and-compare-the-example), use `.work/cli-example/runs`.
The server accepts connections from this computer only. Stop it with Ctrl+C.

## Open or create a study

- Open **Fictional dam-break wave** to see a synthetic valley and the initial water release.
  The terrain and location are for practice. The home illustrations are decorative.
- **New study** saves a named copy of one of the examples in the local store.
  Reopen it from **Saved studies**. **Open study file** imports a valid
  [study JSON file](../contracts/README.md) into that store.
- Check **Terrain & grid**, **Flow conditions** and **Output fields** in the study tree.
  **Overview** links to the model sheet, limits, validation matrix and report.
  Creating or opening a study does not run it. Use the [CLI](cli.md) for calculation.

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

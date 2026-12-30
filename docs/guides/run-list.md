# Browse local runs

This minimal browser view lists the runs in one local archive. It shows
run IDs, models, states, queue times in UTC and study hashes. Hydraulic
runs carry a research label. Synthetic tests contain artificial values.
The list exercises the HTTP contract before Studio development.

Use Linux, Node.js 24 and npm. In one terminal start the
[local API](../contracts/http.md) with the directory you use in the
[CLI guide](cli.md). Use the same checkout for both executables.

```sh
cargo build --locked --profile ci --workspace --bins
target/ci/hydroflow-server --root .work/cli-example/runs --port 0
```

In a second terminal replace the example port with the port printed by
the server. Both commands start at the repository root.

```sh
npm --prefix front ci --ignore-scripts --no-audit --no-fund
HYDROFLOW_API_ORIGIN=http://127.0.0.1:49152 npm --prefix front run dev
```

Open `http://127.0.0.1:5173`. Select **Refresh** after starting a run.
If the list is empty, the service has no runs in this directory. If the
request fails, check the API and port and select **Retry**. Stop each
development process with Ctrl+C.

The React application uses TypeScript and Vite. It reads the same archive
as the CLI through the local service. The view cancels any outstanding
request when it unmounts. Refresh and Retry request the current list.
Vite handles TSX directly. Editing a component reloads the page in development.

The development proxy accepts only the list operation on the configured
local service. A static build needs the same endpoint at the page's origin.
No production deployment is included.

## Keeping the contract current

After a change to [OpenAPI](../contracts/openapi.json), run
`npm --prefix front run generate:types` and commit the regenerated file.
Use `scripts/ci.sh front` to verify the lock installation, generated types,
type checks, lint and unit tests. See [testing](../testing.md) for budgets.

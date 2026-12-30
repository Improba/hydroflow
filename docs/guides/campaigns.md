# Compare independent runs

A campaign runs a list of studies. For example, vary the resistance of the
riverbed and keep the terrain and inflow fixed. Each study has its own
input file and archive. The campaign controls how many run at once.

## Try a small campaign locally

Use Linux with the [build tools](../../README.md#save-your-first-study)
and Python 3.11 or later. Run the commands in one shell at the repository
root. This example starts with the synthetic lake. Its water is still, so
changing the bed resistance should leave the water still. It checks the
workflow. To test the effect of friction on moving water, see the
[software checks](../testing.md#software-verification).

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
mkdir -p .work
demo=$(mktemp -d .work/campaign-example.XXXXXX)
python3 - "$demo" <<'PY'
import json
from pathlib import Path
import sys

folder = Path(sys.argv[1])
source = Path("crates/hydroflow-model/examples/hydraulic.json")
entries = []
for name, n in [("base", 0.03), ("rougher", 0.035)]:
    study = json.loads(source.read_text())
    study["numerics"]["manning"]["default"]["n"] = n
    path = name + ".json"
    (folder / path).write_text(json.dumps(study))
    entries.append({"id": name, "study": path})
campaign = {"schema_version": 1, "max_parallel": 1, "runs": entries}
(folder / "campaign.json").write_text(json.dumps(campaign))
PY
target/ci/hydroflow --root "$demo/runs" campaign run "$demo/campaign.json" > "$demo/report.json"
cat "$demo/report.json"
```

Read the two rows in `runs`. Each should say `completed`. With
`max_parallel` set to 1 the second study starts after the first finishes.
A failed study does not invalidate a completed sibling. Check each state
before comparing. Only compare completed runs with matching grids, time
samples and field definitions.

Wall time in seconds measures the interval from start to finish, excluding
queue time. Compute cost in thread-seconds multiplies this duration by the
allocated thread count. For example, four threads over two seconds cost
eight thread-seconds. This describes allocation. It does not measure CPU
utilisation, electricity or billing. A missing observation appears as `null`.

## Verify and replay

```sh
first=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["runs"][0]["run_id"])' < "$demo/report.json")
second=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["runs"][1]["run_id"])' < "$demo/report.json")
target/ci/hydroflow --root "$demo/runs" compare "$first" "$second"
mkdir "$demo/copy"
cp -R "$demo/runs/$first" "$demo/copy/"
target/ci/hydroflow --root "$demo/copy" inspect "$first"
target/ci/hydroflow --root "$demo/replay" run "$demo/copy/$first/study.resolved.json"
```

Use the same executables and settings. Compare the resolved study hash and
the [field inventories](../contracts/run-directory.md) of the copy and the
new run. Run IDs and timestamps change. Retain the report, inputs and
verified archives before removing your disposable directory.

## Use the local API or MCP

Send the [inline bundle](../contracts/campaign.md#inline-bundle) to
`POST /api/v1/campaigns` or the `campaign_launch` tool. It carries the
campaign and full study texts. Keep the host running. Poll
`GET /api/v1/campaigns/{campaign_id}` or `campaign_result` with the returned
ID until the entries finish. Reopen a terminal report using the same root.
See [HTTP](../contracts/http.md) and [MCP](../contracts/mcp.md) for access
and errors. These operations launch local workers only.

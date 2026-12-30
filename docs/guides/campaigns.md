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

## Stage and submit a Slurm batch

Slurm assigns computing resources to jobs. A job array gives each study a
task number. HydroFlow prepares the array offline. Only the explicit
`submit` action sends it to the scheduler.

A real cluster trial was **not run**. Use an authorised Linux x86-64
host with a local Slurm controller and working `sbatch`, `scontrol` and
`scancel` commands. Check authentication and account permissions,
site modules, time limits, CPU requests and array limits first. The
submission host and workers need the same absolute writable batch path
and executable permissions. HydroFlow does not install site software,
configure access or transfer inputs between machines.

Place the matching static musl builds of `hydroflow` and
`hydroflow-runner` together. Use that directory on your command search
path. See the [batch format](../contracts/slurm-batch.md) and
[local portability check](../../validation/reports/gates/c1/scheduler/README.md).
On the local test scheduler, start from the campaign directory created
above. Keep the batch in place after submitting it.

```sh
hydroflow campaign slurm prepare "$demo/campaign.json" "$demo/batch"
hydroflow campaign slurm verify "$demo/batch"
hydroflow campaign slurm submit "$demo/batch"
hydroflow campaign slurm status "$demo/batch"
```

Keep the returned job ID and check each task state. Slurm can assign
individual job IDs out of order. Use the [array ID and task index](https://slurm.schedmd.com/job_array.html)
from the scheduler records to identify an entry. Repeat `status`
until both entries are `COMPLETED`. Collect promptly, while the
controller still retains the job records.

```sh
hydroflow campaign slurm collect "$demo/batch" "$demo/collected"
```

Look for `verified` on both rows. A scheduler success alone cannot prove
that the files are complete. Check the reported archive paths and use
the copied-study replay procedure above. Preserve any valid siblings
when troubleshooting a failure. A changed input requires a fresh batch.
Investigate missing output and failed verification before using a result.

For a cancellation exercise, create a separate batch and hold it at
submission. This keeps the small example from finishing before the
cancellation request.

```sh
hydroflow campaign slurm prepare "$demo/campaign.json" "$demo/held"
hydroflow campaign slurm submit "$demo/held" --hold
hydroflow campaign slurm cancel "$demo/held"
hydroflow campaign slurm status "$demo/held"
```

Check the terminal state for every task. A cancellation request can
race with completion on a running array. Keep the submission record
until the scheduler confirms what happened.

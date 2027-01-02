# Local MCP tools

Start from the [channel example](../../crates/hydroflow-model/examples/channel.json)
for research through a Model Context Protocol (MCP) client. It uses the
[staggered scheme](../science/models/staggered.md), as every new study should.
That scheme is experimental and needs square cells: read its [limits](../science/models/staggered.md#6-limits). The
[dummy study](../../crates/hydroflow-model/examples/dummy.json) only
tests the software. Check the `model` on each list entry before interpreting it.

Build from the checkout with `cargo build --locked --profile ci --workspace --bins`.
Run the host and its companion `hydroflow-runner` from the same directory.
Use one of these transports.

| Transport | Configuration |
|---|---|
| Standard input and output | Configure the client to launch `target/ci/hydroflow-mcp` with arguments `--root` and an absolute path to the local run directory |
| Streamable HTTP | Start the [HTTP server](http.md) and append `/mcp` to its printed loopback address |

Use a trusted root that the local operator selects. Both transports use
rmcp 3.17.1 and support negotiation of 2026-07-28 and earlier revisions
supported by that SDK. Streamable HTTP uses stateless requests to one host.
Standard input accepts newline-delimited JSON-RPC messages. Standard output
carries protocol messages only. Reconnect with the same root to inspect run records.

## Workflow

Use `tools/list` to discover the current input and output schemas. MCP shares
operation names and validation rules with the [local API](http.md).
Only `validate` describes the study in full. `estimate`, `variant`, `launch` and `plan`
refer to it, to keep discovery within the response budget. Ask the person for any missing value, such as the bed
friction and its source. Never copy the invented values of the example into a real study.
Arguments are JSON objects. For `validate` and `estimate`, pass the fields of
a study directly, or `{"study_sha256":"DIGEST"}` alone for a saved one. `launch` and `plan` accept the same. Duplicate keys, floating-point tokens for integer fields and
a null `state` are invalid.

| Tool | Arguments | Result |
|---|---|---|
| `models` | `{}` | Available model identifiers, labels and document names |
| `document` | `{"document":"sheet","scheme":"staggered"}` or use `limits`, `matrix` or `report` without `scheme`. For earlier studies, `scheme` is `first_order`, also when omitted, or `second_order` | Document reference with `document`, `source`, `media_type` and `sha256` |
| `upload_terrain_chunk` | `input_sha256`, `size_bytes`, `offset_bytes`, `data_base64` | Cumulative bytes received for this [terrain upload](terrain.md), held temporarily until import |
| `validate` | The study or its digest | Resolved study SHA-256 |
| `estimate` | The study or its digest | Cell and frame counts, ranges for steps, runtime, memory and output, and assumptions |
| `draft_create` | Optional `answers` | A [draft](#from-terrain-to-a-study) with its `draft_id`, `version`, `answers`, `ground` and `missing` list |
| `draft_answer` | `draft_id`, the `version` last read, `answers` | The draft under its new version |
| `draft_read` | `draft_id` | The draft |
| `draft_finish` | `draft_id`, the `version` last read | The digest of the saved study, its `name`, `cells`, `technical_values` and `notes`, or the list of everything missing |
| `variant` | `study`, `name` | Receipt with the proposed variant `name`, `model` and `study_sha256` |
| `plan` | `tool`, `arguments` and optional `baseline` for `launch` | `plan_id` and `preview` for review |
| `launch` | A reviewed `plan_id` and the study or its digest in `arguments` | Run ID and study hash without waiting for completion. An identical run is verified, then reused. If it is damaged, a new run starts and `damaged_run_id` names the old one |
| `resume` | A reviewed `plan_id` and `run_id` inside `arguments` | New run ID and resolved hash for an interrupted hydraulic study with a valid checkpoint |
| `import_terrain` | A reviewed `plan_id` and `input_sha256`, `options` inside `arguments` | Terrain quality report and local artefact reference |
| `export_series` | A reviewed `plan_id` and `run_id` inside `arguments` | Verified CSV reference with result quality, SHA-256, filename and relative download route |
| `cancel` | A reviewed `plan_id` and `run_id` inside `arguments` | Acknowledgement of a stop request. Check the final state with `monitor` |
| `campaign_launch` | A reviewed `plan_id` and an [inline campaign bundle](campaign.md#inline-bundle) in `arguments` | `campaign_id` after validation and snapshot publication |
| `monitor` | `run_id` | State, result quality, most recent step and warning when available |
| `study_summary` | `run_ids` with 1 to 100 distinct published run IDs | [Study summary](study-summary.md) with SHA-256 and length, inline or by local reconstruction |
| `inspect` | `run_id` | Result quality and manifest with relative artefact references and hashes |
| `read_place` | `run_id` and `place`, either `{"position":{"easting_m":700222,"northing_m":6599942}}` or `{"probe":"Mill"}` | [Maximum depth and level, arrival and durations](hazard.md#read-at-a-place) at that place, as the CLI command `at` gives them |
| `compare` | `left_run_id` and `right_run_id` | Aggregated differences on matching quantities and both quality labels |
| `list` | `{}` or one `state` | Run summaries with quality, optionally filtered. `damaged_run_ids` names the runs that cannot be read |
| `campaign_result` | `campaign_id` | [Campaign report](campaign.md#report) with ordered run summaries and archive references |
| `study_activity` | `study_sha256` and optional `cursor` | Page of [recorded study activity](study-activity.md) |

To prepare a variant, keep a local copy of the baseline study, use the
`variant` receipt to verify the new name and starting digest, then edit the
copy and call `estimate`. The estimate gives the assumptions for each size
and cost range. For `swe_2d`, select `numerics.threads` and an optional
`numerics.max_runtime_ms`. A [continuation](resume.md) keeps these settings.

### From terrain to a study

A draft holds the answers of the person on the server, so an assistant need not write a study.
Create it, send answers as they come, then finish it. Every reply lists all that is `missing`, with
a `message` to show the person and the action `ask_the_person`. Ask, and never answer for them.
`optional` lists what the person may not know. Places are in map coordinates within `ground.extent`.
An opening takes the whole cells whose centre is at `from_m` or beyond and before `to_m`, in increasing coordinates.
A width of some whole cells is therefore kept wherever it starts. Any other changes by less than one cell.
Show the limits and `width_m` of `openings` to the person to confirm.

#### Choose an area and a cell size

One IGN LiDAR HD tile already has 4 million cells of 0.5 m, and a draft takes at most the
[four million cells of the engine](resume.md#size-limits). The answer `terrain` therefore accepts, beside
`artefact_sha256`, a `requested_extent` and a `block_size`, each optional. They follow the
[rules of Studio](studio.md#terrain-domains): whole cells inside the area, then the mean of each block.

```json
{"terrain":{"artefact_sha256":"DIGEST","block_size":10,"requested_extent":{"min_easting_m":1004000,"min_northing_m":6274000,"max_easting_m":1004600,"max_northing_m":6274500}}}
```

`ground` gives what was kept: `extent`, `columns`, `rows`, `cells`, `cell_size_m`, and the lowest and
highest heights after averaging. A ground with too many cells is saved and shown all the same, so that the person can
choose within it. `missing` then gives its count, the limit and sizes that fit. So is a ground with holes: `missing` asks for a part without any. `ground.cell_sizes`
always lists the sizes offered for the chosen part, each with its `block_size` and `cells`. Cells half as large take about eight times longer to calculate. With `preview: true`, `draft_answer`
saves nothing and returns the draft that the answers would give: compare `missing` before you choose another ground. Nothing is chosen for the person. An average lowers dikes and fills
narrow river beds, which [changes where the water goes](../science/limits.md) (S-11).
To keep the height of a dike, declare it as a [structure](hydraulic-study.md#structures) in a copy of the study.

The draft covers one river that enters, one place where water leaves, a dry start or still water,
one roughness or no friction, a duration, a depth threshold and the places where the person wants to know the water.
The river and the level at the outlet can [change in time](#a-flood-that-rises-and-falls).
Each place has a name and coordinates and becomes a probe of the study. Send an empty list when there are none:
`read_place` reads any other place of the ground after the run. It makes studies with the staggered
scheme only. `technical_values` shows the settings that no question asks. Its `cfl` is 0.8, below the
largest allowed, because of the [limits of the scheme](../science/models/staggered.md#6-limits).
To change them, edit a copy of the finished study in Studio.

An outlet is a river that goes on with a slope (`slope`), a side that holds nothing back (`free`), or a known level
(`level`). The level becomes the [condition `level`](hydraulic-study.md#boundary-conditions), the one advised for a known
downstream level with the staggered scheme. Water can come back in when it stands higher than the water inside.
It is not validated for [water that leaves as a torrent](../science/models/staggered.md#6-limits).

#### A flood that rises and falls

`discharge_m3_s`, and `level_m` of the outlet, take one value or a `series` of points `[seconds, value]`:

```json
{"discharge_m3_s":{"series":[[0,50],[108000,1200],[259200,80]]},"outflow":{"kind":"level","level_m":98.5}}
```

- Values are linear between points, as the engine reads them. The study holds the same points.
- Times count from the start of the study. The first is 0 and each is later than the one before. Calendar dates are not read.
- The series must last as long as the study or longer. `missing` asks for the rest: nothing is prolonged. Later points do not serve.
- A discharge is zero or more. One value alone must be above zero. Levels are metres in the height reference of the terrain.
- `missing` asks again for a level that goes down to the lowest ground of the outlet, `ground.outlet_bed_m`, or below it.
- A series takes 1,000 points at most.

`curves` gives the lowest and highest values, the time of the highest and, for the river, `volume_m3`: all the water that
enters during the study, or during the series until the duration is known. Show it to the person. It is the best check of units and times.
In the replies of `draft_create` and `draft_answer`, `{"points":19}` stands for a `series`. `draft_read` gives every point:
a series of more than 400 comes by pages `{"series":[…],"from_point":0,"points":1000}`. Ask for the next with `from_point`. A page sent back is refused.

An invalid answer saves nothing. That includes a place past the end of an edge of the chosen ground
or narrower than a cell. If another terrain leaves an earlier place outside, `missing` asks for it
again. A change or a finish must cite the `version` last read, and a newer
one refuses it. Only an answer about the terrain, an outlet with a known level, and finishing, read the heights again. Finishing keeps the draft and adds the study to those that Studio lists.
Send the `resolved_study_sha256` of the reply, alone, as the `study_sha256` of `estimate`, `plan`
then `launch`. An unknown digest, or a draft or study changed on disk, is refused. The [HTTP API](http.md) and the CLI command `draft` share these operations.

### Review before execution

A draft and a saved study are local files that can be undone, so the `draft_` tools need no plan.
Launching the study does.

For example, send these `params` to `tools/call` to review exporting a run.
Replace `RUN_ID` with the identifier from the run record.

```json
{"name":"plan","arguments":{"tool":"export_series","arguments":{"run_id":"RUN_ID"}}}
```

The `preview` describes `effects`, `resources`, `source`, `assumptions` and
`changed_assumptions`. An `estimate` is included where applicable. For
`launch`, pass a baseline study in `baseline` to see changed assumptions.
For `campaign_launch`, `assumptions.warnings` gives each warning once, with the positions of its runs.
The preview performs local validation and reads any required inputs.
Execution starts after the client calls the named tool with the reviewed
`plan_id` and the same `arguments` object. For example, replace `PLAN_ID`
with the returned identifier and send these `params`.

```json
{"name":"export_series","arguments":{"plan_id":"PLAN_ID","arguments":{"run_id":"RUN_ID"}}}
```

Plan IDs are opaque and live in memory in the issuing host. An unused plan
expires after five minutes. Each host can hold up to 32 pending plans. A
matching execution attempt consumes the ID and checks that the preview is
still current. Review a new plan if a source changes, the plan expires or
the host restarts. Changed tools or arguments require their own plans.

For the same resolved study and build revision, `launch` reuses a queued,
running or completed record within this root. Failed or stopped attempts
can be retried with new plans. Changing a parameter creates a different
study hash. The CLI and HTTP run endpoint support independent fresh executions.
Each entry in `campaign_launch` receives a fresh run ID. Poll
`campaign_result` while a row is queued or running. A new campaign launch
returns a tool error while another hosted campaign holds the slot in this root.

Read the [diagnostics](diagnostics.md) in the terminal manifest and check the
[quality label](http.md#events-and-binary-results) before interpreting or
sharing any result.

Hydraulic progress reports `step` and `total_steps` in simulated seconds.
Use `manifest.diagnostics.step_count` for the number of accepted integration
steps. A [paired example](../../validation/reports/gates/d2/agent/README.md)
shows both counters.

## Size and retrieval

Tools return structured JSON and a text representation. A tool error
sets `isError`. Every serialized JSON-RPC response fits within 128 KiB,
including the envelope, request ID, structured result and escaped text.
This limit also covers tool discovery and protocol errors. Use a request
ID whose JSON serialization fits within 1024 bytes, including any string
quotes and escapes. The host rejects larger IDs before dispatch. Oversized
protocol error details are replaced with a short diagnostic and keep their
error code. Use the local HTTP API or CLI for details beyond the cap.

For `document`, retrieve the exact `content` from
`target/ci/hydroflow document NAME` or `POST /api/v1/document` with
`{"document":"NAME"}`. Add the scheme after `sheet`, or as `scheme` over HTTP. The reference digest covers the UTF-8 bytes of
`content`. For `export_series`, use the relative `download_path` on the local
HTTP server running against the same root. Use the CLI or
[HTTP API](http.md#events-and-binary-results) for field and study files.

See the [official client replay](../../validation/reports/gates/d0/mcp/README.md)
and [recorded sessions](../../validation/reports/gates/d0/mcp/trace.json)
for historical D0 examples.

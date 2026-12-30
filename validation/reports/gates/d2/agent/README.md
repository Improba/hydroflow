# One study through MCP and the Studio

An execution agent (GPT-6.2 Sol) and a Chrome session opened independent local
archives at revision `5d2b0eb1520f916c751e2a361d14bc050a94be78`. Each started
with the same fictional valley exercise and changed only the default Manning
coefficient from 0.030 to 0.045. The study name and source note stayed intact.

The [MCP trace](trace.json) records validation of both inputs, the plan, the
agent's review before launch, progress, inspection and recorded sizes. It
keeps only a digest of the one-use identifier. The [Studio receipt](studio.json)
comes from a separate UI run. The browser changed the roughness through the
form, [checked the estimate](estimate.png) and [observed completion](complete.png).
The browser rejected off-origin requests.

The [independent comparison](match.json) reads the files back. It checks the
expected change, distinct run IDs, completed status, equal engine provenance
and resolved study digest. For each of three quantities it requires 21 chunks,
one for every saved frame. The 63 chunks and four Zarr metadata files agreed
byte for byte by SHA-256, including each file's size and archive entry.
Both counters describe the same run. The monitor reached 40 simulated seconds
and diagnostics recorded 60 accepted integration steps.

The largest result in this session was the tool list at 128,919 bytes. The
128 KiB limit applies to serialized results. The trace also records envelope
sizes. See the [contract](../../../../../docs/contracts/mcp.md) and
[limit checks](../../../../../crates/hydroflow-mcp/src/limits.rs) for oversized
responses. This trial establishes local software parity for one study. It does
not establish model accuracy, timing guarantees or usability.

## Reproduction

Run in a fresh checkout with Chrome, the pinned toolchain and the locked npm
dependencies available. Start with an absent `.work/agent-pair` directory.
From the repository root run

```sh
cargo build --locked --profile ci --workspace --bins
npm --prefix front ci --ignore-scripts
npm --prefix scripts/software/studio ci --ignore-scripts
npm --prefix front run build
node scripts/software/studio/agent-counterpart.mjs
python3 -B scripts/software/replay_mcp.py
```

Read the preview. Check the original and modified study digests, the single
changed value, resource request and persistent effects. Enter
`{"decision":"launch"}` only if these agree, or `{"decision":"decline"}` to
stop. After both runs finish, use the following command and compare the
resolved study and file digests. Execution IDs, timing and revision can vary.

```sh
python3 -B scripts/software/agent_pair.py .work/agent-pair
```

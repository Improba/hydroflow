# D0 MCP client replay

The execution agent used the official TypeScript clients to discover HydroFlow's
tools, validate the synthetic dummy study, launch it twice, poll progress,
inspect its record, and compare it with a variant. The run lists contain one
record after duplicate submission. The CLI runs each study independently for
comparison of the resolved study digest, the nine field chunk digests, and the
four field metadata digests.

The variant raises the flat terrain elevation from 120 m to 124 m. The
[dummy model contract](../../../../../docs/architecture/dummy.md) gives a
terrain contribution of elevation divided by four for each sample. With the
same grid, fields and time axis, all paired differences are therefore one in
the stored quantity's unit. These are synthetic data.

The trace covers default negotiation in SDK 1.32.3 and client 2.6.0 and
automatic and pinned 2026-07-28 negotiation in client 2.6.0. Each configuration
runs over stdio and Streamable HTTP. A `study_ref` in the trace points to the
argument definition at the top of the file. The replay passes the study fields
directly as the tool arguments. Inspection retains relative field paths and
hashes, and monitoring retains changes plus the final poll count.

From the worktree root, with Node.js 22.12 or newer, cached npm dependencies and
permission to open a loopback listener:

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli -p hydroflow-mcp -p hydroflow-server --bins
evidence=validation/reports/gates/d0/mcp
scratch=.work/mcp-clients
mkdir -p "$scratch"
cp "$evidence"/{package.json,package-lock.json,replay.mjs} "$scratch/"
npm --prefix "$scratch" ci --offline --ignore-scripts --no-audit --no-fund --omit=optional
node "$scratch/replay.mjs" > "$scratch/trace.json" &&
  cp "$scratch/trace.json" "$evidence/trace.json"
```

The client closes its stdio subprocesses and the replay stops each HTTP server
through its child process handle. The replay removes its temporary run roots.
Run IDs and progress observations can differ between executions.

The first replay emitted warnings about unrecognized unsigned integer
format annotations. The adapter now removes those annotations while
retaining types and bounds. The [recorded replay](trace.json) on
`ed95e81` emitted no such warnings. Each manifest summary includes the
engine commit. The replay checks the returned progress, frame and sample
counts against the synthetic study.

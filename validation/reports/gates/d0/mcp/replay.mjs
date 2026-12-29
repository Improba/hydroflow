import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";

import { Client as Client1 } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport as Stdio1 } from "@modelcontextprotocol/sdk/client/stdio.js";
import { StreamableHTTPClientTransport as Http1 } from "@modelcontextprotocol/sdk/client/streamableHttp.js";
import { Client as Client2, StreamableHTTPClientTransport as Http2 } from "@modelcontextprotocol/client";
import { StdioClientTransport as Stdio2 } from "@modelcontextprotocol/client/stdio";

const binaries = resolve(process.argv[2] ?? "target/ci");
const studyFile = "crates/hydroflow-model/examples/dummy.json";
const study = JSON.parse(await readFile(studyFile, "utf8"));
const variant = structuredClone(study);
variant.domain.terrain.elevation_m = 124;
const studies = {
  dummy: { file: studyFile },
  variant: { file: studyFile, replace: { "/domain/terrain/elevation_m": 124 } },
};

const expectedTools = ["cancel", "compare", "inspect", "launch", "list", "monitor", "validate"];
const clientInfo = { name: "hydroflow-d0-mcp-evidence", version: "0.0.0" };
const legacy = "2025-11-25";
const modern = "2026-07-28";
const configurations = [
  { package: "@modelcontextprotocol/sdk", version: "1.32.3", Client: Client1, Stdio: Stdio1, Http: Http1 },
  { package: "@modelcontextprotocol/client", version: "2.6.0", Client: Client2, Stdio: Stdio2, Http: Http2 },
];
const request = { timeout: 10_000 };
const terminalStates = new Set(["completed", "failed", "cancelled", "interrupted"]);
const exec = promisify(execFile);

async function startHttp(cwd, root) {
  const child = spawn(resolve(binaries, "hydroflow-server"), ["--root", root, "--port", "0"], {
    cwd,
    env: {},
    stdio: ["ignore", "pipe", "inherit"],
  });
  const closed = new Promise((resolveExit) => {
    child.once("error", (error) => resolveExit(error.message));
    child.once("close", (code, signal) => resolveExit(signal ?? code));
  });
  async function stop() {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill("SIGTERM");
      const exited = await Promise.race([closed.then(() => true), delay(1000, false, { ref: false })]);
      if (!exited) child.kill("SIGKILL");
    }
    await closed;
  }

  const lines = createInterface({ input: child.stdout });
  try {
    const [address] = await Promise.race([
      once(lines, "line", { signal: AbortSignal.timeout(request.timeout) }),
      closed.then((status) => { throw new Error(`HTTP server stopped before startup: ${status}`); }),
    ]);
    const url = new URL("/mcp", address);
    assert.equal(url.hostname, "127.0.0.1");
    assert.equal(url.protocol, "http:");
    return { url, stop };
  } catch (error) {
    await stop();
    throw error;
  } finally {
    lines.close();
    child.stdout.resume();
  }
}

function observeHandshake(transport) {
  // Read only the public Transport messages. The SDK still sends and handles them.
  const observed = {};
  const methods = new Map();
  const send = transport.send.bind(transport);
  transport.send = (message, options) => {
    if (message.method === "initialize" || message.method === "server/discover") {
      methods.set(message.id, message.method);
    }
    if (message.method === "initialize") observed.requested = message.params.protocolVersion;
    if (message.method === "notifications/initialized") observed.initialized = true;
    if (message.method === "tools/list") {
      const version = message.params?._meta?.["io.modelcontextprotocol/protocolVersion"];
      if (version) observed.tools_list_revision = version;
    }
    return send(message, options);
  };

  const start = transport.start.bind(transport);
  transport.start = () => {
    const onmessage = transport.onmessage;
    transport.onmessage = (message, extra) => {
      switch (methods.get(message.id)) {
        case "initialize":
          observed.returned = message.result?.protocolVersion;
          break;
        case "server/discover":
          observed.offered = message.result?.supportedVersions;
          break;
      }
      return onmessage?.(message, extra);
    };
    return start();
  };
  return observed;
}

function manifestSummary(manifest) {
  const fieldHashes = Object.fromEntries(
    manifest.artefacts
      .filter(({ kind }) => kind === "field")
      .map(({ path, sha256 }) => [path, sha256])
      .sort(([left], [right]) => left.localeCompare(right)),
  );
  assert.equal(manifest.state, "completed");
  assert.match(manifest.resolved_study_sha256, /^[a-f0-9]{64}$/);
  const paths = Object.keys(fieldHashes);
  assert.equal(paths.filter((path) => /^fields\/[^/]+\/c\//.test(path)).length, 9);
  assert.equal(paths.filter((path) => /^fields\/(?:[^/]+\/)?zarr\.json$/.test(path)).length, 4);
  assert.equal(paths.length, 13);
  for (const sha256 of Object.values(fieldHashes)) {
    assert.match(sha256, /^[a-f0-9]{64}$/);
  }
  return {
    run_id: manifest.run_id,
    engine_commit: manifest.engine.commit,
    state: manifest.state,
    resolved_study_sha256: manifest.resolved_study_sha256,
    warnings: manifest.warnings,
    field_hashes: fieldHashes,
  };
}

async function runCli(cwd, root, filename) {
  const { stdout } = await exec(resolve(binaries, "hydroflow"), ["--root", root, "run", filename], {
    cwd,
    env: {},
    timeout: request.timeout,
  });
  return manifestSummary(JSON.parse(stdout));
}

function matchingManifest(actual, baseline) {
  assert.equal(actual.engine_commit, baseline.engine_commit);
  assert.deepEqual(actual.field_hashes, baseline.field_hashes);
  assert.equal(actual.resolved_study_sha256, baseline.resolved_study_sha256);
  assert.deepEqual(actual.warnings, baseline.warnings);
}

async function workflow({ client, v1, cli }) {
  const calls = [];
  const { tools } = await client.listTools(undefined, request);
  const names = tools.map(({ name }) => name).sort();
  assert.deepEqual(names, expectedTools);
  for (const name of ["validate", "launch"]) {
    const { inputSchema } = tools.find((tool) => tool.name === name);
    assert.ok(inputSchema.properties.domain);
    assert.ok(inputSchema.required.includes("schema_version"));
  }
  calls.push({ method: "tools/list", result: names });

  async function call(name, args, summarize = (value) => value, recordedArgs = args) {
    const params = { name, arguments: args };
    const response = v1
      ? await client.callTool(params, undefined, request)
      : await client.callTool(params, request);
    assert.ok(!response.isError, `${name}: ${JSON.stringify(response.content)}`);
    assert.ok(response.structuredContent, `${name} must return structuredContent`);
    const value = summarize(response.structuredContent);
    calls.push({ tool: name, arguments: recordedArgs, result: value });
    return value;
  }

  async function monitor(run_id) {
    const start = calls.length;
    const deadline = Date.now() + request.timeout;
    for (let polls = 1; Date.now() < deadline; polls++) {
      const current = await call("monitor", { run_id });
      assert.equal(current.run_id, run_id);
      const last = calls.at(-2);
      if (calls.length > start + 1 && JSON.stringify(last.result) === JSON.stringify(current)) {
        calls.pop();
      }
      if (terminalStates.has(current.state)) {
        assert.equal(current.state, "completed");
        assert.equal(current.step, 4);
        assert.equal(current.total_steps, 4);
        assert.ok(current.warning);
        calls.at(-1).polls = polls;
        return;
      }
      await delay(50);
    }
    throw new Error(`Run ${run_id} did not reach a terminal state`);
  }

  async function toolWithStudy(name, payload, fixture) {
    const result = await call(name, payload, undefined, { study_ref: fixture });
    assert.equal(result.resolved_study_sha256, cli[fixture].resolved_study_sha256);
    return result;
  }

  await toolWithStudy("validate", study, "dummy");
  const first = await toolWithStudy("launch", study, "dummy");
  const repeated = await toolWithStudy("launch", study, "dummy");
  assert.equal(repeated.run_id, first.run_id);
  await monitor(first.run_id);

  const inspect = ({ manifest }) => manifestSummary(manifest);
  const ids = ({ runs }) => runs.map(({ run_id }) => run_id).sort();
  const firstManifest = await call("inspect", { run_id: first.run_id }, inspect);
  assert.equal(firstManifest.run_id, first.run_id);
  matchingManifest(firstManifest, cli.dummy);
  assert.deepEqual(await call("list", {}, ids), [first.run_id]);

  const changed = await toolWithStudy("launch", variant, "variant");
  assert.notEqual(changed.run_id, first.run_id);
  await monitor(changed.run_id);
  const changedManifest = await call("inspect", { run_id: changed.run_id }, inspect);
  assert.equal(changedManifest.run_id, changed.run_id);
  matchingManifest(changedManifest, cli.variant);

  const pair = { left_run_id: first.run_id, right_run_id: changed.run_id };
  const comparison = await call("compare", pair, ({ comparison }) => comparison);
  assert.equal(comparison.left_run_id, pair.left_run_id);
  assert.equal(comparison.right_run_id, pair.right_run_id);
  assert.equal(comparison.frame_count, 3);
  assert.deepEqual(comparison.variables.map(({ name }) => name),
    study.outputs.fields.map(({ name }) => name));
  for (const variable of comparison.variables) {
    assert.equal(variable.sample_count, 36);
    assert.equal(variable.max_absolute_difference, 1);
    assert.equal(variable.mean_absolute_difference, 1);
    assert.equal(variable.signed_bias, 1);
  }
  return calls;
}

async function session({ config, mode, kind, cwd, cli }) {
  const root = resolve(cwd, kind);
  const v1 = config.Client === Client1;
  const options = mode === "auto"
    ? { versionNegotiation: { mode: "auto" } }
    : mode === "pin"
      ? { versionNegotiation: { mode: { pin: modern } } }
      : undefined;
  const client = new config.Client(clientInfo, options);
  const http = kind === "http" ? await startHttp(cwd, root) : undefined;
  try {
    const transport = http
      ? new config.Http(http.url)
      : new config.Stdio({ command: resolve(binaries, "hydroflow-mcp"), args: ["--root", root], cwd });
    const handshake = observeHandshake(transport);
    await client.connect(transport, request);
    assert.ok(client.getServerCapabilities()?.tools);
    const protocol = client.getNegotiatedProtocolVersion?.() ?? handshake.returned;
    const expected = mode === "default" ? legacy : modern;
    assert.equal(protocol, expected);
    if (mode === "default") {
      assert.equal(handshake.requested, legacy);
      assert.equal(handshake.returned, legacy);
      assert.equal(handshake.initialized, true);
    }
    const calls = await workflow({ client, v1, cli });
    if (mode !== "default") assert.equal(handshake.tools_list_revision, modern);
    const server = client.getServerVersion();
    assert.ok(server?.name && server.version);
    return {
      client: config.package,
      version: config.version,
      transport: kind,
      mode,
      protocol,
      handshake,
      server: { name: server.name, version: server.version },
      calls,
    };
  } finally {
    try {
      await client.close();
    } finally {
      await http?.stop();
    }
  }
}

function printTrace(cli, sessions) {
  const lines = [
    "{",
    '  "schema_version": 1,',
    `  "studies": ${JSON.stringify(studies)},`,
    '  "cli": {',
    `    "dummy": ${JSON.stringify(cli.dummy)},`,
    `    "variant": ${JSON.stringify(cli.variant)}`,
    "  },",
    '  "sessions": [',
  ];
  for (const [index, { calls, ...info }] of sessions.entries()) {
    lines.push("    {");
    for (const [name, value] of Object.entries(info)) {
      lines.push(`      ${JSON.stringify(name)}: ${JSON.stringify(value)},`);
    }
    lines.push('      "calls": [');
    for (const [i, call] of calls.entries()) {
      lines.push(`        ${JSON.stringify(call)}${i + 1 < calls.length ? "," : ""}`);
    }
    lines.push("      ]", `    }${index + 1 < sessions.length ? "," : ""}`);
  }
  console.log([...lines, "  ]", "}"].join("\n"));
}

const scratch = await mkdtemp(resolve(".work/mcp-clients/replay-"));
try {
  const filenames = { dummy: resolve(studyFile), variant: resolve(scratch, "variant.json") };
  await writeFile(filenames.variant, JSON.stringify(variant));
  const cliRoot = resolve(scratch, "cli");
  const cli = {
    dummy: await runCli(scratch, cliRoot, filenames.dummy),
    variant: await runCli(scratch, cliRoot, filenames.variant),
  };
  assert.notEqual(cli.dummy.resolved_study_sha256, cli.variant.resolved_study_sha256);
  assert.notDeepEqual(cli.dummy.field_hashes, cli.variant.field_hashes);

  const sessions = [];
  for (const config of configurations) {
    const modes = config.Client === Client1 ? ["default"] : ["default", "auto", "pin"];
    for (const mode of modes) {
      const cwd = resolve(scratch, `${config.version}-${mode}`);
      await mkdir(cwd);
      for (const kind of ["stdio", "http"]) {
        try {
          sessions.push(await session({ config, mode, kind, cwd, cli }));
        } catch (error) {
          throw new Error(`${config.package} ${config.version}, ${kind}, ${mode}: ${error.message}`, { cause: error });
        }
      }
    }
  }
  printTrace(cli, sessions);
} finally {
  await rm(scratch, { recursive: true, force: true });
}

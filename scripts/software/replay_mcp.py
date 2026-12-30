#!/usr/bin/env python3
"""Replay the fictional valley edit and reviewed launch through one stdio MCP session."""

import argparse
import copy
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import selectors
import subprocess
import time


CHECKOUT = Path(__file__).resolve().parents[2]
BASELINE = Path("crates/hydroflow-server/examples/studio/fictional-valley.json")
BINARY = Path("target/ci/hydroflow-mcp")
RESULT_LIMIT = 128 * 1024
TERMINAL = {"completed", "failed", "cancelled", "interrupted"}


def utc_now():
    return datetime.now(timezone.utc).isoformat()


def encode(message):
    return json.dumps(message, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


class Session:
    def __init__(self, process, trace):
        self.process = process
        self.trace = trace
        self.sequence = 0
        self.pending = b""
        self.selector = selectors.DefaultSelector()
        self.selector.register(process.stdout, selectors.EVENT_READ)

    def send(self, message):
        request = encode({"jsonrpc": "2.0", **message}) + b"\n"
        self.process.stdin.write(request)
        self.process.stdin.flush()
        return len(request)

    def receive(self):
        deadline = time.monotonic() + 30
        while b"\n" not in self.pending:
            if not self.selector.select(max(0, deadline - time.monotonic())):
                raise TimeoutError("MCP reply timed out")
            chunk = self.process.stdout.read(65536)
            if not chunk:
                raise RuntimeError("MCP host closed stdout")
            self.pending += chunk
        line, self.pending = self.pending.split(b"\n", 1)
        return line

    def request(self, method, params, label=None):
        self.sequence += 1
        entry = {
            "id": self.sequence,
            "method": method,
            "operation": label or method,
            "sent_at_utc": utc_now(),
        }
        self.trace["calls"].append(entry)
        start = time.monotonic()
        entry["request_bytes"] = self.send({"id": self.sequence, "method": method, "params": params})
        response = self.receive()
        entry["reply_at_utc"] = utc_now()
        entry["elapsed_ms"] = round((time.monotonic() - start) * 1000, 3)
        entry["response_bytes"] = len(response) + 1
        reply = json.loads(response)
        if reply.get("id") != self.sequence:
            raise RuntimeError(f"Unexpected JSON-RPC response ID for {entry['operation']}")
        entry["response_id"] = reply["id"]
        if "error" in reply:
            entry["error"] = reply["error"]
            raise RuntimeError(f"JSON-RPC error for {entry['operation']}")
        result = reply["result"]
        # The host result is the final member of its JSON-RPC envelope.
        # Measure the exact serialized value, excluding the envelope and the newline.
        result_offset = response.index(b'"result":') + len(b'"result":')
        entry["result_bytes"] = len(response[result_offset:-1])
        if entry["result_bytes"] > RESULT_LIMIT:
            raise RuntimeError(f"MCP result exceeds its documented cap for {entry['operation']}")
        if result.get("isError"):
            raise RuntimeError(f"MCP tool reported an error for {entry['operation']}")
        return result

    def call(self, name, arguments, label=None):
        result = self.request("tools/call", {"name": name, "arguments": arguments}, label or name)
        return result["structuredContent"]


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def changes(before, after, path=""):
    if isinstance(before, dict) and isinstance(after, dict) and before.keys() == after.keys():
        return [
            change for key in before
            for change in changes(before[key], after[key], f"{path}/{key}")
        ]
    if before == after:
        return []
    return [{"path": path, "before": before, "after": after}]


def run(session, trace, baseline):
    trace["initialize"] = session.request("initialize", {
        "protocolVersion": "2026-07-28",
        "capabilities": {},
        "clientInfo": {"name": "hydroflow-agent-pair", "version": "1"},
    })
    trace["initialized_notification"] = {
        "sent_at_utc": utc_now(),
        "request_bytes": session.send({"method": "notifications/initialized"}),
    }
    tools = session.request("tools/list", {})["tools"]
    trace["tools"] = [tool["name"] for tool in tools]
    require(set(trace["tools"]).issuperset({"list", "validate", "plan", "launch", "monitor", "inspect"}),
            "Required MCP tools missing")
    trace["initial_runs"] = session.call("list", {})
    study = copy.deepcopy(baseline)
    study["numerics"]["manning"]["default"]["n"] = 0.045
    trace["study_name"] = study["name"]
    trace["study_changes"] = changes(baseline, study)
    require(trace["study_changes"] == [
        {"path": "/numerics/manning/default/n", "before": 0.03, "after": 0.045},
    ], "Unexpected study changes")
    trace["baseline_validation"] = session.call("validate", baseline, "validate baseline")
    trace["validation"] = session.call("validate", study, "validate modified study")
    plan = session.call("plan", {"tool": "launch", "arguments": study, "baseline": baseline})
    token = plan["plan_id"]
    trace["plan_id_sha256"] = hashlib.sha256(token.encode("utf-8")).hexdigest()
    trace["plan_preview"] = plan["preview"]
    print(json.dumps({key: trace[key] for key in (
        "initial_runs", "study_changes", "baseline_validation", "validation", "plan_preview",
    )}, indent=2), flush=True)
    print("Review the preview, then enter a JSON object with a decision of launch or decline.",
          flush=True)
    trace["review"] = json.loads(input())
    trace["review"]["decided_at_utc"] = utc_now()
    require(trace["review"]["decision"] in {"launch", "decline"}, "Invalid review decision")
    if trace["review"]["decision"] == "decline":
        return

    trace["launch"] = session.call("launch", {"plan_id": token, "arguments": study})
    run_id = trace["launch"]["run_id"]
    trace["run_id"] = run_id
    deadline = time.monotonic() + 60
    trace["monitor"] = []
    while time.monotonic() < deadline:
        status = session.call("monitor", {"run_id": run_id})
        trace["monitor"].append(status)
        if status["state"] in TERMINAL:
            break
        time.sleep(0.1)
    else:
        raise TimeoutError("Run did not reach a terminal state in 60 seconds")
    trace["inspect"] = session.call("inspect", {"run_id": run_id})
    trace["final_runs"] = session.call("list", {})
    require(status["state"] == "completed", f"Run ended in state {status['state']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(".work/agent-pair/agent"))
    parser.add_argument("--trace", type=Path, default=Path(".work/agent-pair/trace.json"))
    args = parser.parse_args()
    root = CHECKOUT / args.root
    trace_path = CHECKOUT / args.trace
    root.mkdir(exist_ok=True, parents=True)
    require(not any(root.iterdir()), f"Replay needs an empty MCP root: {root}")
    trace_path.parent.mkdir(exist_ok=True, parents=True)
    require(not trace_path.exists(), f"Replay needs a fresh trace path: {trace_path}")
    baseline_bytes = (CHECKOUT / BASELINE).read_bytes()
    trace = {
        "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=CHECKOUT, text=True).strip(),
        "mcp_binary": str(BINARY),
        "protocol": "newline-delimited JSON-RPC over stdio",
        "root": str(args.root),
        "baseline_file": str(BASELINE),
        "baseline_file_sha256": hashlib.sha256(baseline_bytes).hexdigest(),
        "started_at_utc": utc_now(),
        "calls": [],
    }
    try:
        with subprocess.Popen(
            [str(CHECKOUT / BINARY), "--root", str(root)],
            cwd=CHECKOUT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0,
        ) as process:
            session = Session(process, trace)
            try:
                run(session, trace, json.loads(baseline_bytes))
            finally:
                session.selector.close()
                process.stdin.close()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.terminate()
                    process.wait(timeout=5)
    except Exception as error:
        trace["client_error"] = str(error)
        raise
    finally:
        trace["finished_at_utc"] = utc_now()
        with trace_path.open("x", encoding="utf-8") as output:
            json.dump(trace, output, ensure_ascii=False, indent=2)
            output.write("\n")


if __name__ == "__main__":
    main()

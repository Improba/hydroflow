//! Exercise raw request bytes that a JavaScript client would normalize.
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

#[path = "stdio/activity.rs"]
mod activity;

#[path = "support/plans.rs"]
mod plans;

struct Session {
    child: Child,
    replies: mpsc::Receiver<Value>,
    root: PathBuf,
}

impl Session {
    fn start(test: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("hydroflow-mcp-{test}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let (child, replies) = Self::connect(&root);
        let mut session = Self {
            child,
            replies,
            root,
        };
        session.initialize();
        session
    }

    fn connect(root: &Path) -> (Child, mpsc::Receiver<Value>) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_hydroflow-mcp"))
            .arg("--root")
            .arg(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (sender, replies) = mpsc::channel();
        let reader = BufReader::new(child.stdout.take().unwrap());
        thread::spawn(move || {
            for line in reader.lines() {
                let reply = serde_json::from_str(&line.unwrap()).unwrap();
                if sender.send(reply).is_err() {
                    break;
                }
            }
        });
        (child, replies)
    }

    fn initialize(&mut self) {
        let handshake = self.request(
            &json!({
                "jsonrpc":"2.0","id":1,"method":"initialize",
                "params":{"protocolVersion":"2025-11-25","capabilities":{},
                    "clientInfo":{"name":"hydroflow-test","version":"1"}}
            })
            .to_string(),
        );
        assert_eq!(handshake["result"]["protocolVersion"], "2025-11-25");
        self.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    }

    fn send(&mut self, raw: &str) {
        writeln!(self.child.stdin.as_mut().unwrap(), "{raw}").unwrap();
    }

    fn request(&mut self, raw: &str) -> Value {
        self.send(raw);
        self.replies
            .recv_timeout(Duration::from_secs(8))
            .expect("JSON-RPC response")
    }

    fn call(&mut self, name: &str, arguments: &str) -> Value {
        let raw = format!(
            r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#
        );
        let response = self.request(&raw);
        assert_eq!(response["id"], 9);
        plans::assert_response_size(&response);
        response
    }

    fn planned(&mut self, tool: &str, arguments: &Value) -> Value {
        let plan =
            plans::structured(self.call("plan", &plans::plan_args(tool, arguments).to_string()));
        self.call(tool, &plans::execute_args(&plan, arguments).to_string())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn raw_arguments_survive_protocol_decoding() {
    let mut client = Session::start("decode");
    let text = include_str!("../../hydroflow-model/examples/dummy.json").replace('\n', "");
    let duplicate = text.replace("\"columns\": 4", "\"columns\": 4, \"columns\": 4");
    assert_eq!(client.call("validate", &duplicate)["error"]["code"], -32600);
    let plan_request = |study: &str| format!(r#"{{"tool":"launch","arguments":{study}}}"#);
    assert_eq!(
        client.call("plan", &plan_request(&duplicate))["error"]["code"],
        -32600
    );
    let float = text.replace("\"duration_s\": 4", "\"duration_s\": 42.0");
    assert_eq!(client.call("validate", &float)["result"]["isError"], true);
    plans::assert_tool_error(client.call("plan", &plan_request(&float)));
    let valid = text.replace("\"duration_s\": 4", "\"duration_s\": 42");
    let data = client.call("validate", &valid);
    assert_eq!(
        data["result"]["structuredContent"]["label"],
        hydroflow_app::SYNTHETIC_LABEL
    );
    for args in ["{}", r#"{"state":"completed"}"#] {
        assert_eq!(
            client.call("list", args)["result"]["structuredContent"]["runs"],
            json!([])
        );
    }
    assert_eq!(
        client.call("list", r#"{"state":null}"#)["result"]["isError"],
        true
    );
}

#[test]
fn stdio_protocol_errors_fit_the_wire_budget() {
    let mut client = Session::start("protocol-error-budget");
    let key = json!(format!("private-key{}", "\\".repeat(45 * 1024)));
    let duplicate = format!(r#"{{{key}:["private-value"],{key}:[]}}"#);
    let response = client.call("validate", &duplicate);
    assert_eq!(response["id"], 9);
    assert_eq!(response["error"]["code"], -32600);
    let wire = serde_json::to_string(&response).unwrap();
    assert!(wire.len() <= 128 * 1024);
    assert!(wire.contains("MCP size limit"));
    assert!(!wire.contains("private-"));

    let id = json!("\\".repeat(70 * 1024));
    let request = format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"unknown"}}}}"#,
    );
    let response = client.request(&request);
    assert_eq!(response["error"]["code"], -32600);
    assert!(response.get("id").is_none());
    assert!(serde_json::to_vec(&response).unwrap().len() <= 128 * 1024);

    let ping = client.request(r#"{"jsonrpc":"2.0","id":10,"method":"ping"}"#);
    assert_eq!(ping["id"], 10);
    assert!(ping["result"].is_object());
}

#[test]
fn stdio_enforces_request_id_and_response_budgets_before_launch() {
    let mut client = Session::start("request-id-budget");
    plans::assert_request_id_budget(|request, _| client.request(&request.to_string()));
}

#[test]
fn hydraulic_tool_discovery_exposes_reviewed_documents() {
    let mut client = Session::start("discovery");
    let list = client.request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    plans::assert_response_size(&list);
    let tools = list["result"]["tools"].as_array().unwrap();
    let tool = |name| tools.iter().find(|tool| tool["name"] == name).unwrap();
    let models: Vec<_> = tool("validate")["inputSchema"]["$defs"]["Model"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|model| model["const"].as_str().unwrap())
        .collect();
    assert_eq!(models, ["dummy", "swe_2d"]);
    assert_eq!(
        tool("resume")["inputSchema"]["required"],
        json!(["plan_id", "arguments"])
    );
    assert_eq!(
        tool("plan")["inputSchema"]["required"],
        json!(["tool", "arguments"])
    );
    assert!(
        tool("resume")["outputSchema"]["required"]
            .as_array()
            .unwrap()
            .contains(&json!("resolved_study_sha256"))
    );
    assert_eq!(
        tool("document")["inputSchema"]["$defs"]["Document"]["enum"],
        json!(["sheet", "limits", "matrix", "report"])
    );

    let models = client.call("models", "{}");
    let entries = models["result"]["structuredContent"]["models"]
        .as_array()
        .unwrap();
    let hydraulic = entries
        .iter()
        .find(|entry| entry["model"] == "swe_2d")
        .unwrap();
    let documents = [
        (
            "sheet",
            "docs/science/models/shallow-water-2d.md",
            "text/markdown",
        ),
        ("limits", "docs/science/limits.md", "text/markdown"),
        ("matrix", "docs/science/validation.md", "text/markdown"),
        (
            "report",
            "validation/reports/gates/d1/evidence/etendu.json",
            "application/json",
        ),
    ];
    assert_eq!(
        hydraulic["documents"],
        json!(documents.map(|(key, _, _)| key))
    );
    for (key, source, media_type) in documents {
        let response = client.call("document", &json!({"document": key}).to_string());
        let reference = plans::structured(response);
        let sha256 = reference["sha256"].as_str().unwrap();
        assert_eq!(sha256.len(), 64);
        assert!(sha256.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_eq!(
            reference,
            json!({
                "document": key,
                "source": source,
                "media_type": media_type,
                "sha256": sha256,
            })
        );
    }
}

#[test]
fn plans_bind_to_the_exact_tool_arguments_and_host() {
    let mut client = Session::start("plans");
    let mut foreign = Session::start("foreign-plans");
    plans::assert_launch_gate(
        |name, args| client.call(name, args),
        |name, args| foreign.call(name, args),
    );
}

#[test]
fn oversized_errors_stay_within_the_wire_budget() {
    let mut client = Session::start("large-errors");
    plans::assert_oversized_error(|name, args| client.call(name, args));
}

#[test]
fn plan_cancels_the_active_run_it_described() {
    let mut client = Session::start("cancel");
    let mut study: Value =
        serde_json::from_str(include_str!("../../hydroflow-model/examples/dummy.json")).unwrap();
    study["conditions"]["duration_s"] = json!(100_000);
    study["outputs"]["every_steps"] = json!(1_000);
    let started = plans::structured(client.planned("launch", &study));
    let target = json!({"run_id": started["run_id"]});
    let input = target.to_string();
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    loop {
        // The fixture publishes its step-two warning after entering Running.
        // That write changes the manifest digest bound to a cancellation plan.
        let inspected = plans::structured(client.call("inspect", &input));
        let progress = &inspected["manifest"];
        if progress["state"] == "running" {
            if !progress["warnings"].as_array().unwrap().is_empty() {
                break;
            }
        } else {
            assert_eq!(progress["state"], "queued", "{progress}");
        }
        assert!(std::time::Instant::now() < deadline, "{progress}");
        thread::sleep(Duration::from_millis(10));
    }

    let place = json!({"run_id": started["run_id"], "place": {"probe": "Mill"}}).to_string();
    let early = plans::assert_tool_error(client.call("read_place", &place));
    assert!(early.contains("still active"), "{early}");
    let plan_input = plans::plan_args("cancel", &target);
    let plan = plans::structured(client.call("plan", &plan_input.to_string()));
    assert_eq!(plan["preview"]["source"]["run_id"], started["run_id"]);
    assert_eq!(plan["preview"]["source"]["state"], "running");
    let pending = plans::structured(client.call("plan", &plan_input.to_string()));
    assert_eq!(pending["preview"], plan["preview"]);
    assert_ne!(pending["plan_id"], plan["plan_id"]);
    let confirmed =
        plans::structured(client.call("cancel", &plans::execute_args(&plan, &target).to_string()));
    assert_eq!(confirmed["cancellation_requested"], true);
    loop {
        let progress = plans::structured(client.call("monitor", &input));
        if progress["state"] == "cancelled" {
            assert_eq!(progress["quality"], "partial");
            break;
        }
        assert_eq!(progress["state"], "running", "{progress}");
        assert!(std::time::Instant::now() < deadline, "{progress}");
        thread::sleep(Duration::from_millis(10));
    }
    // A distinct, unconsumed plan loses validity when its target terminates.
    let stale = plans::assert_tool_error(client.call(
        "cancel",
        &plans::execute_args(&pending, &target).to_string(),
    ));
    assert!(stale.contains("stale"), "{stale}");
}

#[test]
fn a_damaged_run_still_listed_is_replaced_by_a_new_one() {
    let mut client = Session::start("damaged");
    let study = include_str!("../../hydroflow-model/examples/hydraulic.json");
    let study: Value = serde_json::from_str(study).unwrap();
    let id = plans::structured(client.planned("launch", &study))["run_id"].clone();
    let wait = |client: &mut Session, id: &Value| {
        let target = json!({"run_id": id}).to_string();
        while plans::structured(client.call("monitor", &target))["state"] != "completed" {
            thread::sleep(Duration::from_millis(10));
        }
    };
    wait(&mut client, &id);
    plans::structured(client.call("list", "{}"));
    let run = client.root.join(id.as_str().unwrap());
    fs::write(run.join("fields/depth/c/2/0/0"), "").unwrap();
    // A list may still show the run, until something reads it again.
    plans::structured(client.call("list", "{}"));
    let fresh = plans::structured(client.planned("launch", &study));
    assert_eq!(fresh["damaged_run_id"], id);
    assert_ne!(fresh["run_id"], id);
    wait(&mut client, &fresh["run_id"]);
    let again = plans::structured(client.planned("launch", &study));
    assert_eq!(again["run_id"], fresh["run_id"]);
    assert!(again.get("damaged_run_id").is_none());
    // Neither a finished nor an active record that cannot be read hides the good run.
    fs::create_dir(client.root.join(".active/torn")).unwrap();
    fs::write(client.root.join(".active/torn/manifest.json"), "{").unwrap();
    let listed = plans::structured(client.call("list", r#"{"state":"completed"}"#));
    assert_eq!(listed["runs"][0]["run_id"], fresh["run_id"]);
    assert_eq!(listed["damaged_run_ids"], json!([id, "torn"]));
    for id in [id, json!("torn")] {
        let opened = client.call("inspect", &json!({"run_id": id}).to_string());
        assert!(plans::assert_tool_error(opened).contains("files on disk are damaged"));
    }
}

#[path = "stdio/campaign.rs"]
mod campaign;
#[path = "stdio/channel.rs"]
mod channel;
#[path = "stdio/draft.rs"]
mod draft;

#[path = "stdio/flood.rs"]
mod flood;
#[path = "stdio/summary.rs"]
mod summary;

#[test]
fn study_tools_return_json_and_accept_only_local_run_references() {
    let mut client = Session::start("study-tools");
    let study: Value =
        serde_json::from_str(include_str!("../../hydroflow-model/examples/dummy.json")).unwrap();
    let validated = client.call("validate", &study.to_string());
    let estimated = client.call("estimate", &study.to_string());
    let result = &estimated["result"]["structuredContent"];
    assert_eq!(result["cells"], 12);
    assert_eq!(
        result["resolved_study_sha256"],
        validated["result"]["structuredContent"]["resolved_study_sha256"],
    );
    let variant = client.call(
        "variant",
        &json!({"study": study, "name": "Alternative"}).to_string(),
    );
    let mut expected = study;
    expected["name"] = json!("Alternative");
    let validated_variant = plans::structured(client.call("validate", &expected.to_string()));
    assert_eq!(
        plans::structured(variant),
        json!({
            "name": "Alternative",
            "model": "dummy",
            "study_sha256": validated_variant["resolved_study_sha256"]
        })
    );
    assert_eq!(
        client.call(
            "plan",
            r#"{"tool":"export_series","arguments":{"run_id":"run-1-2-3","path":"/tmp/test"}}"#
        )["result"]["isError"],
        true
    );
    assert!(client.call("download_export", "{}").get("error").is_some());
}

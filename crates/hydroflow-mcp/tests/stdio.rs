//! Exercise raw request bytes that a JavaScript client would normalize.
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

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
        let mut child = Command::new(env!("CARGO_BIN_EXE_hydroflow-mcp"))
            .arg("--root")
            .arg(&root)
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
        let mut session = Self {
            child,
            replies,
            root,
        };
        let handshake = session.request(
            &json!({
                "jsonrpc":"2.0","id":1,"method":"initialize",
                "params":{"protocolVersion":"2025-11-25","capabilities":{},
                    "clientInfo":{"name":"hydroflow-test","version":"1"}}
            })
            .to_string(),
        );
        assert_eq!(handshake["result"]["protocolVersion"], "2025-11-25");
        session.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        session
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
        response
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
    let float = text.replace("\"duration_s\": 4", "\"duration_s\": 42.0");
    assert_eq!(client.call("validate", &float)["result"]["isError"], true);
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
fn hydraulic_tool_discovery_exposes_reviewed_documents() {
    let mut client = Session::start("discovery");
    let list = client.request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    let tools = list["result"]["tools"].as_array().unwrap();
    let tool = |name| tools.iter().find(|tool| tool["name"] == name).unwrap();
    let models: Vec<_> = tool("validate")["inputSchema"]["$defs"]["Model"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|model| model["const"].as_str().unwrap())
        .collect();
    assert_eq!(models, ["dummy", "swe_2d"]);
    assert_eq!(tool("resume")["inputSchema"]["required"], json!(["run_id"]));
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
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (key, source, media_type) in documents {
        let response = client.call("document", &json!({"document": key}).to_string());
        assert_eq!(
            response["result"]["structuredContent"],
            json!({
                "document": key,
                "source": source,
                "media_type": media_type,
                "content": fs::read_to_string(repo.join(source)).unwrap(),
            })
        );
    }
}

#[path = "stdio/campaign.rs"]
mod campaign;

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
    assert_eq!(variant["result"]["structuredContent"], expected);
    assert_eq!(
        client.call(
            "export_series",
            r#"{"run_id":"run-1-2-3","path":"/tmp/test"}"#
        )["result"]["isError"],
        true
    );
    assert!(client.call("download_export", "{}").get("error").is_some());
}

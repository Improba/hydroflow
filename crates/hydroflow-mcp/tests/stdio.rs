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
    fn start() -> Self {
        let root = std::env::temp_dir().join(format!("hydroflow-mcp-test-{}", std::process::id()));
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
        Self {
            child,
            replies,
            root,
        }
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
    let mut client = Session::start();
    let handshake = client.request(
        &json!({
            "jsonrpc":"2.0","id":1,"method":"initialize",
            "params":{"protocolVersion":"2025-11-25","capabilities":{},
                "clientInfo":{"name":"decoder-test","version":"1"}}
        })
        .to_string(),
    );
    assert_eq!(handshake["result"]["protocolVersion"], "2025-11-25");
    client.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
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

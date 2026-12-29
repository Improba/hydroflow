use std::{
    fs, io,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use hydroflow_app::{Comparison, RunEvent, SYNTHETIC_LABEL};
use hydroflow_model::manifest::{ArtefactKind, RunManifest, RunState};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const STUDY: &str = include_str!("../../hydroflow-model/examples/dummy.json");
const VALIDATE: &str = "/api/v1/studies/validate";
const RUNS: &str = "/api/v1/runs";
const LIST: &str = "/api/v1/runs/list";
const TIMEOUT: Duration = Duration::from_secs(10);

struct TestRoot(PathBuf);

impl TestRoot {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let index = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "hydroflow-d0-7-http-{}-{index}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test root {}: {error}", path.display()),
            }
        }
    }

    fn start(&self) -> Server {
        let child = Command::new(env!("CARGO_BIN_EXE_hydroflow-server"))
            .arg("--root")
            .arg(&self.0)
            .args(["--port", "0"])
            .env("HYDROFLOW_LOT", "d0-7")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut server = Server {
            child,
            address: None,
        };
        let stdout = server.child.stdout.take().unwrap();
        let (ready, startup) = mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            let result = BufReader::new(stdout).read_line(&mut line).map(|_| line);
            let _ = ready.send(result);
        });
        let line = startup
            .recv_timeout(TIMEOUT)
            .expect("server startup")
            .unwrap();
        let address: SocketAddr = line
            .trim()
            .strip_prefix("http://")
            .unwrap_or_else(|| panic!("expected a startup URL, got {line:?}"))
            .parse()
            .unwrap();
        assert_eq!(address.ip().to_string(), "127.0.0.1");
        server.address = Some(address);
        server
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Server {
    child: Child,
    address: Option<SocketAddr>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn request(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Response {
        let address = self.address.unwrap();
        let mut stream = TcpStream::connect_timeout(&address, TIMEOUT).unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        stream.set_write_timeout(Some(TIMEOUT)).unwrap();
        let mut request = format!(
            "{method} {path} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n",
            body.len()
        );
        if !headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("host"))
        {
            request.push_str(&format!("Host: {address}\r\n"));
        }
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(body);
        stream.write_all(request.as_bytes()).unwrap();
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        Response::parse(&bytes)
    }

    fn get(&self, path: &str) -> Response {
        self.request("GET", path, &[], "")
    }

    fn post(&self, path: &str, body: &str) -> Response {
        self.request("POST", path, &[("Content-Type", "application/json")], body)
    }
}

struct Response {
    status: u16,
    headers: String,
    body: Vec<u8>,
}

impl Response {
    fn parse(bytes: &[u8]) -> Self {
        let split = bytes
            .windows(4)
            .position(|bytes| bytes == b"\r\n\r\n")
            .unwrap();
        let headers = std::str::from_utf8(&bytes[..split]).unwrap().to_owned();
        let status = headers.split_whitespace().nth(1).unwrap().parse().unwrap();
        let mut response = Self {
            status,
            headers,
            body: Vec::new(),
        };
        let mut payload = &bytes[split + 4..];
        if response.header("transfer-encoding") == Some("chunked") {
            loop {
                let newline = payload
                    .windows(2)
                    .position(|bytes| bytes == b"\r\n")
                    .unwrap();
                let size =
                    usize::from_str_radix(std::str::from_utf8(&payload[..newline]).unwrap(), 16)
                        .unwrap();
                payload = &payload[newline + 2..];
                if size == 0 {
                    break;
                }
                response.body.extend_from_slice(&payload[..size]);
                assert_eq!(&payload[size..size + 2], b"\r\n");
                payload = &payload[size + 2..];
            }
        } else {
            response.body.extend_from_slice(payload);
        }
        response
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers.lines().skip(1).find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then(|| value.trim())
        })
    }

    fn assert_status(&self, expected: u16) {
        assert_eq!(
            self.status,
            expected,
            "{}",
            String::from_utf8_lossy(&self.body)
        );
    }

    fn json(&self, status: u16) -> Value {
        self.assert_status(status);
        assert_eq!(self.header("content-type"), Some("application/json"));
        serde_json::from_slice(&self.body).unwrap()
    }
}

// Check exact response members so text endpoints expose only the documented
// metadata. Typed decoding checks the nested manifest, event and comparison.
fn assert_keys(value: &Value, keys: &[&str]) {
    let object = value.as_object().unwrap();
    assert_eq!(object.len(), keys.len(), "unexpected response: {value}");
    assert!(
        keys.iter().all(|key| object.contains_key(*key)),
        "missing response members: {value}"
    );
}

fn assert_terminal_events(response: Response) {
    response.assert_status(200);
    assert_eq!(response.header("content-type"), Some("text/event-stream"));
    let body = std::str::from_utf8(&response.body)
        .unwrap()
        .replace("\r\n", "\n");
    let mut progress = Vec::new();
    let mut warnings = Vec::new();
    let mut completed = false;
    for block in body.split("\n\n") {
        let Some(kind) = block.lines().find_map(|line| line.strip_prefix("event: ")) else {
            continue;
        };
        assert!(!completed, "event after terminal state: {block}");
        let data = block
            .lines()
            .find_map(|line| line.strip_prefix("data: "))
            .unwrap();
        let value: Value = serde_json::from_str(data).unwrap();
        match kind {
            "progress" | "warning" => {
                let event: RunEvent = serde_json::from_value(value).unwrap();
                assert_eq!(event.total_steps, 4);
                assert_eq!(event.elapsed_s, event.step);
                if kind == "progress" {
                    assert!(event.warning.is_none());
                    progress.push(event.step);
                } else {
                    assert!(event.warning.is_some_and(|warning| !warning.is_empty()));
                    warnings.push(event.step);
                }
            }
            "state" => {
                assert_eq!(value, json!({"state": "completed"}));
                completed = true;
            }
            _ => panic!("unexpected SSE event: {block}"),
        }
    }
    assert_eq!(progress, [1, 2, 3, 4]);
    assert_eq!(warnings, [2]);
    assert!(completed);
}

fn launch_and_inspect(server: &Server, study: &str) -> RunManifest {
    let validated = server.post(VALIDATE, study).json(200);
    assert_keys(&validated, &["label", "resolved_study_sha256"]);
    assert_eq!(validated["label"], SYNTHETIC_LABEL);
    let launched = server.post(RUNS, study).json(202);
    assert_keys(&launched, &["label", "resolved_study_sha256", "run_id"]);
    assert_eq!(launched["label"], SYNTHETIC_LABEL);
    let digest = &validated["resolved_study_sha256"];
    let digest_text = digest.as_str().unwrap();
    assert_eq!(digest_text.len(), 64);
    assert_eq!(&launched["resolved_study_sha256"], digest);
    let id = launched["run_id"].as_str().unwrap();
    let run_path = format!("{RUNS}/{id}");
    assert_terminal_events(server.get(&format!("{run_path}/events")));

    let inspected = server.get(&run_path).json(200);
    assert_keys(&inspected, &["label", "manifest"]);
    assert_eq!(inspected["label"], SYNTHETIC_LABEL);
    let manifest: RunManifest = serde_json::from_value(inspected["manifest"].clone()).unwrap();
    manifest.validate().unwrap();
    assert_eq!(manifest.state, RunState::Completed);
    assert_eq!(manifest.run_id.as_str(), id);
    assert_eq!(manifest.resolved_study_sha256.as_str(), digest_text);
    let monitor = server.get(&format!("{run_path}/monitor")).json(200);
    assert_eq!(
        monitor,
        json!({
            "label": SYNTHETIC_LABEL,
            "run_id": id,
            "state": "completed",
            "step": 4,
            "total_steps": 4,
            "elapsed_s": 4,
            "warning": manifest.warnings.last().unwrap(),
        })
    );
    manifest
}

#[test]
fn runs_synthetic_studies_streams_events_and_rebuilds_the_index() {
    let root = TestRoot::new();
    let server = root.start();
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
    let left = launch_and_inspect(&server, STUDY);
    let shifted = STUDY.replace("\"elevation_m\": 120.0", "\"elevation_m\": 124.0");
    assert_ne!(shifted, STUDY);
    let right = launch_and_inspect(&server, &shifted);
    assert_ne!(left.run_id, right.run_id);
    assert_ne!(left.resolved_study_sha256, right.resolved_study_sha256);

    let field = left
        .artefacts
        .iter()
        .find(|artefact| {
            artefact.kind == ArtefactKind::Field
                && artefact.path.as_str() == "fields/dummy_signal/c/0/0/0"
        })
        .expect("initial synthetic signal chunk");
    let field_response = server.get(&format!(
        "{RUNS}/{}/fields/{}",
        left.run_id.as_str(),
        field.sha256.as_str()
    ));
    field_response.assert_status(200);
    assert_eq!(
        field_response.header("content-type"),
        Some("application/octet-stream")
    );
    assert_eq!(
        format!("{:x}", Sha256::digest(&field_response.body)),
        field.sha256.as_str()
    );
    assert_eq!(field_response.body.len() as u64, field.size_bytes.get());

    let body = json!({"left_run_id": left.run_id, "right_run_id": right.run_id});
    let compared = server.post("/api/v1/compare", &body.to_string()).json(200);
    assert_keys(&compared, &["label", "comparison"]);
    assert_eq!(compared["label"], SYNTHETIC_LABEL);
    let comparison: Comparison = serde_json::from_value(compared["comparison"].clone()).unwrap();
    assert_eq!(comparison.left_run_id, left.run_id);
    assert_eq!(comparison.right_run_id, right.run_id);
    assert_eq!(comparison.frame_count, 3);
    assert_eq!(comparison.variables.len(), 3);
    for variable in comparison.variables {
        assert_eq!(variable.sample_count, 36);
        assert_eq!(variable.max_absolute_difference, 1.0);
        assert_eq!(variable.mean_absolute_difference, 1.0);
        assert_eq!(variable.signed_bias, 1.0);
    }

    let listed = server.post(LIST, "{}").json(200);
    assert_keys(&listed, &["label", "runs"]);
    assert_eq!(listed["label"], SYNTHETIC_LABEL);
    let runs = listed["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    for manifest in [&left, &right] {
        let summary = json!({
            "run_id": manifest.run_id,
            "state": "completed",
            "queued_at": manifest.timestamps.queued_at,
            "resolved_study_sha256": manifest.resolved_study_sha256,
        });
        assert!(runs.contains(&summary), "missing summary: {summary}");
    }
    assert_eq!(
        server.post(LIST, r#"{"state":"completed"}"#).json(200),
        listed
    );
    assert_eq!(
        server.post(LIST, r#"{"state":"failed"}"#).json(200)["runs"],
        json!([])
    );
    drop(server);
    let index = root.0.join(".index.redb");
    fs::remove_file(&index).unwrap();
    let restarted = root.start();
    assert_eq!(restarted.post(LIST, "{}").json(200), listed);
    assert!(index.is_file());
    let prefix = format!("{RUNS}/{}/fields", left.run_id.as_str());
    restarted
        .get(&format!("{prefix}/{}", "0".repeat(64)))
        .assert_status(404);
    let path = root.0.join(left.run_id.as_str()).join(field.path.as_str());
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] ^= 1;
    fs::write(&path, bytes).unwrap();
    restarted
        .get(&format!("{prefix}/{}", field.sha256.as_str()))
        .assert_status(409);
}

#[test]
fn rejects_duplicate_keys_float_counts_and_explicit_null() {
    let root = TestRoot::new();
    let server = root.start();
    let duplicate = STUDY.replace("\"columns\": 4", "\"columns\": 4, \"columns\": 4");
    let integer_count = STUDY.replace("\"duration_s\": 4", "\"duration_s\": 42");
    let float_count = STUDY.replace("\"duration_s\": 4", "\"duration_s\": 42.0");
    assert_ne!(duplicate, STUDY);
    assert_ne!(integer_count, STUDY);
    assert_ne!(float_count, STUDY);
    server.post(VALIDATE, &integer_count).assert_status(200);
    for path in [VALIDATE, RUNS] {
        assert!(
            server.post(path, &duplicate).json(400)["message"]
                .as_str()
                .unwrap()
                .contains("duplicate key")
        );
        assert!(
            server.post(path, &float_count).json(400)["message"]
                .as_str()
                .unwrap()
                .contains("duration_s")
        );
    }
    for body in [
        r#"{"state":null}"#,
        r#"{"state":"running","state":"completed"}"#,
    ] {
        assert!(
            server.post(LIST, body).json(400)["message"]
                .as_str()
                .is_some_and(|message| !message.is_empty())
        );
    }
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
}

#[test]
fn rejects_foreign_host_origin_and_post_without_json_content_type() {
    let root = TestRoot::new();
    let server = root.start();
    for (name, value) in [("Host", "example.com"), ("Origin", "https://example.com")] {
        server
            .request(
                "POST",
                LIST,
                &[(name, value), ("Content-Type", "application/json")],
                "{}",
            )
            .assert_status(403);
    }
    server.request("POST", LIST, &[], "{}").assert_status(415);
}

#[test]
fn cancel_does_not_wait_for_a_long_run() {
    let root = TestRoot::new();
    let server = root.start();
    let mut input: Value = serde_json::from_str(STUDY).unwrap();
    input["conditions"]["duration_s"] = json!(100_000);
    input["outputs"]["every_steps"] = json!(1000);
    let started = server.post(RUNS, &input.to_string()).json(202);
    let path = format!("{RUNS}/{}", started["run_id"].as_str().unwrap());
    let ack = server
        .request("POST", &format!("{path}/cancel"), &[], "")
        .json(202);
    assert_eq!(ack["cancellation_requested"], true);
    let stream = server.get(&format!("{path}/events"));
    stream.assert_status(200);
    assert!(
        String::from_utf8(stream.body)
            .unwrap()
            .contains("cancelled")
    );
    assert_eq!(
        server.get(&path).json(200)["manifest"]["state"],
        "cancelled"
    );
    server
        .post(&format!("{path}/cancel"), "")
        .assert_status(409);
    let described = server.get("/api/v1/openapi.json").json(200);
    assert_eq!(described, hydroflow_server::openapi::document());
}

#[test]
fn archived_event_batches_have_no_gaps_or_duplicates() {
    let root = TestRoot::new();
    let server = root.start();
    let mut study: Value = serde_json::from_str(STUDY).unwrap();
    study["conditions"]["duration_s"] = json!(513);
    study["outputs"]["every_steps"] = json!(513);
    let response = server.post(RUNS, &study.to_string()).json(202);
    let id = response["run_id"].as_str().unwrap();
    let path = format!("{RUNS}/{id}/events");
    for _ in 0..2 {
        let reply = server.get(&path);
        reply.assert_status(200);
        let text = String::from_utf8(reply.body).unwrap();
        let data: Vec<Value> = text
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .map(|payload| serde_json::from_str(payload).unwrap())
            .collect();
        let steps: Vec<u64> = data
            .iter()
            .filter(|v| v.get("warning").is_none())
            .filter_map(|v| v["step"].as_u64())
            .collect();
        assert_eq!(steps, (1..=513).collect::<Vec<_>>());
        assert_eq!(data.last().unwrap()["state"], "completed");
    }
}

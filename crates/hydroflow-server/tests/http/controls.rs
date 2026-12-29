use super::*;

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

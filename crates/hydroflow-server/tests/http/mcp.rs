use super::*;

pub(super) fn invoke(server: &Server, name: &str, arguments: &str) -> Response {
    let request = format!(
        r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#
    );
    server.request(
        "POST",
        "/mcp",
        &[
            ("Content-Type", "application/json"),
            ("Accept", "application/json, text/event-stream"),
            ("MCP-Protocol-Version", "2025-11-25"),
        ],
        &request,
    )
}

#[test]
fn mcp_requests_preserve_key_uniqueness_and_number_tokens() {
    let root = TestRoot::new();
    let server = root.start();
    let duplicate = STUDY.replace("\"columns\": 4", "\"columns\": 4, \"columns\": 4");
    let integer = STUDY.replace("\"duration_s\": 4", "\"duration_s\": 42");
    let float = STUDY.replace("\"duration_s\": 4", "\"duration_s\": 42.0");
    let rejected = invoke(&server, "validate", &duplicate).json(400);
    assert_eq!(rejected["id"], 9);
    assert_eq!(rejected["error"]["code"], -32600);
    let valid = invoke(&server, "validate", &integer).json(200);
    assert_eq!(
        valid["result"]["structuredContent"]["label"],
        SYNTHETIC_LABEL
    );
    let invalid = invoke(&server, "validate", &float).json(200);
    assert_eq!(invalid["result"]["isError"], true);
    for args in ["{}", r#"{"state":"completed"}"#] {
        let response = invoke(&server, "list", args).json(200);
        assert_eq!(response["result"]["structuredContent"]["runs"], json!([]));
    }
    let null = invoke(&server, "list", r#"{"state":null}"#).json(200);
    assert_eq!(null["result"]["isError"], true);
}

#[test]
fn mcp_exposes_hydraulic_operations_over_http() {
    let root = TestRoot::new();
    let server = root.start();
    let validated = invoke(&server, "validate", HYDRAULIC).json(200);
    let output = &validated["result"]["structuredContent"];
    assert_eq!(output, &server.post(VALIDATE, HYDRAULIC).json(200));
    let model_list = invoke(&server, "models", "{}").json(200);
    assert_eq!(
        model_list["result"]["structuredContent"],
        server.post("/api/v1/models", "{}").json(200)
    );
    let input = r#"{"document":"limits"}"#;
    let limits = invoke(&server, "document", input).json(200);
    assert_eq!(
        limits["result"]["structuredContent"],
        server.post("/api/v1/document", input).json(200)
    );
    let missing = invoke(&server, "resume", r#"{"run_id":"run-1-2-3"}"#).json(200);
    assert_eq!(missing["result"]["isError"], true);
}

#[test]
fn terrain_uploads_can_continue_across_http_transports() {
    let root = TestRoot::new();
    let server = root.start();
    // SHA-256 of the three exact bytes abc, deliberately not a GeoTIFF.
    let sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let first = json!({
        "input_sha256": sha256, "size_bytes": 3, "offset_bytes": 0, "data_base64": "YQ=="
    });
    let received = server
        .post("/api/v1/terrain/upload-chunk", &first.to_string())
        .json(200);
    assert_eq!(received["received_bytes"], 1);

    let rest = json!({
        "input_sha256": sha256, "size_bytes": 3, "offset_bytes": 1, "data_base64": "YmM="
    });
    let received = invoke(&server, "upload_terrain_chunk", &rest.to_string()).json(200);
    assert_eq!(received["result"]["structuredContent"]["received_bytes"], 3);

    let input = json!({"input_sha256": sha256, "options": {
        "source": "Control", "licence": "Project test fixture", "source_date": "2026-01-01"
    }});
    let rejected = invoke(&server, "import_terrain", &input.to_string()).json(200);
    assert_eq!(rejected["result"]["isError"], true);
    assert!(
        rejected["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("GeoTIFF")
    );
    let consumed = server
        .post("/api/v1/terrain/import", &input.to_string())
        .json(400);
    assert!(
        consumed["message"]
            .as_str()
            .unwrap()
            .contains("upload terrain bytes")
    );
}

#[test]
fn mcp_reads_the_campaign_report_through_the_shared_http_host() {
    let root = TestRoot::new();
    let server = root.start();
    let input = json!({
        "campaign": r#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"base","study":"base.json"}]}"#,
        "studies": {"base.json": STUDY}
    });
    let launched = invoke(&server, "campaign_launch", &input.to_string()).json(200);
    let id = launched["result"]["structuredContent"]["campaign_id"]
        .as_str()
        .unwrap();
    let args = json!({"campaign_id":id}).to_string();
    let deadline = std::time::Instant::now() + TIMEOUT;
    loop {
        let reply = invoke(&server, "campaign_result", &args).json(200);
        let report = &reply["result"]["structuredContent"];
        match report["runs"][0]["state"].as_str() {
            Some("queued" | "running") => {
                assert!(std::time::Instant::now() < deadline, "{report}");
                thread::sleep(Duration::from_millis(10));
            }
            Some("completed") => {
                assert_eq!(
                    report,
                    &server.get(&format!("/api/v1/campaigns/{id}")).json(200)
                );
                break;
            }
            _ => panic!("unexpected campaign report: {reply}"),
        }
    }
}

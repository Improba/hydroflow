use super::*;

#[path = "../../../hydroflow-mcp/tests/support/plans.rs"]
mod plans;

pub(super) fn invoke(server: &Server, name: &str, arguments: &str) -> Response {
    let request = format!(
        r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#
    );
    rpc(server, &request)
}

fn rpc(server: &Server, request: &str) -> Response {
    server.request(
        "POST",
        "/mcp",
        &[
            ("Content-Type", "application/json"),
            ("Accept", "application/json, text/event-stream"),
            ("MCP-Protocol-Version", "2025-11-25"),
        ],
        request,
    )
}

pub(super) fn planned(server: &Server, tool: &str, arguments: &Value) -> Value {
    let plan_input = plans::plan_args(tool, arguments).to_string();
    let plan = plans::structured(invoke(server, "plan", &plan_input).json(200));
    let execution = plans::execute_args(&plan, arguments).to_string();
    plans::structured(invoke(server, tool, &execution).json(200))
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
    let plan_request = |study: &str| format!(r#"{{"tool":"launch","arguments":{study}}}"#);
    assert_eq!(
        invoke(&server, "plan", &plan_request(&duplicate)).json(400)["error"]["code"],
        -32600
    );
    let valid = invoke(&server, "validate", &integer).json(200);
    assert_eq!(
        valid["result"]["structuredContent"]["label"],
        SYNTHETIC_LABEL
    );
    let invalid = invoke(&server, "validate", &float).json(200);
    assert_eq!(invalid["result"]["isError"], true);
    plans::assert_tool_error(invoke(&server, "plan", &plan_request(&float)).json(200));
    for args in ["{}", r#"{"state":"completed"}"#] {
        let response = invoke(&server, "list", args).json(200);
        assert_eq!(response["result"]["structuredContent"]["runs"], json!([]));
    }
    let null = invoke(&server, "list", r#"{"state":null}"#).json(200);
    assert_eq!(null["result"]["isError"], true);
}

#[test]
fn http_mcp_protocol_errors_fit_the_wire_budget() {
    let root = TestRoot::new();
    let server = root.start();
    let key = json!(format!("private-key{}", "\\".repeat(45 * 1024)));
    let duplicate = format!(r#"{{{key}:["private-value"],{key}:[]}}"#);
    let response = invoke(&server, "validate", &duplicate);
    assert!(response.body.len() <= 128 * 1024);
    let error = response.json(400);
    assert_eq!(error["id"], 9);
    assert_eq!(error["error"]["code"], -32600);
    let wire = std::str::from_utf8(&response.body).unwrap();
    assert!(wire.contains("MCP size limit"));
    assert!(!wire.contains("private-"));

    let id = json!("\\".repeat(70 * 1024));
    let request = format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"unknown"}}}}"#,
    );
    let response = rpc(&server, &request);
    assert!(response.body.len() <= 128 * 1024);
    let error = response.json(400);
    assert_eq!(error["error"]["code"], -32600);
    assert!(error.get("id").is_none());
}

#[test]
fn http_mcp_enforces_request_id_and_response_budgets_before_launch() {
    let root = TestRoot::new();
    let server = root.start();
    plans::assert_request_id_budget(|request, status| {
        let response = rpc(&server, &request.to_string());
        assert!(response.body.len() <= 128 * 1024);
        response.json(status)
    });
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
    let limits = plans::structured(invoke(&server, "document", input).json(200));
    let mut document = server.post("/api/v1/document", input).json(200);
    let content = document.as_object_mut().unwrap().remove("content").unwrap();
    document["sha256"] = json!(format!("{:x}", Sha256::digest(content.as_str().unwrap())));
    assert_eq!(limits, document);
    let missing = invoke(&server, "resume", r#"{"run_id":"run-1-2-3"}"#).json(200);
    assert_eq!(missing["result"]["isError"], true);
}

#[test]
fn http_mcp_plans_bind_to_the_exact_tool_arguments_and_host() {
    let root = TestRoot::new();
    let server = root.start();
    let foreign_root = TestRoot::new();
    let foreign = foreign_root.start();
    plans::assert_launch_gate(
        |name, args| invoke(&server, name, args).json(200),
        |name, args| invoke(&foreign, name, args).json(200),
    );
}

#[test]
fn http_mcp_discovery_and_oversized_errors_fit_the_wire_budget() {
    let root = TestRoot::new();
    let server = root.start();
    let discovery = rpc(&server, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).json(200);
    plans::assert_response_size(&discovery);
    let tools = discovery["result"]["tools"].as_array().unwrap();
    for name in [
        "validate",
        "plan",
        "launch",
        "cancel",
        "document",
        "study_activity",
    ] {
        assert!(tools.iter().any(|tool| tool["name"] == name), "{name}");
    }
    plans::assert_oversized_error(|name, args| invoke(&server, name, args).json(200));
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
    let plan_input = plans::plan_args("import_terrain", &input).to_string();
    let rejected = invoke(&server, "plan", &plan_input).json(200);
    assert!(plans::assert_tool_error(rejected).contains("GeoTIFF"));
    let still_uploaded = server
        .post("/api/v1/terrain/import", &input.to_string())
        .json(400);
    assert!(
        still_uploaded["message"]
            .as_str()
            .unwrap()
            .contains("GeoTIFF")
    );
    assert!(!root.0.join("terrain-imports").exists());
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
    let campaign = format!(
        "{}{}",
        " ".repeat(40 * 1024),
        json!({
            "schema_version":1, "max_parallel":1, "runs":[
                {"id":"base", "study":"base.json"}, {"id":"replica", "study":"base.json"}
            ]
        })
    );
    let input = json!({"campaign":campaign, "studies":{"base.json":STUDY}});
    let launched = planned(&server, "campaign_launch", &input);
    let id = launched["campaign_id"].as_str().unwrap();
    let args = json!({"campaign_id":id}).to_string();
    let deadline = std::time::Instant::now() + TIMEOUT;
    let mut polls = 0;
    loop {
        let reply = invoke(&server, "campaign_result", &args).json(200);
        polls += 1;
        let report = &reply["result"]["structuredContent"];
        let runs = report["runs"].as_array().unwrap();
        assert_eq!(runs.len(), 2);
        if runs.iter().all(|run| run["state"] == "completed") {
            assert_eq!(
                report,
                &server.get(&format!("/api/v1/campaigns/{id}")).json(200)
            );
            break;
        }
        assert!(
            runs.iter().all(|run| matches!(
                run["state"].as_str(),
                Some("queued" | "running" | "completed")
            )),
            "unexpected campaign report: {reply}"
        );
        assert!(std::time::Instant::now() < deadline, "{report}");
        thread::sleep(Duration::from_millis(10));
    }
    let validated = server.post(VALIDATE, STUDY).json(200);
    let filter = json!({"study_sha256":validated["resolved_study_sha256"]});
    let page = plans::structured(invoke(&server, "study_activity", &filter.to_string()).json(200));
    assert_eq!(page["entries"][0]["tool"], "plan");
    assert_eq!(page["entries"][0]["planned_tool"], "campaign_launch");
    assert_eq!(page["entries"][1]["tool"], "campaign_launch");
    let entries = page["entries"].as_array().unwrap();
    assert_eq!(entries.len(), (2 + polls).min(64));
    assert!(
        entries[2..]
            .iter()
            .all(|entry| entry["tool"] == "campaign_result")
    );

    use std::os::unix::fs::PermissionsExt;
    let inventory = root.0.join(".campaigns").join(id).join("inputs.json");
    let permissions = fs::metadata(&inventory).unwrap().permissions();
    fs::set_permissions(&inventory, fs::Permissions::from_mode(0o000)).unwrap();
    // A privileged test process can read mode-000 files. The app unit test
    // supplies PermissionDenied directly on hosts where this control cannot.
    if let Err(why) = fs::File::open(&inventory) {
        assert_eq!(why.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(server.get(&format!("/api/v1/campaigns/{id}")).status, 200);
        let error = plans::assert_tool_error(invoke(&server, "campaign_result", &args).json(200));
        assert!(error.contains("Study activity could not be recorded"));
        let readback =
            plans::structured(invoke(&server, "study_activity", &filter.to_string()).json(200));
        assert_eq!(readback, page);
    }
    fs::set_permissions(&inventory, permissions).unwrap();
}

#[test]
fn http_mcp_activity_links_run_calls_to_both_studies_after_restart() {
    let root = TestRoot::new();
    let server = root.start();
    let study_b = STUDY.replace("Dummy study", "Other study");
    assert_ne!(study_b, STUDY);
    let run_a = planned(&server, "launch", &serde_json::from_str(STUDY).unwrap());
    let run_b = server.post(RUNS, &study_b).json(202);
    for run in [&run_a, &run_b] {
        let id = run["run_id"].as_str().unwrap();
        assert_eq!(server.get(&format!("{RUNS}/{id}/events")).status, 200);
    }
    let compare = json!({"left_run_id":run_a["run_id"], "right_run_id":run_b["run_id"]});
    plans::structured(invoke(&server, "compare", &compare.to_string()).json(200));
    let inspect = json!({"run_id":run_a["run_id"]});
    plans::structured(invoke(&server, "inspect", &inspect.to_string()).json(200));
    plans::assert_tool_error(invoke(&server, "cancel", &inspect.to_string()).json(200));
    drop(server);
    let server = root.start();
    let read = |run: &Value| {
        let request = json!({"study_sha256":run["resolved_study_sha256"]});
        plans::structured(invoke(&server, "study_activity", &request.to_string()).json(200))
    };
    let outcomes = |page: Value| {
        page["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|record| json!([record["tool"], record["outcome"]]))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        outcomes(read(&run_a)),
        [
            json!(["plan", "ok"]),
            json!(["launch", "ok"]),
            json!(["compare", "ok"]),
            json!(["inspect", "ok"]),
            json!(["cancel", "error"])
        ]
    );
    assert_eq!(outcomes(read(&run_b)), [json!(["compare", "ok"])]);
    let id = run_a["run_id"].as_str().unwrap();
    assert_eq!(
        server.get(&format!("{RUNS}/{id}")).json(200)["manifest"]["state"],
        "completed"
    );
}

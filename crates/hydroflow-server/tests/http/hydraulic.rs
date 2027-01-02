use super::*;
use hydroflow_app::model_label;
use hydroflow_model::study::Model;

fn assert_terminal(server: &Server, run_path: &str, state: &str) {
    let response = server.get(&format!("{run_path}/events"));
    response.assert_status(200);
    assert_eq!(response.header("content-type"), Some("text/event-stream"));
    let body = std::str::from_utf8(&response.body).unwrap();
    let terminal: Value = body
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("data:"))
        .map(|payload| serde_json::from_str(payload).unwrap())
        .expect("terminal SSE state");
    let quality = if state == "completed" {
        "complete"
    } else {
        "partial"
    };
    assert_eq!(
        terminal,
        json!({"state": state, "quality": quality}),
        "{body}"
    );
}

#[test]
fn hydraulic_archives_are_visible_alongside_synthetic_archives() {
    let root = TestRoot::new();
    let server = root.start();
    let label = model_label(Model::Swe2d);
    let validated = server.post(VALIDATE, HYDRAULIC).json(200);
    assert_eq!(validated["label"], label);
    let launched = server.post(RUNS, HYDRAULIC).json(202);
    assert_eq!(launched["label"], label);
    assert_eq!(
        launched["resolved_study_sha256"],
        validated["resolved_study_sha256"]
    );
    let id = launched["run_id"].as_str().unwrap();
    let path = format!("{RUNS}/{id}");
    assert_terminal(&server, &path, "completed");
    let monitor = server.get(&format!("{path}/monitor")).json(200);
    assert_eq!(monitor["state"], "completed");
    assert_eq!(monitor["label"], label);
    assert_eq!(monitor["elapsed_s"], 4);

    let inspected = server.get(&path).json(200);
    assert_eq!(inspected["label"], label);
    let manifest: RunManifest = serde_json::from_value(inspected["manifest"].clone()).unwrap();
    assert_eq!(manifest.model, Model::Swe2d);
    assert!(manifest.diagnostics.is_some());
    let chunk = manifest
        .artefacts
        .iter()
        .find(|artefact| artefact.path.as_str() == "fields/depth/c/0/0/0")
        .expect("initial depth chunk");
    let response = server.get(&format!("{path}/fields/{}", chunk.sha256.as_str()));
    response.assert_status(200);
    assert_eq!(
        format!("{:x}", Sha256::digest(response.body)),
        chunk.sha256.as_str()
    );

    let comparison = server
        .post(
            "/api/v1/compare",
            &json!({"left_run_id": id, "right_run_id": id}).to_string(),
        )
        .json(200);
    assert_eq!(comparison["label"], label);
    assert_eq!(comparison["comparison"]["frame_count"], 3);
    server
        .request("POST", &format!("{path}/resume"), &[], "")
        .assert_status(409);

    let dummy = launch_and_inspect(&server, STUDY);
    let list = server.post(LIST, "{}").json(200);
    assert_ne!(list["label"], SYNTHETIC_LABEL);
    assert_ne!(list["label"], label);
    let runs = list["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    for (run_id, model) in [(id, "swe_2d"), (dummy.run_id.as_str(), "dummy")] {
        let run = runs.iter().find(|run| run["run_id"] == run_id).unwrap();
        assert_eq!(run["model"], model);
        assert_eq!(run["state"], "completed");
    }

    drop(server);
    fs::remove_file(root.0.join(".index.redb")).unwrap();
    let restarted = root.start();
    assert_eq!(restarted.post(LIST, "{}").json(200), list);
}

#[test]
fn resume_uses_an_empty_post_and_keeps_the_parent_archive() {
    let root = TestRoot::new();
    let server = root.start();
    let mut study: Value = serde_json::from_str(HYDRAULIC).unwrap();
    // Keep the output small and leave enough integration work for a deadline stop.
    study["conditions"]["duration_s"] = json!(20_000);
    study["outputs"]["every_steps"] = json!(20_000);
    study["numerics"]["max_runtime_ms"] = json!(1);
    let launched = server.post(RUNS, &study.to_string()).json(202);
    let parent = launched["run_id"].as_str().unwrap();
    let parent_path = format!("{RUNS}/{parent}");
    assert_terminal(&server, &parent_path, "interrupted");
    let parent_record = server.get(&parent_path).json(200);
    assert_eq!(parent_record["quality"], "partial");
    let input = json!({"run_id": parent}).to_string();
    assert_eq!(
        server.get(&format!("{parent_path}/monitor")).json(200)["quality"],
        "partial"
    );
    let inspected_via_mcp = super::mcp::invoke(&server, "inspect", &input).json(200);
    assert_eq!(
        inspected_via_mcp["result"]["structuredContent"]["quality"],
        "partial"
    );
    let exported = server.post("/api/v1/exports/series", &input).json(200);
    let run_args = json!({"run_id": parent});
    let exported_via_mcp = super::mcp::planned(&server, "export_series", &run_args);
    assert_eq!(exported_via_mcp, exported);
    assert_eq!(exported["artifact"]["quality"], "partial");
    let response = server.get(exported["download_path"].as_str().unwrap());
    response.assert_status(200);
    assert_eq!(response.header("hydroflow-result-quality"), Some("partial"));
    let resume_path = format!("{parent_path}/resume");
    server
        .request("POST", &resume_path, &[], "{}")
        .assert_status(400);
    server
        .request("POST", "/api/v1/runs/run-1-2-3/resume", &[], "")
        .assert_status(404);
    let successor = server.request("POST", &resume_path, &[], "").json(202);
    assert_keys(&successor, &["label", "resolved_study_sha256", "run_id"]);
    assert_eq!(successor["label"], model_label(Model::Swe2d));
    assert_eq!(
        successor["resolved_study_sha256"],
        launched["resolved_study_sha256"]
    );
    let next = successor["run_id"].as_str().unwrap();
    assert_ne!(next, parent);
    let next_path = format!("{RUNS}/{next}");
    assert_terminal(&server, &next_path, "interrupted");
    let inspected = server.get(&next_path).json(200);
    assert_eq!(inspected["manifest"]["resumed_from"], parent);
    let mcp_resume = super::mcp::planned(&server, "resume", &run_args);
    let mcp_next = mcp_resume["run_id"].as_str().unwrap();
    assert_ne!(mcp_next, parent);
    assert_ne!(mcp_next, next);
    assert_eq!(
        mcp_resume["resolved_study_sha256"],
        successor["resolved_study_sha256"]
    );
    let mcp_path = format!("{RUNS}/{mcp_next}");
    assert_terminal(&server, &mcp_path, "interrupted");
    assert_eq!(
        server.get(&mcp_path).json(200)["manifest"]["resumed_from"],
        parent
    );
    assert_eq!(server.get(&parent_path).json(200), parent_record);
}

#[test]
fn a_place_is_read_over_http_or_refused() {
    let root = TestRoot::new();
    let server = root.start();
    let done = |study: &str| {
        let id = server.post(RUNS, study).json(202)["run_id"].take();
        assert_terminal(
            &server,
            &format!("{RUNS}/{}", id.as_str().unwrap()),
            "completed",
        );
        id
    };
    let id = done(include_str!(
        "../../../hydroflow-model/examples/channel.json"
    ));
    let read = |id: &Value, easting: f64| {
        let place = json!({"position": {"easting_m": easting, "northing_m": 6600007.5}});
        server.post(
            &format!("{RUNS}/place"),
            &json!({"run_id": id, "place": place}).to_string(),
        )
    };
    let found = read(&id, 700010.0).json(200);
    assert!(found["max_depth_m"].as_f64().unwrap() > 0.0, "{found}");
    read(&id, 0.0).assert_status(400);
    read(&json!("run-1-2-3"), 700010.0).assert_status(404);
    read(&done(HYDRAULIC), 700010.0).assert_status(409);
}

#[test]
fn discovery_routes_accept_only_the_document_keys() {
    let root = TestRoot::new();
    let server = root.start();
    let models = server.post("/api/v1/models", "{}").json(200);
    let model_names: Vec<_> = models["models"]
        .as_array()
        .unwrap()
        .iter()
        .map(|model| model["model"].as_str().unwrap())
        .collect();
    assert_eq!(model_names, ["dummy", "swe_2d"]);
    server
        .post("/api/v1/models", r#"{"model":"dummy"}"#)
        .assert_status(400);
    let sheet = server
        .post("/api/v1/document", r#"{"document":"sheet"}"#)
        .json(200);
    assert_keys(&sheet, &["document", "source", "media_type", "content"]);
    assert_eq!(sheet["document"], "sheet");
    assert_eq!(sheet["media_type"], "text/markdown");
    assert_eq!(
        sheet["content"],
        include_str!("../../../../docs/science/models/shallow-water-2d.md")
    );
    server
        .post("/api/v1/document", r#"{"document":"docs/PRODUCT.md"}"#)
        .assert_status(400);
}

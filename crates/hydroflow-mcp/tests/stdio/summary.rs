use std::path::Path;

use hydroflow_app::{
    Application, LaunchPolicy,
    model::{manifest::RunState, study::Study},
    summary::SummaryInput,
};
use sha2::{Digest, Sha256};

use super::*;

fn fixture(root: &Path) -> (Application, Study) {
    let study = hydroflow_app::validate_study(include_bytes!(
        "../../../hydroflow-model/examples/dummy.json"
    ))
    .unwrap();
    let worker =
        PathBuf::from(env!("CARGO_BIN_EXE_hydroflow-mcp")).with_file_name("hydroflow-runner");
    (Application::new(root, &worker).unwrap(), study)
}

#[test]
fn returns_exact_summary_bytes_for_local_verified_runs() {
    let mut session = Session::start("summary");
    let (app, study) = fixture(&session.root);
    let first = app.launch(&study, LaunchPolicy::Fresh).unwrap();
    let second = app.launch(&study, LaunchPolicy::Fresh).unwrap();
    for id in [&first, &second] {
        assert_eq!(
            app.wait(id, Duration::from_secs(8)).unwrap().state,
            RunState::Completed
        );
    }
    let expected = app
        .study_summary(&SummaryInput {
            run_ids: vec![first.clone(), second.clone()],
        })
        .unwrap()
        .to_bytes()
        .unwrap();
    let arguments = json!({"run_ids": [&first, &second]}).to_string();
    let reply = plans::structured(session.call("study_summary", &arguments));
    let mut sorted = [first.as_str(), second.as_str()];
    sorted.sort_unstable();
    assert_eq!(
        reply,
        json!({
            "run_ids": sorted,
            "media_type": "application/json",
            "size_bytes": expected.len(),
            "sha256": format!("{:x}", Sha256::digest(&expected)),
            "content": std::str::from_utf8(&expected).unwrap(),
        })
    );
    let reversed = json!({"run_ids": [&second, &first]}).to_string();
    assert_eq!(
        plans::structured(session.call("study_summary", &reversed)),
        reply
    );

    let series = session.root.join(second.as_str()).join("series.csv");
    fs::write(series, b"elapsed_s,name,value\n0,changed,0\n").unwrap();
    let error = session.call("study_summary", &arguments);
    assert!(error["result"].get("structuredContent").is_none());
    assert!(!plans::assert_tool_error(error).is_empty());

    let duplicates = json!({"run_ids": [&first, &first]}).to_string();
    plans::assert_tool_error(session.call("study_summary", &duplicates));

    // Two runs of the same study produce only one record per tool call.
    let digest = hydroflow_app::resolved_study_sha256(&study).unwrap();
    let page = plans::structured(session.call(
        "study_activity",
        &json!({"study_sha256":digest}).to_string(),
    ));
    let entries = page["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 3);
    for (entry, expected) in entries.iter().zip(["ok", "ok", "error"]) {
        assert_eq!(entry["tool"], "study_summary");
        assert_eq!(entry["outcome"], expected);
    }
}

#[test]
fn returns_a_reconstructible_reference_for_large_verified_summaries() {
    let mut session = Session::start("summary-reference");
    let (app, study) = fixture(&session.root);
    let mut ids = Vec::new();
    for _ in 0..24 {
        let id = app.launch(&study, LaunchPolicy::Fresh).unwrap();
        assert_eq!(
            app.wait(&id, Duration::from_secs(8)).unwrap().state,
            RunState::Completed
        );
        ids.push(id);
    }
    let arguments = json!({"run_ids": ids}).to_string();
    let receipt = plans::structured(session.call("study_summary", &arguments));
    assert!(receipt.get("content").is_none());
    assert!(
        receipt["retrieve"]
            .as_str()
            .unwrap()
            .contains("hydroflow --root PATH study-summary")
    );
    ids.sort_unstable();
    assert_eq!(receipt["run_ids"], json!(ids));
    let bytes = app
        .study_summary(&SummaryInput {
            run_ids: serde_json::from_value(receipt["run_ids"].clone()).unwrap(),
        })
        .unwrap()
        .to_bytes()
        .unwrap();
    assert_eq!(receipt["media_type"], "application/json");
    assert_eq!(receipt["size_bytes"], bytes.len());
    assert_eq!(receipt["sha256"], format!("{:x}", Sha256::digest(bytes)));
}

#[test]
fn validates_summary_inputs_without_a_plan_or_filesystem_path() {
    let mut session = Session::start("summary-input");
    let list = session.request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    plans::assert_response_size(&list);
    let tool = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "study_summary")
        .unwrap();
    assert_eq!(tool["inputSchema"]["required"], json!(["run_ids"]));
    assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    let ids = &tool["inputSchema"]["properties"]["run_ids"];
    assert_eq!(ids["minItems"], 1);
    assert_eq!(ids["maxItems"], 100);
    assert!(tool["outputSchema"]["properties"]["sha256"].is_object());
    let plan = plans::plan_args("study_summary", &json!({"run_ids":["missing-run"]}));
    plans::assert_tool_error(session.call("plan", &plan.to_string()));

    let over_limit = json!({"run_ids": (0..101).map(|id| format!("run-{id}")).collect::<Vec<_>>()});
    for args in [
        r#"{}"#,
        r#"{"run_ids":[]}"#,
        r#"{"run_ids":["run-id","run-id"]}"#,
        r#"{"run_ids":["../other-run"]}"#,
        r#"{"run_ids":["run-id"],"path":"/tmp"}"#,
        &over_limit.to_string(),
    ] {
        plans::assert_tool_error(session.call("study_summary", args));
    }
    let missing = session.call("study_summary", r#"{"run_ids":["missing-run"]}"#);
    assert!(plans::assert_tool_error(missing).contains("no run with ID missing-run"));
    fs::create_dir(session.root.join(".active").join("active-run")).unwrap();
    let active = session.call("study_summary", r#"{"run_ids":["active-run"]}"#);
    assert!(plans::assert_tool_error(active).contains("run is still active"));
}

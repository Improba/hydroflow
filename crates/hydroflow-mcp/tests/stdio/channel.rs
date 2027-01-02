//! Follow the documented example from validation to its results, as an assistant would.
use super::*;

const CHANNEL: &str = include_str!("../../../hydroflow-model/examples/channel.json");

#[test]
fn the_documented_example_runs_and_reads_with_the_scheme_of_new_studies() {
    let mut client = Session::start("channel");
    let mut study: Value = serde_json::from_str(CHANNEL).unwrap();
    assert_eq!(study["numerics"]["scheme"], json!({"kind": "staggered"}));

    let sheet =
        plans::structured(client.call("document", r#"{"document":"sheet","scheme":"staggered"}"#));
    assert_eq!(sheet["source"], "docs/science/models/staggered.md");
    let misplaced = client.call("document", r#"{"document":"limits","scheme":"staggered"}"#);
    assert!(plans::assert_tool_error(misplaced).contains("sheet only"));

    let valid = plans::structured(client.call("validate", &study.to_string()));
    let estimate = plans::structured(client.call("estimate", &study.to_string()));
    assert_eq!(estimate["cells"], 24);
    let started = plans::structured(client.planned("launch", &study));
    for reply in [&estimate, &started] {
        assert_eq!(
            reply["resolved_study_sha256"],
            valid["resolved_study_sha256"]
        );
    }

    let run = json!({"run_id": started["run_id"]}).to_string();
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    loop {
        let progress = plans::structured(client.call("monitor", &run));
        if progress["state"] == "completed" {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{progress}");
        thread::sleep(Duration::from_millis(10));
    }
    let result = plans::structured(client.call("inspect", &run));
    assert_eq!(result["quality"], "complete");
    // Nothing is said of this study but what holds for every staggered one.
    let told = json!([
        "Experimental scheme: maximum levels can be too high where a steep front reflects or meets \
         slow water. A finer grid does not help."
    ]);
    assert_eq!(result["manifest"]["warnings"], told);
    // 0.5 m²/s over three cells of 5 m during 60 s.
    let inflow = result["manifest"]["diagnostics"]["inflow_m3"]
        .as_f64()
        .unwrap();
    assert!((inflow - 450.0).abs() < 1e-9, "{inflow}");
    let summary = client.call(
        "study_summary",
        &json!({"run_ids": [started["run_id"]]}).to_string(),
    );
    let summary = plans::structured(summary);
    let summary: Value = serde_json::from_str(summary["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        summary["runs"][0]["assumptions"]["numerics"]["scheme"]["kind"],
        "staggered"
    );

    study["domain"]["grid"]["cell_height_m"] = json!(3);
    let refused = plans::assert_tool_error(client.call("validate", &study.to_string()));
    assert!(
        refused.contains("needs square cells, found 5 m by 3 m"),
        "{refused}"
    );
}

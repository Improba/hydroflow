use std::time::Instant;

use super::*;

const STUDY: &str = include_str!("../../../hydroflow-model/examples/dummy.json");
const CAMPAIGN: &str = r#"{"schema_version":1,"max_parallel":1,"runs":[{"id":"base","study":"base.json"},{"id":"repeat","study":"base.json"}]}"#;

#[test]
fn campaign_tools_preflight_the_bundle_and_return_fresh_runs() {
    let mut client = Session::start("campaign");
    let discovery = client.request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    plans::assert_response_size(&discovery);
    let tools = discovery["result"]["tools"].as_array().unwrap();
    let tool = |name| tools.iter().find(|entry| entry["name"] == name).unwrap();
    assert_eq!(
        tool("campaign_launch")["inputSchema"]["required"],
        json!(["plan_id", "arguments"])
    );
    assert_eq!(
        tool("campaign_result")["inputSchema"]["required"],
        json!(["campaign_id"])
    );
    let invalid_study = STUDY.replace("\"rows\": 3", "\"rows\": 3, \"r\\u006fws\": 3");
    let invalid = json!({"campaign":CAMPAIGN, "studies":{"base.json":invalid_study}});
    let reply = client.call(
        "plan",
        &plans::plan_args("campaign_launch", &invalid).to_string(),
    );
    assert_eq!(reply["result"]["isError"], true);
    assert!(
        reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("duplicate key")
    );
    assert!(!client.root.join(".campaigns").exists());
    assert_eq!(
        client.call("list", "{}")["result"]["structuredContent"]["runs"],
        json!([])
    );
    assert_eq!(
        client.call("campaign_result", r#"{"campaign_id":"absent"}"#)["result"]["isError"],
        true
    );

    let input = json!({"campaign":CAMPAIGN, "studies":{"base.json":STUDY}});
    let launched = client.planned("campaign_launch", &input);
    let id = launched["result"]["structuredContent"]["campaign_id"]
        .as_str()
        .unwrap();
    let args = json!({"campaign_id":id}).to_string();
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        let reply = client.call("campaign_result", &args);
        let report = &reply["result"]["structuredContent"];
        assert_eq!(report["campaign_id"], id);
        let rows = report["runs"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        if rows
            .iter()
            .all(|row| !matches!(row["state"].as_str(), Some("queued" | "running")))
        {
            assert_ne!(rows[0]["run_id"], rows[1]["run_id"]);
            for (row, id) in rows.iter().zip(["base", "repeat"]) {
                assert_eq!(row["id"], id);
                assert_eq!(row["state"], "completed", "{row}");
                assert_eq!(row["archive"], row["run_id"]);
                assert!(row["wall_time_s"].is_number());
                assert!(row["compute_cost_thread_s"].is_number());
            }
            break;
        }
        assert!(Instant::now() < deadline, "{report}");
        thread::sleep(Duration::from_millis(10));
    }
    drop(client.child.stdin.take());
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = client.child.try_wait().unwrap() {
            assert!(status.success(), "{status}");
            break;
        }
        assert!(Instant::now() < deadline, "MCP host stayed open after EOF");
        thread::sleep(Duration::from_millis(10));
    }
}

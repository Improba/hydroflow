use std::time::Instant;

use hydroflow_app::RunArchive;

use super::*;

const CAMPAIGNS: &str = "/api/v1/campaigns";
const CAMPAIGN: &str = r#"{
  "schema_version": 1,
  "max_parallel": 1,
  "runs": [
    {"id": "base", "study": "studies/base.json"},
    {"id": "second", "study": "studies/second.json"}
  ]
}
"#;

fn bundle(campaign: &str, second: &str) -> Value {
    json!({
        "campaign": campaign,
        "studies": {"studies/base.json": STUDY, "studies/second.json": second}
    })
}

#[test]
fn malformed_bundle_leaves_no_dispatched_runs_or_campaign_snapshot() {
    let root = TestRoot::new();
    let server = root.start();
    let valid = bundle(CAMPAIGN, STUDY);
    let mut missing = valid.clone();
    missing["studies"]
        .as_object_mut()
        .unwrap()
        .remove("studies/second.json");
    let mut extra = valid.clone();
    extra["studies"]["studies/unreferenced.json"] = json!(STUDY);
    for (input, message) in [
        (bundle(CAMPAIGN, "{}"), "second"),
        (
            bundle(CAMPAIGN, &STUDY.replace("\"rows\": 3", "\"rows\": 3.0")),
            "rows",
        ),
        (
            bundle(
                &CAMPAIGN.replace("\"max_parallel\": 1", "\"max_parallel\": 5"),
                STUDY,
            ),
            "max_parallel",
        ),
        (
            bundle(
                &CAMPAIGN.replace(
                    "\"max_parallel\": 1",
                    "\"max_parallel\": 1, \"max_parallel\": 1",
                ),
                STUDY,
            ),
            "duplicate key",
        ),
        (
            bundle(
                &CAMPAIGN.replace("studies/base.json", "../base.json"),
                STUDY,
            ),
            "runs",
        ),
        (
            bundle(&CAMPAIGN.replace("studies/base.json", "/etc/passwd"), STUDY),
            "runs",
        ),
        (missing, "Missing study"),
        (extra, "Unreferenced study"),
    ] {
        let error = server.post(CAMPAIGNS, &input.to_string()).json(400);
        assert!(
            error["message"].as_str().unwrap().contains(message),
            "{error}"
        );
    }
    let duplicated_key = valid.to_string().replace(
        r#""studies":{"studies/base.json":"#,
        r#""studies":{"studies/base.json":"{}", "studies/base.json":"#,
    );
    assert!(
        server.post(CAMPAIGNS, &duplicated_key).json(400)["message"]
            .as_str()
            .unwrap()
            .contains("duplicate key")
    );
    let oversized = bundle(CAMPAIGN, &" ".repeat(2 * 1024 * 1024));
    server
        .post(CAMPAIGNS, &oversized.to_string())
        .assert_status(413);
    assert_eq!(server.post(LIST, "{}").json(200)["runs"], json!([]));
    assert!(!root.0.join(".campaigns").exists());
}

#[test]
fn launches_and_reads_campaign_results_across_server_restarts() {
    let root = TestRoot::new();
    let server = root.start();
    let second = STUDY.replace("120.0", "121.0");
    let launched = server
        .post(CAMPAIGNS, &bundle(CAMPAIGN, &second).to_string())
        .json(202);
    assert_keys(&launched, &["campaign_id"]);
    let id = launched["campaign_id"].as_str().unwrap();
    let path = format!("{CAMPAIGNS}/{id}");
    let deadline = Instant::now() + TIMEOUT;
    let report = loop {
        let report = server.get(&path).json(200);
        let running = report["runs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| matches!(row["state"].as_str(), Some("queued" | "running")));
        if !running {
            break report;
        }
        assert!(Instant::now() < deadline, "{report}");
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(report["campaign_id"], id);
    assert_eq!(report["max_parallel"], 1);
    let rows = report["runs"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0]["run_id"], rows[1]["run_id"]);
    let snapshot = root.0.join(".campaigns").join(id);
    assert_eq!(
        fs::read_to_string(snapshot.join("campaign.json")).unwrap(),
        CAMPAIGN
    );
    for ((id, source), row) in [("base", STUDY), ("second", second.as_str())]
        .into_iter()
        .zip(rows)
    {
        assert_eq!(row["id"], id);
        assert_eq!(row["state"], "completed");
        assert_eq!(row["archive"], row["run_id"]);
        assert_eq!(row["error"], Value::Null);
        let archive = RunArchive::open(&root.0.join(row["archive"].as_str().unwrap())).unwrap();
        let time = row["wall_time_s"].as_f64().unwrap();
        assert_eq!(
            row["compute_cost_thread_s"],
            time * f64::from(archive.manifest().resources.cpu_threads.get())
        );
        assert_eq!(
            fs::read_to_string(snapshot.join("studies").join(id).join("source.json")).unwrap(),
            source
        );
    }
    server
        .get(&format!("{CAMPAIGNS}/unknown-campaign"))
        .assert_status(404);
    server
        .get(&format!("{CAMPAIGNS}/bad%2Fid"))
        .assert_status(400);
    drop(server);
    let restarted = root.start();
    assert_eq!(restarted.get(&path).json(200), report);
}

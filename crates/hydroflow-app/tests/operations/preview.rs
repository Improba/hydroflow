use super::*;
use hydroflow_app::{
    operations::launch_with_verified_digest, resolved_study_sha256, validate_study,
};
use sha2::{Digest, Sha256};

fn assert_pristine(root: &TestRoot) {
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
    assert_eq!(fs::read_dir(root.0.join(".active")).unwrap().count(), 0);
}

#[test]
fn launch_preview_discloses_changes_without_cell_arrays_or_run_writes() {
    let root = TestRoot::new();
    let app = root.app();
    let mut edited: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    edited["domain"]["terrain"]["elevation_m"][2] = json!(0.33);
    edited["domain"]["terrain_metadata"] =
        json!({"bed": {"kind": "assumption", "description": "No correction"}});
    edited["numerics"]["threads"] = json!(2);
    edited["numerics"]["max_runtime_ms"] = json!(5000);
    edited["numerics"]["manning"]["default"]["n"] = json!(0.04);
    edited["conditions"]["initial"]["qx_m2_s"][0] = json!(0.01);
    edited["conditions"]["boundaries"][3]["condition"] = json!({
        "kind": "hydraulic", "value": {"discharge": {"inflow_m2_s": {"constant": 0.1}}}
    });
    let bytes = serde_json::to_vec(&edited).unwrap();
    let plan = Operation::Launch
        .preview(&app, &bytes, Some(HYDRAULIC))
        .unwrap();
    assert_eq!(
        plan["resources"],
        json!({"requested_threads": 2, "runtime_limit_ms": 5000})
    );
    let assumptions = &plan["assumptions"];
    for field in [
        &assumptions["domain.terrain"]["elevation_m"],
        &assumptions["conditions.initial.depth_m"],
        &assumptions["conditions.initial.qx_m2_s"],
        &assumptions["conditions.initial.qy_m2_s"],
        &assumptions["numerics.manning.zone_ids"],
    ] {
        assert_eq!(field["count"], 6);
        assert_eq!(field["sha256"].as_str().unwrap().len(), 64);
        assert!(field.get("details").is_none());
    }
    let changes = &plan["changed_assumptions"]["changes"];
    assert_eq!(
        changes["numerics.manning.default.n"],
        json!({"before": 0.03, "after": 0.04})
    );
    assert_eq!(
        changes["domain.terrain_metadata.bed"]["after"]["description"],
        "No correction"
    );
    for path in [
        "conditions.boundaries",
        "conditions.initial.qx_m2_s",
        "domain.terrain",
    ] {
        assert_ne!(changes[path]["before"], changes[path]["after"]);
    }
    assert!(changes.get("domain.grid").is_none());
    assert_eq!(
        plan["estimate"],
        Operation::Estimate
            .invoke(&app, &bytes, LaunchPolicy::Fresh)
            .unwrap()
    );
    assert!(
        Operation::Launch.preview(&app, &bytes, None).unwrap()["changed_assumptions"].is_null()
    );
    let original = resolved_study_sha256(&validate_study(HYDRAULIC).unwrap()).unwrap();
    assert!(launch_with_verified_digest(&app, &bytes, &original, LaunchPolicy::Reuse).is_err());
    assert!(
        Operation::Launch
            .preview(&app, &bytes, Some(b"{}"))
            .is_err()
    );
    assert!(
        Operation::Launch
            .preview(&app, br#"{"x": 0, "x": 1}"#, None)
            .is_err()
    );
    assert!(Operation::Validate.preview(&app, &bytes, None).is_err());
    assert_pristine(&root);
}

#[test]
fn maximum_campaign_preview_covers_every_run_without_snapshot_or_admission() {
    let root = TestRoot::new();
    let app = root.app();
    let mut baseline: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    baseline["numerics"]["manning"]["default"]["source"] = json!("citation".repeat(10_000));
    baseline["domain"]["terrain_metadata"] =
        json!({"bed": {"kind": "assumption", "description": "🌊".repeat(160)}});
    let entries: Vec<_> = (0..32)
        .map(|i| {
            json!({
                "id": format!("entry-{i:058}"),
                "study": if i==0 {"a.json"} else {"b.json"}
            })
        })
        .collect();
    let campaign = json!({"schema_version": 1, "max_parallel": 4, "runs": entries}).to_string();
    let bytes = serde_json::to_vec(&json!({
        "campaign": campaign, "studies": {"a.json": baseline.to_string(), "b.json": DUMMY}
    }))
    .unwrap();
    let plan = Operation::CampaignLaunch
        .preview(&app, &bytes, None)
        .unwrap();
    assert_eq!(
        plan["source"]["campaign_sha256"],
        format!("{:x}", Sha256::digest(&campaign))
    );
    assert_eq!(
        plan["resources"],
        json!({"solver_runs": 32, "max_parallel": 4})
    );
    assert_eq!(
        plan["changed_assumptions"]["model"],
        json!((2..=32).collect::<Vec<_>>())
    );
    let runs = plan["source"]["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 32);
    assert_eq!(runs[31]["id"], entries[31]["id"]);
    assert_eq!(runs[31]["estimate"]["cells"], 12);
    assert_eq!(runs[31]["resources"]["requested_threads"], 1);
    let response =
        json!({"structuredContent": plan, "content": [{"type": "text", "text": plan.to_string()}]});
    assert!(serde_json::to_vec(&response).unwrap().len() < 126 * 1024);
    assert!(
        Operation::CampaignLaunch
            .preview(&app, &bytes, Some(HYDRAULIC))
            .is_err()
    );
    assert_pristine(&root);
}

#[test]
fn campaign_preview_gives_each_warning_once_with_its_runs() {
    let root = TestRoot::new();
    let channel = include_str!("../../../hydroflow-model/examples/channel.json");
    let entries = ["lake", "channel", "channel"]
        .iter()
        .enumerate()
        .map(|(i, name)| json!({"id": format!("run-{i}"), "study": format!("{name}.json")}));
    let entries: Vec<_> = entries.collect();
    let bytes = serde_json::to_vec(&json!({
        "campaign": json!({"schema_version": 1, "max_parallel": 1, "runs": entries}).to_string(),
        "studies": {"lake.json": std::str::from_utf8(HYDRAULIC).unwrap(), "channel.json": channel},
    }))
    .unwrap();
    let plan = Operation::CampaignLaunch
        .preview(&root.app(), &bytes, None)
        .unwrap();
    let warnings = plan["assumptions"]["warnings"].as_array().unwrap();
    let about = |words: &str| -> Vec<_> {
        let named = |warning: &&Value| warning["text"].as_str().unwrap().contains(words);
        let found = warnings.iter().filter(named);
        found.map(|warning| &warning["runs"]).collect()
    };
    assert_eq!(about("maximum levels can be too high"), [&json!([2, 3])]);
    assert_eq!(about("No maximum maps"), [&json!([1])]);
}

#[test]
fn series_preview_verifies_the_archive_without_staging_an_export() {
    let root = TestRoot::new();
    let app = root.app();
    let id = app
        .launch(&validate_study(HYDRAULIC).unwrap(), LaunchPolicy::Fresh)
        .unwrap();
    app.wait(&id, Duration::from_secs(10)).unwrap();
    let input = serde_json::to_vec(&json!({"run_id": id})).unwrap();
    let plan = Operation::ExportSeries.preview(&app, &input, None).unwrap();
    assert_eq!(plan["source"]["quality"], "complete");
    assert_eq!(plan["resources"]["stored_frames"], 3);
    assert!(Operation::Resume.preview(&app, &input, None).is_err());
    assert!(Operation::Cancel.preview(&app, &input, None).is_err());
    fs::write(root.0.join(id.as_str()).join("series.csv"), b"broken").unwrap();
    assert!(Operation::ExportSeries.preview(&app, &input, None).is_err());
    assert!(!root.0.join(".exports").exists());
}

#[test]
fn cancel_preview_leaves_an_orphan_for_explicit_recovery() {
    let root = TestRoot::new();
    let app = root.app();
    let mut manifest: Value = serde_json::from_str(include_str!(
        "../../../hydroflow-model/examples/manifest.json"
    ))
    .unwrap();
    manifest["state"] = json!("running");
    manifest["timestamps"]
        .as_object_mut()
        .unwrap()
        .remove("finished_at");
    manifest.as_object_mut().unwrap().remove("exit_code");
    manifest["artefacts"] = json!([]);
    manifest["resources"]["field_bytes"] = json!(0);
    manifest["resolved_study_sha256"] =
        json!(resolved_study_sha256(&validate_study(DUMMY.as_bytes()).unwrap()).unwrap());
    let live = root.0.join(".active/dummy-run-01");
    fs::create_dir(&live).unwrap();
    fs::write(live.join("manifest.json"), manifest.to_string()).unwrap();
    fs::write(live.join("study.json"), DUMMY).unwrap();
    fs::write(live.join("lease"), []).unwrap();
    fs::write(live.join("events.jsonl"), []).unwrap();
    let target = br#"{"run_id": "dummy-run-01"}"#;
    let lease = fs::File::open(live.join("lease")).unwrap();
    lease.lock_shared().unwrap();
    let plan = Operation::Cancel.preview(&app, target, None).unwrap();
    assert_eq!(plan["source"]["state"], "running");
    // A concurrent test can fork a worker while this descriptor is open.
    // On Linux the duplicate keeps the same lock alive until exec. Exercise
    // that overlap deterministically and release the simulated owner first.
    #[cfg(target_os = "linux")]
    let _inherited = lease.try_clone().unwrap();
    lease.unlock().unwrap();
    drop(lease);
    assert!(matches!(
        Operation::Cancel.preview(&app, target, None),
        Err(Error::Conflict(_))
    ));
    assert!(Operation::ExportSeries.preview(&app, target, None).is_err());
    assert!(!live.join("cancel").exists());
    assert!(!root.0.join("dummy-run-01").exists());
    assert!(live.exists());
}

use super::*;

mod large;

const LAKE: &str = include_str!("../../../hydroflow-model/examples/hydraulic.json");

#[test]
fn missing_cuda_companion_is_rejected_without_queuing_a_run() {
    let workspace = Workspace::new();
    fs::write(workspace.0.join("lake.json"), LAKE).unwrap();
    let rejected = workspace
        .isolated_cli()
        .args([
            "--root",
            "run records",
            "run",
            "lake.json",
            "--target",
            "cuda",
        ])
        .output()
        .unwrap();
    diagnostic(&rejected, 1, "CUDA runner is not installed");
    assert!(stderr(&rejected).contains("hydroflow-cuda-runner"));
    assert_eq!(output_json(&workspace.in_root(&["list"]), 0), json!([]));
}

#[test]
fn discovery_needs_no_run_root_or_access_to_an_arbitrary_path() {
    let workspace = Workspace::new();
    let result = output_json(&workspace.execute(&["models"]), 0);
    assert_eq!(result["models"][1]["model"], "swe_2d");
    assert_eq!(
        result["models"][1]["documents"],
        json!(["sheet", "limits", "matrix", "report"])
    );
    for name in [
        &["sheet"][..],
        &["sheet", "staggered"],
        &["limits"],
        &["matrix"],
        &["report"],
    ] {
        let doc = output_json(&workspace.execute(&[&["document"], name].concat()), 0);
        let source = doc["source"].as_str().unwrap();
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(source);
        assert_eq!(fs::read_to_string(file).unwrap(), doc["content"]);
        assert_eq!(source.ends_with("staggered.md"), name.len() == 2);
    }
    for wrong in [["sheet", "unknown"], ["limits", "staggered"]] {
        diagnostic(
            &workspace.execute(&[&["document"], &wrong[..]].concat()),
            2,
            "Usage",
        );
    }
    diagnostic(&workspace.execute(&["document", "../unknown"]), 2, "Usage");
    assert!(!workspace.0.join("run records").exists());
}

#[test]
fn launch_and_resume_use_the_hydraulic_label_and_preserve_the_parent() {
    let workspace = Workspace::new();
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    study["conditions"]["duration_s"] = json!(20_000);
    study["outputs"]["every_steps"] = json!(20_000);
    study["numerics"]["max_runtime_ms"] = json!(1);
    fs::write(workspace.0.join("lake.json"), study.to_string()).unwrap();

    let launched = workspace.in_root(&["run", "lake.json"]);
    let parent = output_json(&launched, 130);
    assert!(stderr(&launched).contains("research"));
    let id = run_id(&parent);
    let resumed = workspace.in_root(&["resume", id]);
    let child = output_json(&resumed, 130);
    assert!(stderr(&resumed).contains("research"));
    assert_eq!(child["model"], "swe_2d");
    assert_eq!(child["resumed_from"], id);
    assert_ne!(run_id(&child), id);
    let steps = |run: &Value| run["diagnostics"]["step_count"].as_u64().unwrap();
    assert!(steps(&child) > steps(&parent));
    assert_eq!(output_json(&workspace.in_root(&["inspect", id]), 0), parent);
    let dummy = output_json(&workspace.in_root(&["run", "dummy.json"]), 0);
    assert_exit(&workspace.in_root(&["resume", run_id(&dummy)]), 5);
    assert_exit(&workspace.in_root(&["compare", id, run_id(&dummy)]), 5);
}

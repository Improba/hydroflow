use hydroflow_app::{Application, model::manifest::RunId, summary::SummaryInput};

use super::*;

#[test]
fn prints_exact_summary_bytes_in_any_run_order() {
    let workspace = Workspace::new();
    let first = output_json(&workspace.in_root(&["run", "dummy.json"]), 0);
    let second = output_json(&workspace.in_root(&["run", "dummy.json"]), 0);
    let first_id = run_id(&first);
    let second_id = run_id(&second);
    let output = workspace.in_root(&["study-summary", first_id, second_id]);
    let summary = output_json(&output, 0);
    assert!(output.stderr.is_empty());
    assert_eq!(summary["schema_version"], 1);
    let mut sorted = [first_id, second_id];
    sorted.sort_unstable();
    assert_eq!(summary["runs"][0]["run_id"], sorted[0]);
    assert_eq!(summary["runs"][1]["run_id"], sorted[1]);

    let app = Application::local(&workspace.0.join("run records")).unwrap();
    let expected = app
        .study_summary(&SummaryInput {
            run_ids: sorted.map(|id| RunId::new(id).unwrap()).into(),
        })
        .unwrap()
        .to_bytes()
        .unwrap();
    assert_eq!(output.stdout, expected);
    let replay = workspace.in_root(&["study-summary", second_id, first_id]);
    assert_exit(&replay, 0);
    assert_eq!(replay.stdout, expected);

    let events = workspace
        .0
        .join("run records")
        .join(second_id)
        .join("events.jsonl");
    fs::write(events, b"{}\n").unwrap();
    let altered = workspace.in_root(&["study-summary", first_id, second_id]);
    assert_exit(&altered, 1);
    assert!(altered.stdout.is_empty());
    assert!(!altered.stderr.is_empty());
}

#[test]
fn rejects_invalid_missing_and_active_runs_without_printing_a_summary() {
    let workspace = Workspace::new();
    for args in [
        &["study-summary"][..],
        &["study-summary", "../outside"],
        &["study-summary", "run-id", "run-id"],
    ] {
        diagnostic(&workspace.in_root(args), 2, "study-summary RUN_ID");
        assert!(!workspace.0.join("run records").exists());
    }

    diagnostic(
        &workspace.in_root(&["study-summary", "missing-run"]),
        4,
        "no run with ID missing-run",
    );
    fs::create_dir(workspace.0.join("run records/.active/active-run")).unwrap();
    diagnostic(
        &workspace.in_root(&["study-summary", "active-run"]),
        5,
        "run is still active",
    );
}

use super::*;
use hydroflow_app::operations::Operation;

#[test]
fn resume_preview_verifies_the_checkpoint_and_creates_no_child() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let run = TestRun::launch(&app, &wet_bed(Some(1)));
    let parent = run.wait(RunState::Interrupted);
    let input = serde_json::to_vec(&json!({"run_id":run.id})).unwrap();
    let plan = Operation::Resume.preview(&app, &input, None).unwrap();
    assert_eq!(
        plan["source"]["checkpoint"],
        json!(artefact(&parent, CHECKPOINT))
    );
    assert_eq!(plan["source"]["quality"], "partial");
    assert_eq!(plan["resources"]["runtime_limit_ms"], 1);
    assert_eq!(plan["changed_assumptions"], json!({}));
    assert_eq!(app.list().unwrap().runs.len(), 1);
    fs::write(parent.path().join(CHECKPOINT), b"corrupt").unwrap();
    assert!(Operation::Resume.preview(&app, &input, None).is_err());
}

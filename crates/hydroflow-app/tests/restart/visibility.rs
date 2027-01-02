use super::*;
use hydroflow_app::{
    Error, SYNTHETIC_LABEL, model_label,
    operations::{Operation, list_response},
};
use hydroflow_model::study::Model;

#[test]
fn shared_operations_list_both_models_and_resume_verified_runs() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let dummy = validate_study(include_bytes!(
        "../../../hydroflow-model/examples/dummy.json"
    ))
    .unwrap();
    let d = TestRun::launch(&app, &dummy);
    d.wait(RunState::Completed);
    let study = wet_bed(Some(1));
    let h = TestRun::launch(&app, &study);
    let bytes = serde_json::to_vec(&json!({"run_id": h.id})).unwrap();
    let archive = h.wait(RunState::Interrupted);
    assert_eq!(archive.manifest().model, Model::Swe2d);
    let all = app.list().unwrap();
    assert_eq!(all.runs.len(), 2);
    let indexed = list_response(&all, b"{}").unwrap();
    assert_eq!(
        indexed["label"],
        "Run summaries. See each run's model for its interpretation."
    );
    let runs = indexed["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    for (id, model) in [(&d.id, Model::Dummy), (&h.id, Model::Swe2d)] {
        assert!(
            runs.iter()
                .any(|run| run["run_id"] == json!(id) && run["model"] == json!(model))
        );
    }

    let invoke = |op: Operation, input: &[u8]| op.invoke(&app, input, LaunchPolicy::Fresh);
    assert_eq!(invoke(Operation::List, b"{}").unwrap(), indexed);
    let listed = invoke(Operation::List, br#"{"state":"completed"}"#).unwrap();
    assert_eq!(listed["label"], SYNTHETIC_LABEL);
    let label = model_label(Model::Swe2d);
    let listed = invoke(Operation::List, br#"{"state":"interrupted"}"#).unwrap();
    assert_eq!(listed["label"], label);
    for op in [Operation::Inspect, Operation::Monitor] {
        assert_eq!(invoke(op, &bytes).unwrap()["label"], label);
    }
    assert!(matches!(
        invoke(Operation::Cancel, &bytes),
        Err(Error::Conflict(_))
    ));
    let comparison =
        serde_json::to_vec(&json!({"left_run_id": d.id,"right_run_id": h.id})).unwrap();
    let error = invoke(Operation::Compare, &comparison).unwrap_err();
    assert!(matches!(error, Error::Invalid(_)));
    assert!(error.to_string().contains("same model"));

    let parent_manifest = fs::read(archive.path().join(MANIFEST)).unwrap();
    let resumed = invoke(Operation::Resume, &bytes).unwrap();
    let resumed_run = TestRun {
        app: &app,
        id: RunId::new(resumed["run_id"].as_str().unwrap()).unwrap(),
    };
    assert_eq!(resumed["label"], label);
    assert_eq!(
        resumed["resolved_study_sha256"],
        archive.manifest().resolved_study_sha256.as_str()
    );
    assert_ne!(resumed_run.id, h.id);
    let continuation = resumed_run.wait(RunState::Interrupted);
    assert_eq!(continuation.manifest().resumed_from.as_ref(), Some(&h.id));
    assert_eq!(
        fs::read(archive.path().join(MANIFEST)).unwrap(),
        parent_manifest
    );

    // An older manifest without a model is valid only for a dummy study.
    let file = archive.path().join(MANIFEST);
    let mut record: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let obj = record.as_object_mut().unwrap();
    obj.remove("model");
    obj.remove("diagnostics");
    fs::write(file, serde_json::to_vec(&record).unwrap()).unwrap();
    assert!(app.archive(&h.id).is_err());
    for op in [Operation::Inspect, Operation::Monitor, Operation::Resume] {
        assert!(matches!(invoke(op, &bytes), Err(Error::Storage(_))));
    }
}

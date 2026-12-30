use super::*;
use hydroflow_app::operations::{Operation, list_response};
use hydroflow_model::study::Model;

#[test]
fn shared_roots_never_present_hydraulic_runs_as_synthetic() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let synthetic = app.synthetic_only();
    let dummy = validate_study(include_bytes!(
        "../../../hydroflow-model/examples/dummy.json"
    ))
    .unwrap();
    let d = TestRun::launch(&app, &dummy);
    d.wait(RunState::Completed);
    let study = wet_bed(Some(1));
    let h = TestRun::launch(&app, &study);
    let bytes = serde_json::to_vec(&json!({"run_id": h.id})).unwrap();
    assert!(synthetic.inspect(&h.id).is_err());
    let archive = h.wait(RunState::Interrupted);
    assert_eq!(archive.manifest().model, Model::Swe2d);
    assert!(synthetic.launch(&study, LaunchPolicy::Fresh).is_err());
    assert!(synthetic.inspect(&h.id).is_err());
    assert!(synthetic.archive(&h.id).is_err());
    assert!(synthetic.events(&h.id).is_err());
    assert!(synthetic.resume(&h.id).is_err());
    assert!(synthetic.compare(&h.id, &h.id).is_err());
    assert!(synthetic.inspect(&d.id).is_ok());
    let all = app.list().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(synthetic.list().unwrap().len(), 1);
    let indexed = list_response(&all, b"{}").unwrap();
    assert_eq!(indexed["runs"].as_array().unwrap().len(), 1);
    assert_eq!(indexed["runs"][0]["run_id"], json!(d.id));
    let invoke = |op: Operation, input: &[u8]| op.invoke(&app, input, LaunchPolicy::Fresh);
    assert_eq!(invoke(Operation::List, b"{}").unwrap(), indexed);
    for op in [Operation::Inspect, Operation::Monitor, Operation::Cancel] {
        assert!(matches!(
            invoke(op, &bytes),
            Err(hydroflow_app::Error::NotFound(_))
        ));
    }
    let comparison =
        serde_json::to_vec(&json!({"left_run_id": h.id,"right_run_id": h.id})).unwrap();
    assert!(matches!(
        invoke(Operation::Compare, &comparison),
        Err(hydroflow_app::Error::NotFound(_))
    ));

    // An older manifest without a model is valid only for a dummy study.
    let file = archive.path().join(MANIFEST);
    let mut record: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let obj = record.as_object_mut().unwrap();
    obj.remove("model");
    obj.remove("diagnostics");
    fs::write(file, serde_json::to_vec(&record).unwrap()).unwrap();
    assert!(app.archive(&h.id).is_err());
}

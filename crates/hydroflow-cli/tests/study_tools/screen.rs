//! What a user reads on standard error about a study, before and after its run.

use super::*;

const LAKE: &str = include_str!("../../../hydroflow-model/examples/hydraulic.json");

const OMITTED: [&str; 3] = [
    "numerics.manning is absent",
    "numerics.scheme is absent",
    "outputs.hazard is absent",
];

#[test]
fn what_a_study_leaves_out_is_said_before_its_run_and_kept_with_it() {
    let workspace = Workspace::new();
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.05]});
    study["numerics"]["scheme"] = json!({"kind": "first_order"});
    fs::write(workspace.0.join("full.json"), study.to_string()).unwrap();
    study["numerics"].as_object_mut().unwrap().remove("manning");
    study["numerics"].as_object_mut().unwrap().remove("scheme");
    study["outputs"].as_object_mut().unwrap().remove("hazard");
    fs::write(workspace.0.join("bare.json"), study.to_string()).unwrap();

    for (file, told) in [("full.json", false), ("bare.json", true)] {
        let valid = workspace.execute(&["validate", file]);
        let estimate = workspace.execute(&["estimate", file]);
        let run = workspace.in_root(&["run", file]);
        for done in [&valid, &estimate, &run] {
            output_json(done, 0);
            for part in OMITTED {
                assert_eq!(stderr(done).contains(part), told, "{done:?}");
            }
        }
        assert!(stderr(&valid).starts_with(&format!("{file}: the study is valid.\n")));
        // The two that change the calculation stay with its record.
        let warnings = output_json(&run, 0)["warnings"].clone();
        let kept: Vec<_> = (warnings.as_array().unwrap().iter())
            .map(|warning| warning.as_str().unwrap())
            .collect();
        assert_eq!(kept.len(), if told { 2 } else { 0 }, "{kept:?}");
        for (warning, part) in kept.iter().zip(OMITTED) {
            assert!(warning.contains(part), "{warning}");
            assert!(stderr(&run).contains(&format!("\nwarning: {warning}\n")));
        }
    }
}

#[test]
fn a_run_states_its_choices_before_it_starts() {
    let workspace = Workspace::new();
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.05, 0.5]});
    let run = |study: &Value| {
        fs::write(workspace.0.join("study.json"), study.to_string()).unwrap();
        let done = workspace.in_root(&["run", "study.json"]);
        output_json(&done, 0);
        let (before, _) = stderr(&done).split_once("run_id=").unwrap();
        before.to_owned()
    };
    let before = run(&study);
    assert_eq!(
        before.lines().skip(1).collect::<Vec<_>>(),
        [
            "friction: Manning",
            "maximum maps: asked for",
            "estimate: rests on the initial water alone"
        ]
    );

    // A dry domain that its sides feed: the initial water says nothing of the work.
    study["conditions"]["initial"]["depth_m"] = json!([0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    study["conditions"]["boundaries"][3] = json!(
        {"edge": "west", "start_index": 0, "end_index_exclusive": 2, "condition":
            {"kind": "hydraulic", "value": {"river_inflow": {"discharge_m3_s": {"constant": 1.0}}}}}
    );
    let before = run(&study);
    assert!(before.contains("mean nothing here"), "{before}");
    let estimate = workspace.execute(&["estimate", "study.json"]);
    assert!(stderr(&estimate).contains("mean nothing here"));
}

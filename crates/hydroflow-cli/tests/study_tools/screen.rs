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
            // Said before the run, so not again at its end.
            assert_eq!(
                stderr(&run)
                    .matches(&format!("warning: {warning}\n"))
                    .count(),
                1
            );
        }
    }
}

#[test]
fn a_run_says_its_scheme_first_and_when_its_estimate_means_nothing() {
    let workspace = Workspace::new();
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.05]});
    study["numerics"]["scheme"] = json!({"kind": "second_order"});
    let before = |study: &Value| {
        fs::write(workspace.0.join("study.json"), study.to_string()).unwrap();
        let done = workspace.in_root(&["run", "study.json"]);
        output_json(&done, 0);
        let (before, _) = stderr(&done).split_once("run_id=").unwrap();
        before.to_owned()
    };
    assert_eq!(before(&study), "scheme: second_order\n");

    // A dry domain that its sides may feed: the initial water says nothing of the work.
    study["conditions"]["initial"]["depth_m"] = json!([0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    study["conditions"]["boundaries"][3]["condition"] = json!(
        {"kind": "hydraulic", "value": {"river_inflow": {"discharge_m3_s": {"constant": 1.0}}}}
    );
    assert!(before(&study).contains("are unknown"));
    let estimate = workspace.execute(&["estimate", "study.json"]);
    assert!(stderr(&estimate).contains("are unknown"));
    let told = output_json(&estimate, 0);
    let frames = told["frames"].as_u64().unwrap();
    assert_eq!(told["steps"], json!({"low": frames - 1, "high": 1_000_000}));
    assert!(told["assumptions"].to_string().contains("are unknown"));

    // A film below the dry depth has a speed, which must not raise the least number of steps.
    study["conditions"]["initial"]["depth_m"] = json!([1e-6, 1e-6, 1e-6, 1e-6, 1e-6, 1e-6]);
    study["conditions"]["duration_s"] = json!(10_000);
    study["outputs"]["every_steps"] = json!(10_000);
    fs::write(workspace.0.join("study.json"), study.to_string()).unwrap();
    let film = output_json(&workspace.execute(&["estimate", "study.json"]), 0);
    assert_eq!(film["steps"], json!({"low": 1, "high": 1_000_000}));
    assert_eq!(film["reference_steps"], 1);
}

/// A full or closed standard error changes neither the work, nor the status, nor the result.
#[cfg(target_os = "linux")]
#[test]
fn nothing_depends_on_standard_error() {
    let workspace = Workspace::new();
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.05]});
    fs::write(workspace.0.join("lake.json"), study.to_string()).unwrap();
    let id = output_json(&workspace.in_root(&["run", "lake.json"]), 0);
    let id = run_id(&id);
    let place = place::place(&study, 0);
    let [easting, northing] = ["easting_m", "northing_m"].map(|axis| place[axis].to_string());
    for args in [
        &["validate", "lake.json"][..],
        &["estimate", "lake.json"],
        &["--root", "run records", "run", "lake.json"],
        &["--root", "run records", "at", id, &easting, &northing],
    ] {
        let usual = output_json(&workspace.execute(args), 0);
        let full = fs::File::options().write(true).open("/dev/full").unwrap();
        let (reader, closed) = std::io::pipe().unwrap();
        drop(reader);
        for target in [Stdio::from(full), Stdio::from(closed)] {
            let done = workspace.cli().args(args).stderr(target).output().unwrap();
            let told = output_json(&done, 0);
            if args.contains(&"run") {
                assert_eq!(told["artefacts"], usual["artefacts"]);
            } else {
                assert_eq!(told, usual, "{args:?}");
            }
        }
    }
}

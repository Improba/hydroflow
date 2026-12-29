use super::*;

fn square(stop: Value) -> Value {
    let mut study = wet_study(stop);
    study["h"] = json!(vec![1.0; 4]);
    study["qx"] = json!(vec![0.0; 4]);
    study["qy"] = json!(vec![0.0; 4]);
    study["boundaries"] = json!({
        "west": "wall", "east": "wall", "south": "wall", "north": "wall"
    });
    study
}

#[test]
fn prescribed_inflow_hits_each_knot_and_matches_the_volume_change() {
    let workspace = Workspace::new();
    let mut study = square(json!({"time": 0.03}));
    study["boundaries"]["west"] = json!({"discharge": {
        "inflow_m2_s": {"series": {
            "interpolation": "hold",
            "samples": [
                {"time_s": 0.0, "value": 0.25},
                {"time_s": 0.01, "value": 0.5},
                {"time_s": 0.02, "value": 0.125}
            ]
        }}
    }});
    write_study(&workspace, &study);
    let summary = output_json(&verify(&workspace), 0);
    assert_eq!(summary["steps"], 3);
    let balance = &summary["boundary_balance"];
    let inflow = balance["inflow_m3"].as_f64().unwrap();
    let expected = 2.0 * 0.01 * (0.25 + 0.5 + 0.125);
    assert!((inflow - expected).abs() <= 4.0 * f64::EPSILON * expected);
    assert_eq!(balance["outflow_m3"], 0.0);
    assert_eq!(balance["backflow_m3"], 0.0);
    assert_eq!(balance.get("first_backflow_s"), Some(&Value::Null));
    assert_eq!(
        balance.get("first_approximate_outflow_s"),
        Some(&Value::Null)
    );
    let bytes = fs::read(workspace.0.join("trace output/trace.bin")).unwrap();
    let mut trace = bytes.as_slice();
    let mut volume = 0.0;
    for (index, time) in [0.0, 0.01, 0.02, 0.03].into_iter().enumerate() {
        assert_eq!(u64::from_le_bytes(read_word(&mut trace)), index as u64);
        assert_eq!(f64::from_le_bytes(read_word(&mut trace)), time);
        let fields: [f64; 12] = std::array::from_fn(|_| f64::from_le_bytes(read_word(&mut trace)));
        volume = fields[..4].iter().sum();
    }
    assert!(trace.is_empty());
    assert!((volume - 4.0 - inflow).abs() <= 8.0 * f64::EPSILON);
}

#[test]
fn free_outlets_report_approximation_and_return_flow_separately() {
    let workspace = Workspace::new();
    let mut study = square(json!({"time":0.01}));
    study["boundaries"]["south"] = json!("outflow");
    study["boundaries"]["north"] = json!("outflow");
    study["qy"] = json!(vec![0.5; 4]);
    write_study(&workspace, &study);
    let report = output_json(&verify(&workspace), 0);
    assert_eq!(
        report["boundary_balance"],
        json!({
            "inflow_m3": 0.01, "outflow_m3": 0.01, "backflow_m3": 0.01,
            "first_approximate_outflow_s": 0.0, "first_backflow_s": 0.0
        })
    );
}

#[test]
fn incompatible_stage_after_a_knot_does_not_publish_a_partial_run() {
    let workspace = Workspace::new();
    let mut study = square(json!({"time": 0.02}));
    study["boundaries"]["east"] = json!({"level": {
        "stage_m": {"series": {
            "interpolation": "hold",
            "samples": [{"time_s": 0.0, "value": 1.0}, {"time_s": 0.01, "value": -1.0}]
        }}
    }});
    write_study(&workspace, &study);
    diagnostic(&verify(&workspace), 1, "0.01");
    assert!(!workspace.0.join("trace output").exists());
}

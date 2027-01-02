mod boundaries;

use std::io::{Cursor, Read};

use super::*;

fn wet_study(stop: Value) -> Value {
    json!({
        "schema_version": 1,
        "nx": 2,
        "ny": 2,
        "dx": 1.0,
        "dy": 1.0,
        "gravity": 9.81,
        "cfl": 0.9,
        "dry_depth": 1e-6,
        "bed": [0.0, 0.0, 0.0, 0.0],
        "h": [1.0000000000000002, 1.25, 1.5, 1.75],
        "qx": [0.01, -0.02, 0.03, -0.04],
        "qy": [-0.05, 0.06, -0.07, 0.08],
        "stop": stop,
    })
}

fn write_study(workspace: &Workspace, study: &Value) {
    fs::write(workspace.0.join("wet.json"), study.to_string()).unwrap();
}

fn verify(workspace: &Workspace) -> Output {
    workspace.execute(&["verify-2d", "wet.json", "trace output"])
}

fn read_word(bytes: &mut impl Read) -> [u8; 8] {
    let mut word = [0; 8];
    bytes.read_exact(&mut word).unwrap();
    word
}

#[test]
fn trace_contains_initial_and_every_accepted_state_in_wire_order() {
    let workspace = Workspace::new();
    let study = wet_study(json!({"steps": 3}));
    write_study(&workspace, &study);

    let result = verify(&workspace);
    let summary = output_json(&result, 0);
    assert!(result.stderr.is_empty());
    assert_eq!(summary.as_object().unwrap().len(), 2);
    assert_eq!(summary["steps"], 3);

    let output = workspace.0.join("trace output");
    assert_eq!(fs::read_dir(&output).unwrap().count(), 1);
    let trace = fs::read(output.join("trace.bin")).unwrap();
    let mut reader = Cursor::new(trace.as_slice());
    let mut previous_time = 0.0;
    let mut state = [0.0; 12];
    let initial: Vec<_> = ["h", "qx", "qy"]
        .into_iter()
        .flat_map(|key| study[key].as_array().unwrap())
        .map(|value| value.as_f64().unwrap())
        .collect();
    for expected_index in 0..=3 {
        let index = u64::from_le_bytes(read_word(&mut reader));
        let elapsed = f64::from_le_bytes(read_word(&mut reader));
        assert_eq!(index, expected_index);
        assert!(elapsed.is_finite());
        state.fill_with(|| f64::from_le_bytes(read_word(&mut reader)));
        assert!(state.iter().all(|value| value.is_finite()));
        if index == 0 {
            assert_eq!(elapsed.to_bits(), 0);
            assert_eq!(state.as_slice(), initial.as_slice());
        } else {
            assert!(elapsed > previous_time);
            assert_ne!(state.as_slice(), initial.as_slice());
        }
        previous_time = elapsed;
    }
    assert_eq!(reader.position() as usize, trace.len());
    assert_eq!(summary["elapsed_s"].as_f64().unwrap(), previous_time);
    assert!(!workspace.0.join("run records").exists());
}

#[test]
fn time_stop_includes_the_shortened_step_and_exact_end_time() {
    let workspace = Workspace::new();
    let end = 0.1;
    let mut study = wet_study(json!({"time": end}));
    study["h"] = json!([1.0, 1.0, 1.0, 1.0]);
    study["qx"] = json!([0.0, 0.0, 0.0, 0.0]);
    study["qy"] = json!([0.0, 0.0, 0.0, 0.0]);
    write_study(&workspace, &study);
    assert_eq!(
        output_json(&verify(&workspace), 0),
        json!({"steps": 1, "elapsed_s": end})
    );

    let trace = fs::read(workspace.0.join("trace output/trace.bin")).unwrap();
    let expected_record_bytes = 16 + 4 * 3 * 8;
    assert_eq!(trace.len(), 2 * expected_record_bytes);
    let mut final_record = &trace[expected_record_bytes..];
    assert_eq!(u64::from_le_bytes(read_word(&mut final_record)), 1);
    assert_eq!(f64::from_le_bytes(read_word(&mut final_record)), end);
    for expected in [1.0; 4].into_iter().chain([0.0; 8]) {
        assert_eq!(f64::from_le_bytes(read_word(&mut final_record)), expected);
    }
    assert!(final_record.is_empty());
}

#[test]
fn rejects_invalid_studies_without_creating_output() {
    let workspace = Workspace::new();
    let original = wet_study(json!({"steps": 1}));
    for (field, replacement, hint) in [
        ("nx", json!(3), "bed must have 6 values"),
        ("cfl", json!(1.0), "cfl"),
        ("stop", json!({"time": 0.0}), "stop.time"),
        ("h", json!([-0.01, 1.0, 1.0, 1.0]), "nonnegative"),
        ("extra", json!(true), "extra"),
    ] {
        let mut study = original.clone();
        study[field] = replacement;
        write_study(&workspace, &study);
        diagnostic(&verify(&workspace), 3, hint);
        assert!(!workspace.0.join("trace output").exists());
    }
    for (study, hint) in [
        ("[]".to_owned(), "JSON object"),
        (format!("{original}{{}}"), "trailing characters"),
        (
            original
                .to_string()
                .replace("\"nx\":2", "\"nx\":1,\"nx\":2"),
            "duplicate key",
        ),
    ] {
        fs::write(workspace.0.join("wet.json"), study).unwrap();
        diagnostic(&verify(&workspace), 3, hint);
        assert!(!workspace.0.join("trace output").exists());
    }
}

#[test]
fn refuses_to_overwrite_an_existing_trace_directory() {
    let workspace = Workspace::new();
    write_study(&workspace, &wet_study(json!({"steps": 1})));
    let output = workspace.0.join("trace output");
    fs::create_dir(&output).unwrap();
    let trace = output.join("trace.bin");
    let sentinel = b"existing trace";
    fs::write(&trace, sentinel).unwrap();

    diagnostic(&verify(&workspace), 1, "trace output");
    assert_eq!(fs::read(trace).unwrap(), sentinel);
    assert_eq!(fs::read_dir(output).unwrap().count(), 1);
}

#[test]
fn solver_failure_leaves_no_published_trace() {
    let workspace = Workspace::new();
    let mut study = wet_study(json!({"steps": 1}));
    study["gravity"] = json!(1e308);
    study["h"] = json!([2.0, 2.0, 2.0, 2.0]);
    write_study(&workspace, &study);

    diagnostic(&verify(&workspace), 1, "wet.json");
    assert!(!workspace.0.join("trace output").exists());
}

#[test]
fn bounds_study_size_and_projected_trace_before_solving() {
    let workspace = Workspace::new();
    let oversized_study = fs::File::create(workspace.0.join("wet.json")).unwrap();
    oversized_study.set_len(32 * 1024 * 1024 + 1).unwrap();
    diagnostic(&verify(&workspace), 3, "study JSON exceeds");

    let mut study = wet_study(json!({"steps": 100_000}));
    study["nx"] = json!(24);
    study["ny"] = json!(24);
    for (field, value) in [("h", 1.0), ("bed", 0.0), ("qx", 0.0), ("qy", 0.0)] {
        study[field] = json!(vec![value; 24 * 24]);
    }
    write_study(&workspace, &study);
    diagnostic(&verify(&workspace), 3, "verification limit");
    assert!(!workspace.0.join("trace output").exists());
}

#[test]
fn trace_projects_initial_momentum_without_clipping_depth() {
    let workspace = Workspace::new();
    let mut study = wet_study(json!({"steps": 1}));
    let depths = [0.0, 1e-6_f64.next_down(), 1e-6_f64, 1e-6_f64.next_up()];
    study["h"] = json!(depths);
    study["qx"] = json!([1.0, -2.0, 3.0, 1e-8]);
    study["qy"] = json!([-1.0, 2.0, -3.0, -1e-8]);
    write_study(&workspace, &study);
    let summary = output_json(&verify(&workspace), 0);
    assert_eq!(summary["steps"], 1);
    let trace = fs::read(workspace.0.join("trace output/trace.bin")).unwrap();
    let mut reader = Cursor::new(&trace[16..]);
    for value in depths
        .into_iter()
        .chain([0.0, 0.0, 0.0, 1e-8, 0.0, 0.0, 0.0, -1e-8])
    {
        assert_eq!(read_word(&mut reader), value.to_le_bytes());
    }
}

fn one_step_fields(study: &Value) -> (f64, [f64; 12]) {
    let workspace = Workspace::new();
    write_study(&workspace, study);
    let summary = output_json(&verify(&workspace), 0);
    assert_eq!(summary["steps"], 1);
    let trace = fs::read(workspace.0.join("trace output/trace.bin")).unwrap();
    let stride = 16 + 12 * 8;
    assert_eq!(trace.len(), 2 * stride);
    let mut record = &trace[stride..];
    assert_eq!(u64::from_le_bytes(read_word(&mut record)), 1);
    let dt = f64::from_le_bytes(read_word(&mut record));
    (
        dt,
        std::array::from_fn(|_| f64::from_le_bytes(read_word(&mut record))),
    )
}

#[test]
fn zonal_friction_closes_the_implicit_balance_against_the_frictionless_trace() {
    let mut study = wet_study(json!({"steps": 1}));
    let (dt, before) = one_step_fields(&study);
    study["manning"] = json!({
        "default": {"n": 0.03, "source": "synthetic background"},
        "zones": [
            {"n": 0.0, "source": "frictionless control"},
            {"n": 0.08, "source": "synthetic strip"}
        ],
        "zone_ids": [2, 0, 1, 2]
    });
    let (elapsed, after) = one_step_fields(&study);
    assert_eq!(dt, elapsed);
    assert_eq!(before[..4], after[..4]);
    for (i, n) in [0.08, 0.03, 0.0, 0.08].into_iter().enumerate() {
        let norm = after[4 + i].hypot(after[8 + i]);
        let drag = dt * 9.81 * n * n * norm / after[i].powf(7.0 / 3.0);
        for k in [4 + i, 8 + i] {
            if n == 0.0 {
                assert_eq!(before[k].to_bits(), after[k].to_bits());
            } else {
                assert!(after[k].abs() < before[k].abs());
                let residual = (after[k] * (1.0 + drag) - before[k]).abs();
                assert!(residual <= 16.0 * f64::EPSILON * before[k].abs());
            }
        }
    }
}

#[test]
fn rejects_missing_friction_provenance_before_creating_a_trace() {
    let workspace = Workspace::new();
    let mut study = wet_study(json!({"steps": 1}));
    study["manning"] = json!({
        "default": {"n": 0.03, "source": " "}, "zone_ids": [], "zones": []
    });
    write_study(&workspace, &study);
    diagnostic(&verify(&workspace), 3, "source");
    assert!(!workspace.0.join("trace output").exists());
}

#[test]
fn explicit_worker_counts_report_the_pool_size_and_keep_the_same_trace() {
    let dir = Workspace::new();
    write_study(&dir, &wet_study(json!({"steps": 3})));
    output_json(&verify(&dir), 0);
    let bytes = fs::read(dir.0.join("trace output/trace.bin")).unwrap();
    for workers in [1, 2, 8] {
        let name = format!("workers-{workers}");
        let result = dir.execute(&[
            "verify-2d",
            "wet.json",
            &name,
            "--threads",
            &workers.to_string(),
        ]);
        let summary = output_json(&result, 0);
        assert_eq!(summary["requested_threads"], workers);
        assert_eq!(summary["effective_threads"], workers);
        assert_eq!(fs::read(dir.0.join(name).join("trace.bin")).unwrap(), bytes);
    }
    for (count, code) in [
        ("0", 3),
        ("65", 3),
        ("-1", 2),
        ("+3", 2),
        ("2.0", 2),
        ("", 2),
    ] {
        let result = dir.execute(&["verify-2d", "wet.json", "bad", "--threads", count]);
        assert_exit(&result, code);
        assert!(!dir.0.join("bad").exists());
    }
}

#[test]
fn endpoint_only_mode_matches_unabridged_trace_for_steps_and_time() {
    for stop in [json!({"steps": 17}), json!({"time": 0.875})] {
        let workspace = Workspace::new();
        write_study(&workspace, &wet_study(stop));
        let full = output_json(&verify(&workspace), 0);
        let short = workspace.execute(&["verify-2d-final", "wet.json", "endpoints"]);
        assert_eq!(output_json(&short, 0), full);
        let trace = fs::read(workspace.0.join("trace output/trace.bin")).unwrap();
        let endpoints = fs::read(workspace.0.join("endpoints/trace.bin")).unwrap();
        let size = 16 + 4 * 24;
        assert!(trace.len() > size * 2);
        assert_eq!(
            endpoints,
            [&trace[..size], &trace[trace.len() - size..]].concat()
        );
        assert_exit(
            &workspace.execute(&["verify-2d-final", "wet.json", "another", "--threads", "2"]),
            2,
        );
    }
}

#[test]
fn structures_report_their_water_and_need_their_scheme() {
    let workspace = Workspace::new();
    let mut study = wet_study(json!({"time": 1.0}));
    for (field, value) in [
        ("bed", [0.0; 4]),
        ("h", [1.0, 0.5, 1.0, 0.5]),
        ("qx", [0.0; 4]),
        ("qy", [0.0; 4]),
    ] {
        study[field] = json!(value);
    }
    study["structures"] = json!([{
        "id": "weir", "line": [[1.0, 2.0], [1.0, 0.0]], "source": "Test",
        "openings": [{"bottom_m": 0.6, "coefficient": 0.9}],
    }]);
    write_study(&workspace, &study);
    let refused = verify(&workspace);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("staggered scheme"));

    study["scheme"] = json!({"kind": "staggered"});
    write_study(&workspace, &study);
    let summary = output_json(&verify(&workspace), 0);
    let flow = &summary["structures"][0];
    assert_eq!(
        (&flow["structure"], &flow["opening"]),
        (&json!("weir"), &json!(0))
    );
    // Walked southward, the line has the pool on its right. The water goes to its left.
    assert!(flow["volume_m3"].as_f64().unwrap() < -0.01, "{flow}");
}

#[test]
fn the_summary_tells_that_a_river_has_no_slope() {
    let dir = Workspace::new();
    let mut study = json!({
        "schema_version": 1, "nx": 2, "ny": 1, "dx": 1.0, "dy": 1.0, "gravity": 9.81, "cfl": 0.9,
        "dry_depth": 1e-6, "bed": [0.0, 0.0], "h": [1.0, 1.0], "qx": [0.0, 0.0], "qy": [0.0, 0.0],
        "manning": {"default": {"n": 0.03, "source": "Test"}, "zones": [], "zone_ids": [0, 0]},
        "scheme": {"kind": "staggered"}, "stop": {"steps": 2},
        "boundaries": {"west": {"river_inflow": {"discharge_m3_s": {"constant": 1.0}}},
            "east": "wall", "south": "wall", "north": "wall"},
    });
    for told in [true, false] {
        fs::write(dir.0.join("river.json"), study.to_string()).unwrap();
        let output = if told { "bare" } else { "sloped" };
        let done = dir.execute(&["verify-2d", "river.json", output]);
        assert!(done.status.success(), "{done:?}");
        let summary: Value = serde_json::from_slice(&done.stdout).unwrap();
        let first = summary["warnings"][0].as_str();
        assert_eq!(
            first.is_some_and(|text| text.starts_with("No river slope given, west side")),
            told
        );
        assert_eq!(summary.get("warnings").is_some(), told);
        study["boundaries"]["west"]["river_inflow"]["slope"] = json!(0.001);
    }
}

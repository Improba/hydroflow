use hydroflow_model::{
    contract::Label,
    manifest::{
        EngineProvenance, ExecutionTarget, FloatPrecision, RelativePath, RunManifest, RunState,
    },
};
use schemars::schema_for;
use serde_json::{Value, json};

const EXAMPLE: &str = include_str!("../examples/manifest.json");

fn document() -> Value {
    serde_json::from_str(EXAMPLE).unwrap()
}

fn decode(document: Value) -> RunManifest {
    serde_json::from_value(document).unwrap()
}

#[test]
fn example_round_trips() {
    let manifest: RunManifest = serde_json::from_str(EXAMPLE).unwrap();
    manifest.validate().unwrap();
    assert_eq!(serde_json::to_value(manifest).unwrap(), document());
}

#[test]
fn cpu_engine_preserves_legacy_bytes() {
    // The compact engine object also appears in the version 1 checkpoint payload.
    let legacy = concat!(
        r#"{"version":"0.1.0","commit":"2222222222222222222222222222222222222222","#,
        r#""toolchain":"rustc 1.93.0","machine":"example x86_64 machine","threads":1,"precision":"f64"}"#
    );
    let engine: EngineProvenance = serde_json::from_str(legacy).unwrap();
    assert_eq!(engine.execution, ExecutionTarget::default());
    assert_eq!(serde_json::to_string(&engine).unwrap(), legacy);

    let mut explicit_cpu = document();
    explicit_cpu["engine"]["execution"] = json!({"target": "cpu"});
    let explicit_cpu = decode(explicit_cpu);
    assert_eq!(explicit_cpu.engine, engine);
    assert_eq!(serde_json::to_value(explicit_cpu).unwrap(), document());
}

#[test]
fn cuda_provenance_round_trips_and_participates_in_replay_identity() {
    let mut value = document();
    value["model"] = json!("swe_2d");
    value["engine"]["precision"] = json!("f32");
    let cpu = decode(value);
    cpu.validate().unwrap();

    let mut cuda = cpu.clone();
    let device = Label::new("Example GPU").unwrap();
    cuda.engine = cpu.engine.clone().with_cuda(device);
    cuda.validate().unwrap();
    assert_eq!(cuda.engine.precision, FloatPrecision::F64);
    let value = serde_json::to_value(&cuda).unwrap();
    assert_eq!(value["engine"]["precision"], "f64");
    assert_eq!(
        value["engine"]["execution"],
        json!({"target": "cuda", "device": "Example GPU"})
    );
    let decoded = decode(value);
    assert_eq!(decoded, cuda);
    assert!(cuda.matches_replay(&decoded));

    let mut replay = cpu;
    replay.engine.precision = FloatPrecision::F64;
    assert!(!cuda.matches_replay(&replay));
    replay.engine = replay.engine.with_cuda(Label::new("Another GPU").unwrap());
    assert!(!cuda.matches_replay(&replay));
}

#[test]
fn rejects_inconsistent_engine_provenance() {
    let mut value = document();
    for invalid in [
        Value::Null,
        json!({"target": "opencl", "device": "Example GPU"}),
        json!({"target": "cpu", "device": "Example GPU"}),
        json!({"target": "cuda"}),
        json!({"target": "cuda", "device": " "}),
        json!({"target": "cuda", "device": null}),
        json!({"target": "cuda", "device": "Example GPU", "extra": 1}),
    ] {
        value["engine"]["execution"] = invalid;
        assert!(serde_json::from_value::<RunManifest>(value.clone()).is_err());
    }

    value["engine"]["execution"] = json!({"target": "cuda", "device": "Example GPU"});
    assert!(decode(value.clone()).validate().is_err());
    value["model"] = json!("swe_2d");
    value["engine"]["precision"] = json!("f32");
    assert!(decode(value).validate().is_err());
}

#[test]
fn rejects_malformed_fields() {
    for (field, invalid) in [
        ("/schema_version", json!(2)),
        ("/schema_version", json!(1.0)),
        ("/run_id", json!("../run")),
        ("/run_id", json!("run--01")),
        ("/run_id", json!("a".repeat(65))),
        ("/state", json!("aborted")),
        ("/timestamps/queued_at", json!("2026-01-01T00:00:00+01:00")),
        ("/timestamps/started_at", Value::Null),
        ("/timestamps/finished_at", Value::Null),
        ("/resolved_study_sha256", json!("A".repeat(64))),
        ("/resolved_study_sha256", json!("a".repeat(63))),
        ("/engine/commit", json!("0".repeat(39))),
        ("/engine/precision", json!("float")),
        ("/engine/threads", json!(0)),
        ("/resources/cpu_threads", json!(-1)),
        ("/resources/field_bytes", json!(9_007_199_254_740_992_u64)),
        ("/exit_code", Value::Null),
        ("/exit_code", json!(2_147_483_648_i64)),
        ("/warnings", json!([""])),
        ("/artefacts/0/path", json!("fields/../secret")),
        ("/artefacts/0/size_bytes", json!(9_007_199_254_740_992_u64)),
        ("/artefacts/0/sha256", json!("invalid")),
    ] {
        let mut value = document();
        let unsupported_version = field == "/schema_version" && invalid == json!(2);
        *value.pointer_mut(field).unwrap() = invalid;
        let error = serde_json::from_value::<RunManifest>(value).unwrap_err();
        if unsupported_version {
            assert!(error.to_string().contains("version"), "{error}");
        }
    }
}

#[test]
fn rejects_unknown_fields_at_each_object_boundary() {
    for path in [
        "",
        "/timestamps",
        "/engine",
        "/resources",
        "/inputs/0",
        "/artefacts/0",
    ] {
        let mut value = document();
        value["inputs"] = json!([{
            "path": "inputs/elevation.tif",
            "sha256": "a".repeat(64)
        }]);
        value
            .pointer_mut(path)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("extra".into(), Value::Null);
        let error = serde_json::from_value::<RunManifest>(value).unwrap_err();
        assert!(
            error.to_string().contains("unknown field"),
            "{path}: {error}"
        );
    }
}

#[test]
fn portable_path_boundaries() {
    assert!(RelativePath::new("fields/a/F_12.0.npy").is_ok());
    assert!(RelativePath::new(&"a".repeat(240)).is_ok());
    assert!(RelativePath::new(&"a".repeat(241)).is_err());

    for path in [
        "",
        "/absolute",
        "a//b",
        "a/b/",
        "a/./b",
        "a/../b",
        "a\\b",
        "C:/file",
        "abc.txt:stream",
        "a/CON.txt",
        "a/Lpt1/b",
        "file.",
        "a/%2e%2e/b",
        "a/white space",
        "a/b\n",
        "a/é",
    ] {
        assert!(RelativePath::new(path).is_err(), "{path:?}");
    }
}

#[test]
fn validates_each_run_state() {
    for (state, started, finished, exit, valid) in [
        ("queued", false, false, None, true),
        ("queued", true, false, None, false),
        ("running", true, false, None, true),
        ("running", false, false, None, false),
        ("running", true, false, Some(1), false),
        ("completed", true, true, Some(0), true),
        ("completed", true, true, Some(1), false),
        ("completed", true, false, Some(0), false),
        ("completed", false, true, Some(0), false),
        ("failed", false, true, None, true),
        ("failed", true, true, Some(1), true),
        ("failed", true, true, Some(0), false),
        ("failed", false, true, Some(1), false),
        ("cancelled", false, true, None, true),
        ("cancelled", true, true, Some(0), true),
        ("cancelled", false, true, Some(1), false),
        ("interrupted", true, true, None, true),
        ("interrupted", true, true, Some(1), false),
        ("interrupted", false, true, None, false),
    ] {
        let mut value = document();
        value["state"] = json!(state);
        if !started {
            value["timestamps"]
                .as_object_mut()
                .unwrap()
                .remove("started_at");
            value["resources"] = json!({"cpu_threads": 0, "field_bytes": 0});
            value["artefacts"] = json!([]);
        }
        if !finished {
            value["timestamps"]
                .as_object_mut()
                .unwrap()
                .remove("finished_at");
        }
        if let Some(exit) = exit {
            value["exit_code"] = json!(exit);
        } else {
            value.as_object_mut().unwrap().remove("exit_code");
        }

        let result = decode(value).validate();
        assert_eq!(result.is_ok(), valid, "{state}: {result:?}");
    }
}

#[test]
fn permits_only_the_documented_transitions() {
    use RunState::*;
    let states = [Queued, Running, Completed, Failed, Cancelled, Interrupted];
    let expected = [
        (Queued, Running),
        (Queued, Failed),
        (Queued, Cancelled),
        (Running, Completed),
        (Running, Failed),
        (Running, Cancelled),
        (Running, Interrupted),
    ];
    for from in states {
        for to in states {
            assert_eq!(
                from.can_transition_to(to),
                expected.contains(&(from, to)),
                "{from:?} to {to:?}"
            );
        }
    }
}

#[test]
fn validates_time_and_resources_and_file_inventory() {
    for (field, invalid) in [
        ("/timestamps/started_at", json!("2025-12-31T23:59:59.999Z")),
        ("/timestamps/finished_at", json!("2026-01-01T00:00:00.999Z")),
        ("/resources/cpu_threads", json!(2)),
        ("/resources/field_bytes", json!(63)),
        ("/artefacts/0/path", json!("Manifest.json/a")),
    ] {
        let mut value = document();
        *value.pointer_mut(field).unwrap() = invalid;
        assert!(decode(value).validate().is_err(), "{field}");
    }

    for path in ["fields", "fields/Depth.bin", "fields/depth.bin/a"] {
        let mut value = document();
        let other =
            json!({ "path": path, "kind": "other", "size_bytes": 5, "sha256": "0".repeat(64) });
        value["artefacts"].as_array_mut().unwrap().push(other);
        assert!(decode(value).validate().is_err(), "{path}");
    }

    let mut value = document();
    value["artefacts"].as_array_mut().unwrap().push(json!({
        "path": "series.csv", "kind": "other", "size_bytes": 5, "sha256": "0".repeat(64)
    }));
    decode(value).validate().unwrap();
}

#[test]
fn replay_ignores_only_id_and_timestamps() {
    let manifest = decode(document());
    let mut replay = document();
    replay["run_id"] = json!("dummy-run-02");
    replay["timestamps"] = json!({
        "queued_at": "2026-01-02T00:00:00.000Z",
        "started_at": "2026-01-02T00:00:20.000Z",
        "finished_at": "2026-01-02T00:01:00.000Z"
    });
    let matching = decode(replay.clone());
    matching.validate().unwrap();
    assert_ne!(manifest, matching);
    assert!(manifest.matches_replay(&matching));

    for (field, difference) in [
        ("/resolved_study_sha256", json!("e".repeat(64))),
        ("/engine/threads", json!(2)),
        ("/resources/field_bytes", json!(63)),
        ("/warnings", json!([])),
        ("/artefacts/0/sha256", json!("f".repeat(64))),
    ] {
        let mut value = replay.clone();
        *value.pointer_mut(field).unwrap() = difference;
        assert!(!manifest.matches_replay(&decode(value)), "{field}");
    }
}

#[test]
fn schema_matches_key_field_constraints() {
    let schema = serde_json::to_value(schema_for!(RunManifest)).unwrap();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["$defs"]["ExitCode"]["type"], "integer");
    assert_eq!(schema["$defs"]["ExitCode"]["minimum"], i32::MIN);
    assert_eq!(schema["$defs"]["ExitCode"]["maximum"], i32::MAX);
    assert!(
        !schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("exit_code"))
    );
    assert_eq!(schema["$defs"]["RelativePath"]["maxLength"], 240);
    assert_eq!(schema["$defs"]["Sha256"]["minLength"], 64);
    assert_eq!(schema["$defs"]["GitCommit"]["maxLength"], 40);
    assert_eq!(schema["$defs"]["RunId"]["maxLength"], 64);
    assert_eq!(
        schema["$defs"]["SafeUint"]["maximum"],
        9_007_199_254_740_991_u64
    );
}

#[test]
fn optional_hydraulic_summary_and_parent_are_validated_and_compared_on_replay() {
    let mut value = document();
    value["model"] = json!("swe_2d");
    value["resumed_from"] = json!("interrupted-parent");
    value["diagnostics"] = json!({
        "step_count":0,"elapsed_s":0.0,"initial_volume_m3":0.0,"final_volume_m3":0.0,
        "inflow_m3":0.0,"outflow_m3":0.0,"backflow_m3":0.0,"residual_m3":0.0,"volume_scale_m3":0.0,
        "max_residual_step":0,"max_abs_residual_m3":0.0,"max_residual_scale_m3":0.0,
        "min_depth_m":0.0,"affected_volume_fraction":0.0,"max_affected_volume_fraction":0.0
    });
    let manifest = decode(value.clone());
    manifest.validate().unwrap();
    for field in ["diagnostics", "resumed_from"] {
        let mut missing = value.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(!manifest.matches_replay(&decode(missing)));
        let mut null = value.clone();
        null[field] = Value::Null;
        assert!(serde_json::from_value::<RunManifest>(null).is_err());
    }
    for (field, invalid) in [
        ("relative_residual", json!(0.0)),
        ("step_count", json!(1)),
        ("min_dt_s", json!(0.5)),
        ("affected_volume_fraction", json!(2.0)),
        ("initial_volume_m3", json!(-1.0)),
        ("residual_m3", json!(2.0)),
    ] {
        let mut copy = value.clone();
        copy["diagnostics"][field] = invalid;
        assert!(decode(copy).validate().is_err(), "{field}");
    }
    value["resumed_from"] = value["run_id"].clone();
    assert!(decode(value).validate().is_err());
}

#[test]
fn cuda_build_settings_matter_for_replay_and_precision() {
    let mut value = document();
    value["model"] = json!("swe_2d");
    value["engine"]["precision"] = json!("f64");
    value["engine"]["execution"] = json!({
        "target": "cuda", "device": "Example GPU",
        "build": {"driver_api": 13000, "nvrtc":"12.8", "architecture":"compute_89",
                  "fmad":false, "ftz":false, "prec_div":true, "prec_sqrt":true}
    });
    let qualified = decode(value.clone());
    qualified.validate().unwrap();
    for key in ["fmad", "ftz", "prec_div", "prec_sqrt"] {
        let mut wrong = value.clone();
        let flag = &mut wrong["engine"]["execution"]["build"][key];
        *flag = json!(!flag.as_bool().unwrap());
        assert!(decode(wrong).validate().is_err());
    }
    value["engine"]["execution"]["build"]["driver_api"] = json!(13001);
    assert!(!qualified.matches_replay(&decode(value.clone())));
    value["engine"]["execution"]["build"] = Value::Null;
    assert!(serde_json::from_value::<RunManifest>(value).is_err());
}

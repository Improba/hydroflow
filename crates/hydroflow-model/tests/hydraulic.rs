use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Stop};
use serde_json::{Value, json};

const STUDY_JSON: &str = r#"{
    "schema_version": 1,
    "nx": 2,
    "ny": 1,
    "dx": 0.1,
    "dy": 0.2,
    "gravity": 9.81,
    "cfl": 0.9,
    "dry_depth": 0.000001,
    "bed": [-2.5, 0.0],
    "h": [3.25, 0.7500000000000001],
    "qx": [-0.125, 0.0],
    "qy": [0.0, 0.25],
    "stop": {"time": 0.6564282340950668}
}"#;

fn study() -> HydraulicStudy {
    serde_json::from_str(STUDY_JSON).unwrap()
}

fn reject(study: &HydraulicStudy, field: &str) {
    let error = study.validate().unwrap_err().to_string();
    assert!(error.contains(field), "expected {field} in {error}");
}

#[test]
fn both_stop_modes_round_trip_with_binary64_values() {
    let mut study = study();
    assert_eq!(study.h[1].to_bits(), 0.7500000000000001_f64.to_bits());
    let stop = match study.stop {
        Stop::Time(seconds) => seconds,
        Stop::Steps(_) => panic!("expected a time stop"),
    };
    assert_eq!(stop.to_bits(), 0.6564282340950668_f64.to_bits());
    for stop in [study.stop, Stop::Steps(MAX_STEPS)] {
        study.stop = stop;
        study.validate().unwrap();
        let serialized = serde_json::to_string(&study).unwrap();
        let decoded: HydraulicStudy = serde_json::from_str(&serialized).unwrap();
        assert_eq!(decoded, study);
        let value: Value = serde_json::from_str(&serialized).unwrap();
        let expected = match stop {
            Stop::Time(seconds) => json!({"time": seconds}),
            Stop::Steps(count) => json!({"steps": count}),
        };
        assert_eq!(value["stop"], expected);
    }
}

#[test]
fn rejects_unknown_duplicate_missing_or_mistyped_json_fields() {
    let base: Value = serde_json::from_str(STUDY_JSON).unwrap();
    for field in base.as_object().unwrap().keys() {
        let mut missing = base.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<HydraulicStudy>(missing).is_err());
    }
    for (field, invalid) in [
        ("extra", json!(1)),
        ("nx", json!(2.0)),
        ("bed", json!([null, 0])),
        ("stop", json!({})),
        ("stop", json!({"steps": 1, "time": 1.0})),
        ("stop", json!({"steps": 1, "extra": 1})),
        ("stop", json!({"steps": 1.0})),
        ("stop", json!({"Steps": 1})),
        ("stop", json!("steps")),
    ] {
        let mut invalid_study = base.clone();
        invalid_study[field] = invalid;
        let json = serde_json::to_string(&invalid_study).unwrap();
        assert!(
            serde_json::from_str::<HydraulicStudy>(&json).is_err(),
            "{json}"
        );
    }
    for malformed in [
        STUDY_JSON.replace("\"nx\": 2", "\"nx\": 2, \"nx\": 2"),
        STUDY_JSON.replace("\"time\": 0.6564282340950668", "\"steps\": 1, \"steps\": 1"),
        STUDY_JSON.replace("9.81", "1e999"),
    ] {
        assert!(serde_json::from_str::<HydraulicStudy>(&malformed).is_err());
    }
}

#[test]
fn validates_dimensions_and_every_field_length() {
    let mut invalid = study();
    invalid.schema_version = 2;
    reject(&invalid, "schema_version");
    for (nx, ny) in [(0, 1), (1, 0), (usize::MAX, 2)] {
        let mut invalid = study();
        invalid.nx = nx;
        invalid.ny = ny;
        reject(&invalid, "nx and ny");
    }

    let mut invalid = study();
    invalid.bed.pop();
    reject(&invalid, "bed");
    let mut invalid = study();
    invalid.h.push(0.5);
    reject(&invalid, "h must have");
    let mut invalid = study();
    invalid.qx.clear();
    reject(&invalid, "qx");
    let mut invalid = study();
    invalid.qy.push(0.0);
    reject(&invalid, "qy");
}

#[test]
fn accepts_a_240000_cell_wet_grid() {
    let mut study = study();
    study.nx = 600;
    study.ny = 400;
    let cells = 240_000;
    study.bed = vec![0.0; cells];
    study.h = vec![1.0; cells];
    study.qx = vec![0.0; cells];
    study.qy = vec![0.0; cells];
    study.validate().unwrap();
}

#[test]
fn rejects_invalid_parameters_and_stop_conditions() {
    for value in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        for field in ["dx", "dy", "gravity", "dry_depth", "stop.time"] {
            let mut invalid = study();
            match field {
                "dx" => invalid.dx = value,
                "dy" => invalid.dy = value,
                "gravity" => invalid.gravity = value,
                "dry_depth" => invalid.dry_depth = value,
                "stop.time" => invalid.stop = Stop::Time(value),
                _ => unreachable!(),
            }
            reject(&invalid, field);
        }
    }
    for cfl in [0.0, -0.5, 1.0, 1.01, f64::INFINITY, f64::NAN] {
        let mut invalid = study();
        invalid.cfl = cfl;
        reject(&invalid, "cfl");
    }
    for steps in [0, MAX_STEPS + 1] {
        let mut invalid = study();
        invalid.stop = Stop::Steps(steps);
        reject(&invalid, "stop.steps");
    }
}

#[test]
fn accepts_inactive_and_active_depths_without_altering_raw_momentum() {
    let mut input = study();
    for depth in [
        0.0,
        input.dry_depth.next_down(),
        input.dry_depth,
        input.dry_depth.next_up(),
    ] {
        input.h[1] = depth;
        input.validate().unwrap();
        assert_eq!(input.qy[1], 0.25);
        assert_eq!(input.h[1].to_bits(), depth.to_bits());
    }
}

#[test]
fn rejects_negative_depths_and_nonfinite_field_values() {
    let mut invalid = study();
    for depth in [-0.1, -f64::MIN_POSITIVE, -f64::from_bits(1)] {
        invalid.h[1] = depth;
        reject(&invalid, "h[1]");
    }
    let mut invalid = study();
    invalid.bed[0] = f64::NEG_INFINITY;
    reject(&invalid, "bed[0]");
    let mut invalid = study();
    invalid.h[1] = f64::NAN;
    reject(&invalid, "h[1]");
    let mut invalid = study();
    invalid.qx[0] = f64::INFINITY;
    reject(&invalid, "qx[0]");
    let mut invalid = study();
    invalid.qy[1] = f64::NAN;
    reject(&invalid, "qy[1]");
}

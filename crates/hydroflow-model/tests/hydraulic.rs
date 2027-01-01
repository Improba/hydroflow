use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Manning, Roughness, Stop};
use hydroflow_model::study::MAX_HYDRAULIC_CELLS;
use serde_json::{Value, json};

#[path = "hydraulic/boundary.rs"]
mod boundary;
#[path = "hydraulic/scheme.rs"]
mod scheme;
#[path = "hydraulic/structure_levels.rs"]
mod structure_levels;
#[path = "hydraulic/structures.rs"]
mod structures;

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

fn uniform_manning() -> Manning {
    Manning {
        default: Roughness {
            n: 0.030000000000000002,
            source: "Assumed uniform roughness for this synthetic test".into(),
        },
        zones: vec![],
        zone_ids: vec![],
    }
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
fn accepts_the_largest_study_grid_when_wet() {
    let mut study = study();
    study.nx = 2_000;
    study.ny = 2_000;
    let cells = MAX_HYDRAULIC_CELLS as usize;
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

#[test]
fn omitted_manning_preserves_frictionless_studies() {
    let study = study();
    assert_eq!(study.resolved_manning().unwrap(), None);
    let encoded = serde_json::to_value(study).unwrap();
    assert!(!encoded.as_object().unwrap().contains_key("manning"));
}

#[test]
fn resolved_uniform_study_keeps_its_supplied_default_and_source() {
    let mut study = study();
    let manning = uniform_manning();
    study.manning = Some(manning.clone());
    assert_eq!(
        study.resolved_manning().unwrap(),
        Some(vec![manning.default.n; 2])
    );

    let resolved = serde_json::to_string(&study).unwrap();
    let value: Value = serde_json::from_str(&resolved).unwrap();
    assert_eq!(
        value["manning"],
        json!({
            "default": {"n": manning.default.n, "source": manning.default.source},
            "zones": [],
            "zone_ids": [],
        })
    );
    assert_eq!(
        serde_json::from_str::<HydraulicStudy>(&resolved).unwrap(),
        study
    );
}

#[test]
fn resolves_zonal_coefficients_in_row_major_order_and_retains_sources() {
    let mut study = study();
    study.ny = 2;
    study.bed.resize(4, 0.0);
    study.h.resize(4, 0.0);
    study.qx.resize(4, 0.0);
    study.qy.resize(4, 0.0);
    let manning = Manning {
        zones: vec![
            Roughness {
                n: 0.0,
                source: "Assumed frictionless channel for this synthetic test".into(),
            },
            Roughness {
                n: 0.05,
                source: "Assumed higher floodplain roughness for this synthetic test".into(),
            },
        ],
        zone_ids: vec![2, 0, 1, 2],
        ..uniform_manning()
    };
    let expected = vec![0.05, manning.default.n, 0.0, 0.05];
    study.manning = Some(manning);
    assert_eq!(study.resolved_manning().unwrap(), Some(expected));
    let encoded = serde_json::to_string(&study).unwrap();
    assert_eq!(
        serde_json::from_str::<HydraulicStudy>(&encoded).unwrap(),
        study
    );
}

#[test]
fn rejects_manning_with_invalid_coefficients_or_blank_sources() {
    for (roughness, field) in [
        (
            Roughness {
                n: -0.01,
                ..uniform_manning().default
            },
            "n",
        ),
        (
            Roughness {
                n: f64::NAN,
                ..uniform_manning().default
            },
            "n",
        ),
        (
            Roughness {
                n: f64::INFINITY,
                ..uniform_manning().default
            },
            "n",
        ),
        (
            Roughness {
                n: 0.0,
                source: String::new(),
            },
            "source",
        ),
        (
            Roughness {
                n: 0.0,
                source: " \t\n\u{a0}".into(),
            },
            "source",
        ),
    ] {
        let mut study = study();
        study.manning = Some(Manning {
            default: roughness.clone(),
            ..uniform_manning()
        });
        reject(&study, &format!("manning.default.{field}"));
        study.manning = Some(Manning {
            zones: vec![roughness],
            zone_ids: vec![1, 0],
            ..uniform_manning()
        });
        reject(&study, &format!("manning.zones[0].{field}"));
    }
}

#[test]
fn validates_zone_map_cardinality_and_ids_before_expansion() {
    let mut study = study();
    for (zone_ids, field) in [
        (vec![], "manning.zone_ids must have 2 values"),
        (vec![0], "manning.zone_ids must have 2 values"),
        (vec![1, 1, 0], "manning.zone_ids must have 2 values"),
        (vec![0, 2], "manning.zone_ids[1]"),
        (vec![usize::MAX, 1], "manning.zone_ids[0]"),
    ] {
        study.manning = Some(Manning {
            zones: vec![uniform_manning().default],
            zone_ids,
            ..uniform_manning()
        });
        reject(&study, field);
        let error = study.resolved_manning().unwrap_err().to_string();
        assert!(error.contains(field), "expected {field} in {error}");
    }

    let manning = Manning {
        zone_ids: vec![0, 0],
        ..uniform_manning()
    };
    let expected = vec![manning.default.n; 2];
    study.manning = Some(manning);
    assert_eq!(study.resolved_manning().unwrap(), Some(expected));
}

#[test]
fn rejects_malformed_manning_objects_and_zone_id_tokens() {
    for manning in [
        "null",
        r#"{"default":{"n":0,"source":"Synthetic test"},"zones":[]}"#,
        r#"{"default":{"n":0},"zones":[],"zone_ids":[]}"#,
        r#"{"default":{"n":0,"source":"Synthetic test"},"zones":[{"n":0}],"zone_ids":[0,1]}"#,
        r#"{"default":{"n":0,"source":"Synthetic test","extra":0},"zones":[],"zone_ids":[]}"#,
        r#"{"default":{"n":0,"n":0,"source":"Synthetic test"},"zones":[],"zone_ids":[]}"#,
        r#"{"default":{"n":0,"source":"Synthetic test"},"zones":[],"zone_ids":[-1,0]}"#,
        r#"{"default":{"n":0,"source":"Synthetic test"},"zones":[],"zone_ids":[0,0.0]}"#,
    ] {
        let encoded = format!(
            "{}, \"manning\":{manning}}}",
            STUDY_JSON.trim_end_matches('}')
        );
        assert!(
            serde_json::from_str::<HydraulicStudy>(&encoded).is_err(),
            "{encoded}"
        );
    }
}

#[test]
fn manning_schema_requires_sourced_roughness_when_present() {
    let schema = serde_json::to_value(schemars::schema_for!(HydraulicStudy)).unwrap();
    assert!(
        !schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("manning"))
    );
    assert_eq!(schema["properties"]["manning"]["$ref"], "#/$defs/Manning");
    let manning = &schema["$defs"]["Manning"];
    assert_eq!(manning["type"], "object");
    assert_eq!(manning["required"], json!(["default", "zones", "zone_ids"]));
    assert_eq!(
        manning["properties"]["zone_ids"]["items"]["type"],
        "integer"
    );
    let roughness = &schema["$defs"]["Roughness"];
    assert_eq!(roughness["required"], json!(["n", "source"]));
    assert_eq!(roughness["properties"]["n"]["minimum"], 0);
    assert_eq!(roughness["properties"]["source"]["pattern"], r"\S");
}

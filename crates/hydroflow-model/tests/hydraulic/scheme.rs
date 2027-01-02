use super::*;

fn with_scheme(scheme: Value) -> serde_json::Result<HydraulicStudy> {
    let mut document: Value = serde_json::from_str(STUDY_JSON).unwrap();
    document["scheme"] = scheme;
    serde_json::from_value(document)
}

#[test]
fn schemes_round_trip_and_stay_absent_when_omitted() {
    let plain = study();
    assert!(plain.scheme.is_none());
    assert!(!serde_json::to_string(&plain).unwrap().contains("scheme"));
    for scheme in [
        json!({"kind": "first_order"}),
        json!({"kind": "second_order"}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.002}}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.0}}),
    ] {
        let study = with_scheme(scheme.clone()).unwrap();
        study.validate().unwrap();
        assert_eq!(serde_json::to_value(&study).unwrap()["scheme"], scheme);
    }
}

#[test]
fn schemes_reject_unknown_options_and_unusable_thresholds() {
    for scheme in [
        Value::Null,
        json!("second_order"),
        json!({"kind": "third_order"}),
        json!({"kind": "first_order", "enrichment": {"threshold": 0.1}}),
        json!({"kind": "second_order", "enrichment": null}),
        json!({"kind": "second_order", "enrichment": {}}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.1, "layers": 2}}),
    ] {
        assert!(with_scheme(scheme.clone()).is_err(), "{scheme}");
    }
    for threshold in [-0.1, 1.5] {
        let scheme = json!({"kind": "second_order", "enrichment": {"threshold": threshold}});
        reject(&with_scheme(scheme).unwrap(), "scheme.enrichment.threshold");
    }
}

#[test]
fn enrichment_rejects_periodic_sides() {
    let mut source = with_scheme(json!({
        "kind": "second_order", "enrichment": {"threshold": 0.002},
    }))
    .unwrap();
    let periodic = json!({
        "west": {"periodic": {"bed_offset_m": 0.0}},
        "east": {"periodic": {"bed_offset_m": 0.0}},
        "south": "wall",
        "north": "wall",
    });
    source.boundaries = Some(serde_json::from_value(periodic).unwrap());
    reject(&source, "scheme.enrichment");
}

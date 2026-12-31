use super::*;

const HYDRAULIC: &str = include_str!("../../examples/hydraulic.json");

fn with_hazard(hazard: Value) -> serde_json::Result<Study> {
    let mut document: Value = serde_json::from_str(HYDRAULIC).unwrap();
    document["outputs"]["hazard"] = hazard;
    serde_json::from_value(document)
}

#[test]
fn hazard_round_trips_and_stays_absent_when_omitted() {
    let plain: Study = serde_json::from_str(HYDRAULIC).unwrap();
    assert!(plain.outputs.hazard.is_none());
    assert!(!serde_json::to_string(&plain).unwrap().contains("hazard"));
    // The lowest useful threshold is the dry depth itself.
    let hazard = json!({"depth_thresholds_m": [0.000001, 0.5, 1.0]});
    let study = with_hazard(hazard.clone()).unwrap();
    study.validate().unwrap();
    assert_eq!(
        serde_json::to_value(&study).unwrap()["outputs"]["hazard"],
        hazard
    );
}

#[test]
fn hazard_rejects_unusable_thresholds() {
    for hazard in [
        Value::Null,
        json!({}),
        json!({"depth_thresholds_m": [0.0]}),
        json!({"depth_thresholds_m": [-1.0]}),
        json!({"depth_thresholds_m": [0.5], "speed": true}),
    ] {
        assert!(with_hazard(hazard.clone()).is_err(), "{hazard}");
    }
    let nine: Vec<_> = (1..=9).collect();
    for (depths, message) in [
        (json!([]), "1 to 8"),
        (json!(nine), "1 to 8"),
        (json!([0.5, 0.5]), "strictly increasing"),
        (json!([1.0, 0.5]), "strictly increasing"),
        (json!([0.0000005]), "dry_depth"),
    ] {
        let study = with_hazard(json!({ "depth_thresholds_m": depths })).unwrap();
        let error = study.validate().unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn dummy_studies_have_no_hazard() {
    let mut document = dummy_document();
    document["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.5]});
    let study: Study = serde_json::from_value(document).unwrap();
    let error = study.validate().unwrap_err().to_string();
    assert!(error.contains("model swe_2d"), "{error}");
}

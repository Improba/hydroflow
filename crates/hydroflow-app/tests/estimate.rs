use hydroflow_app::{
    StudyEstimate, duplicate_variant, estimate,
    model::{contract::Label, study::FieldDimensions},
    resolved_study_sha256, validate_study,
};
use serde_json::{Value, json};

const DUMMY: &[u8] = include_bytes!("../../hydroflow-model/examples/dummy.json");
const HYDRAULIC: &[u8] = include_bytes!("../../hydroflow-model/examples/hydraulic.json");

#[test]
fn variant_changes_only_the_name_and_remains_independently_editable() {
    let mut document: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    document["domain"]["probes"] = json!([{
        "id": "Bridge",
        "point": {"easting_m": 700002.75, "northing_m": 6599999.25}
    }]);
    let source = validate_study(&serde_json::to_vec(&document).unwrap()).unwrap();
    let original = resolved_study_sha256(&source).unwrap();
    let mut copy = duplicate_variant(&source, &Label::new("Reduced inflow").unwrap()).unwrap();
    assert_ne!(resolved_study_sha256(&copy).unwrap(), original);
    copy.name.clone_from(&source.name);
    assert_eq!(copy, source);
    copy.conditions.initial.as_mut().unwrap().depth_m.reverse();
    assert_ne!(copy, source);
    assert_eq!(resolved_study_sha256(&source).unwrap(), original);
    assert!(duplicate_variant(&source, &source.name).is_err());
    let ambiguous = format!(" {} ", source.name.as_str());
    assert!(duplicate_variant(&source, &Label::new(&ambiguous).unwrap()).is_err());
}

#[test]
fn dummy_estimate_counts_mixed_scalar_and_grid_storage() {
    let mut study = validate_study(DUMMY).unwrap();
    study.outputs.fields[0].dimensions = FieldDimensions::Scalar {};
    let e = estimate(&study).unwrap();
    assert_eq!((e.cells, e.frames, e.chunks), (12, 3, 9));
    assert_eq!((e.reference_steps, e.steps.low, e.steps.high), (4, 4, 4));
    assert_eq!(e.raw_field_bytes, (1 + 12 + 12) * 3 * 8);
    assert!(!e.reference_exceeds_step_budget);
    assert!(e.output_bytes.low >= e.metadata_bytes);
    assert!(e.output_bytes.high > e.metadata_bytes + e.raw_field_bytes);
    assert_eq!(
        e.resolved_study_sha256,
        resolved_study_sha256(&study).unwrap()
    );
    assert_eq!(e.runtime_limit_ms, None);
    assert!(e.runtime_s.low > 0.0 && e.runtime_s.high >= e.runtime_s.low);
    assert!(e.peak_memory_bytes.high >= e.peak_memory_bytes.low);
    study.outputs.fields.clear();
    assert!(estimate(&study).is_err());
    assert!(duplicate_variant(&study, &Label::new("copy").unwrap()).is_err());
}

#[test]
fn richer_schemes_cost_more_for_the_same_steps() {
    let mut value: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    let mut calc = |scheme: Value| {
        value["numerics"]["scheme"] = scheme;
        value["domain"]["grid"]["cell_width_m"] = json!(1.0);
        value["domain"]["grid"]["cell_height_m"] = json!(1.0);
        estimate(&validate_study(&serde_json::to_vec(&value).unwrap()).unwrap()).unwrap()
    };
    let costs = [
        json!({"kind": "first_order"}),
        json!({"kind": "second_order"}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.01}}),
    ]
    .map(&mut calc);
    for pair in costs.windows(2) {
        assert_eq!(pair[0].reference_steps, pair[1].reference_steps);
        assert!(pair[0].runtime_s.high < pair[1].runtime_s.high);
        assert!(pair[0].peak_memory_bytes.high < pair[1].peak_memory_bytes.high);
    }
}

#[test]
fn the_staggered_scheme_counts_steps_from_its_own_limit() {
    let mut value: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    value["numerics"]["scheme"] = json!({"kind": "staggered"});
    value["numerics"]["cfl"] = json!(0.5);
    value["domain"]["grid"]["cell_width_m"] = json!(1.0);
    value["domain"]["grid"]["cell_height_m"] = json!(1.0);
    let cells = 6;
    value["conditions"]["initial"]["depth_m"] = json!(vec![1.0; cells]);
    value["conditions"]["initial"]["qx_m2_s"] = json!(vec![2.0; cells]);
    value["conditions"]["initial"]["qy_m2_s"] = json!(vec![-1.0; cells]);
    let study = validate_study(&serde_json::to_vec(&value).unwrap()).unwrap();
    let estimate = estimate(&study).unwrap();
    let rate = (3.0 + 2.0 * (2.0 / 3.0 * 9.81_f64).sqrt()) / 0.5;
    let steps = (rate * f64::from(study.period_s())).ceil() as u64;
    assert_eq!(estimate.reference_steps, steps * (estimate.frames - 1));
}

#[test]
fn hazard_maps_add_memory_for_cells_that_may_flood() {
    let mut value: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    let mut calc = |hazard: Option<Value>| {
        if let Some(hazard) = hazard {
            value["outputs"]["hazard"] = hazard;
        }
        estimate(&validate_study(&serde_json::to_vec(&value).unwrap()).unwrap()).unwrap()
    };
    let plain = calc(None);
    let maps = calc(Some(json!({"depth_thresholds_m": [0.1, 1.0]})));
    assert_eq!(plain.peak_memory_bytes.low, maps.peak_memory_bytes.low);
    assert_eq!(
        plain.peak_memory_bytes.high + 6 * 160,
        maps.peak_memory_bytes.high
    );
}

#[test]
fn hydraulic_steps_account_for_cfl_and_output_ticks() {
    let mut value: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    value["numerics"]["gravity"] = json!(4.0);
    value["numerics"]["cfl"] = json!(0.5);
    value["domain"]["grid"]["cell_width_m"] = json!(4.0);
    value["domain"]["grid"]["cell_height_m"] = json!(4.0);
    value["numerics"]["max_runtime_ms"] = json!(7);
    let calc =
        |v: &Value| estimate(&validate_study(&serde_json::to_vec(v).unwrap()).unwrap()).unwrap();
    // Fastest interior wave travels 2 m/s along each axis, giving a 0.5 s reference step.
    let e = calc(&value);
    assert_eq!((e.steps.low, e.reference_steps, e.steps.high), (4, 8, 16));
    assert_eq!(e.raw_field_bytes, 6 * 3 * 3 * 8);
    assert_eq!(e.runtime_limit_ms, Some(7));
    let warned = |e: &StudyEstimate| e.assumptions.iter().any(|a| a.contains("larger cells"));
    assert!(!warned(&e));
    value["conditions"]["initial"]["depth_m"] = json!(vec![0.0; 6]);
    let dry = calc(&value);
    assert_eq!(
        (dry.steps.low, dry.reference_steps, dry.steps.high),
        (2, 2, 2)
    );
    value["conditions"]["initial"]["depth_m"] = json!(vec![1.0; 6]);
    value["numerics"]["cfl"] = json!(1e-12);
    let capped = calc(&value);
    assert!(capped.reference_exceeds_step_budget && warned(&capped));
    assert_eq!(capped.reference_steps, 1_000_000);
    assert!(serde_json::to_vec(&capped).is_ok());
}

#[test]
fn a_level_beside_a_single_row_counts_its_direction() {
    let mut value: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    value["numerics"]["scheme"] = json!({"kind": "staggered"});
    value["numerics"]["cfl"] = json!(0.5);
    value["numerics"]["manning"]["zone_ids"] = json!([0, 0, 0]);
    value["domain"]["grid"]["rows"] = json!(1);
    for side in ["cell_width_m", "cell_height_m"] {
        value["domain"]["grid"][side] = json!(1.0);
    }
    value["domain"]["terrain"]["elevation_m"] = json!([0.0, 0.0, 0.0]);
    value["conditions"]["initial"] =
        json!({"depth_m": [1.0, 1.0, 1.0], "qx_m2_s": [0.0, 0.0, 0.0], "qy_m2_s": [0.0, 0.0, 0.0]});
    for edge in [1, 3] {
        value["conditions"]["boundaries"][edge]["end_index_exclusive"] = json!(1);
    }
    let steps = |value: &Value| {
        let study = validate_study(&serde_json::to_vec(value).unwrap()).unwrap();
        let estimate = estimate(&study).unwrap();
        (
            estimate.reference_steps,
            estimate.frames - 1,
            study.period_s(),
        )
    };
    let expected = |directions: f64, period: u32| {
        let rate = 2.0 * (directions / 3.0 * 9.81_f64).sqrt() / 0.5;
        (rate * f64::from(period)).ceil() as u64
    };
    let (alone, intervals, period) = steps(&value);
    assert_eq!(alone, expected(1.0, period) * intervals);
    value["conditions"]["boundaries"][0]["condition"] = json!({
        "kind": "hydraulic", "value": {"level": {"stage_m": {"constant": 1.0}}}
    });
    let (beside, ..) = steps(&value);
    assert_eq!(beside, expected(2.0, period) * intervals);
    // A level on one face of that side is enough.
    let mut level = value["conditions"]["boundaries"][0].clone();
    let mut wall = level.clone();
    level["end_index_exclusive"] = json!(1);
    wall["start_index"] = json!(1);
    wall["condition"] = json!({"kind": "wall"});
    let sides = value["conditions"]["boundaries"].as_array_mut().unwrap();
    sides[0] = level;
    sides.push(wall);
    let (portion, ..) = steps(&value);
    assert_eq!(portion, beside);
}

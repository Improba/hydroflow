use hydroflow_model::{
    coordinates::VerticalDatum,
    study::{FieldDimensions, Model, Study},
};
use serde_json::{Value, json};

#[path = "study/geometry.rs"]
mod geometry;

#[path = "study/hazard.rs"]
mod hazard;

#[path = "study/hydraulic.rs"]
mod hydraulic;

#[path = "study/refinement.rs"]
mod refinement;

const DUMMY: &str = include_str!("../examples/dummy.json");

fn dummy_document() -> Value {
    serde_json::from_str(DUMMY).unwrap()
}

fn assert_validation_error(pointer: &str, value: Value, message: &str) {
    let mut document = dummy_document();
    *document.pointer_mut(pointer).unwrap() = value;
    let study: Study = serde_json::from_value(document).unwrap();
    let error = study.validate().unwrap_err().to_string();
    assert!(error.contains(message), "{pointer}: {error}");
}

#[test]
fn example_is_resolved_and_round_trips() {
    let study: Study = serde_json::from_str(DUMMY).unwrap();
    study.validate().unwrap();
    assert_eq!(study.model, Model::Dummy);
    assert_eq!(study.domain.grid.cell_count(), 12);
    assert_eq!(study.step_count(), 4);
    assert_eq!(study.domain.projected_crs.epsg.get(), 2154);
    assert_eq!(serde_json::to_value(&study).unwrap(), dummy_document());
    assert_eq!(
        serde_json::from_str::<Study>(&serde_json::to_string(&study).unwrap()).unwrap(),
        study
    );
}

#[test]
fn structure_checks_versions_integer_bounds_and_nested_fields() {
    let mut version = dummy_document();
    version["schema_version"] = json!(2);
    let error = serde_json::from_value::<Study>(version).unwrap_err();
    assert!(error.to_string().contains("schema_version"), "{error}");

    for (pointer, value) in [
        ("/domain/projected_crs/epsg", json!(0)),
        ("/domain/projected_crs/epsg", json!(4_294_967_296_u64)),
        ("/domain/grid/columns", json!(4.0)),
        ("/domain/grid/cell_width_m", json!(0)),
        ("/domain/grid/cell_height_m", json!(-1)),
        ("/conditions/duration_s", json!("4")),
        ("/conditions/boundaries/0/start_index", json!(-1)),
        (
            "/conditions/start_time_utc",
            json!("2026-01-01T01:00:00+01:00"),
        ),
        ("/numerics/time_step_s", json!(0)),
        ("/numerics/warning/step", json!(0)),
        ("/outputs/fields/0/unit", json!("feet")),
        (
            "/outputs/fields/2/dimensions/vertical/elevation_m",
            Value::Null,
        ),
    ] {
        let mut document = dummy_document();
        *document.pointer_mut(pointer).unwrap() = value;
        assert!(
            serde_json::from_value::<Study>(document).is_err(),
            "{pointer}"
        );
    }

    for pointer in [
        "",
        "/domain",
        "/domain/projected_crs",
        "/domain/vertical_datum",
        "/domain/grid",
        "/domain/terrain",
        "/conditions",
        "/conditions/boundaries/0",
        "/conditions/boundaries/0/condition",
        "/numerics",
        "/numerics/warning",
        "/outputs",
        "/outputs/fields/0",
        "/outputs/fields/0/dimensions",
        "/outputs/fields/0/dimensions/vertical",
    ] {
        let mut document = dummy_document();
        document.pointer_mut(pointer).unwrap()["extra"] = json!(0);
        assert!(
            serde_json::from_value::<Study>(document).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn schedule_checks_duration_workload_output_interval_and_warning() {
    for (pointer, value, message) in [
        ("/numerics/time_step_s", json!(3), "conditions.duration_s"),
        ("/numerics/time_step_s", json!(5), "conditions.duration_s"),
        ("/conditions/duration_s", json!(100_001), "time steps"),
        ("/domain/grid/columns", json!(80_001), "grid cells"),
        ("/numerics/warning/step", json!(5), "numerics.warning.step"),
        ("/outputs/every_steps", json!(3), "outputs.every_steps"),
    ] {
        assert_validation_error(pointer, value, message);
    }

    let mut document = dummy_document();
    document["domain"]["grid"]["columns"] = json!(81);
    document["conditions"]["duration_s"] = json!(100_000);
    let study: Study = serde_json::from_value(document).unwrap();
    assert!(
        study
            .validate()
            .unwrap_err()
            .to_string()
            .contains("grid cells times time steps")
    );
}

#[test]
fn spatial_checks_cover_both_row_orders_and_the_grid_extent() {
    assert_validation_error(
        "/domain/grid/origin_corner",
        json!("south_west"),
        "origin_corner",
    );
    assert_validation_error("/domain/grid/cell_width_m", json!(1e308), "easting extent");
    assert_validation_error(
        "/domain/grid/cell_height_m",
        json!(1e-12),
        "northing extent",
    );

    let mut document = dummy_document();
    document["domain"]["grid"]["origin_corner"] = json!("south_west");
    document["domain"]["grid"]["row_order"] = json!("south_to_north");
    document["domain"]["grid"]["pixel_registration"] = json!("cell_centre");
    let study: Study = serde_json::from_value(document).unwrap();
    study.validate().unwrap();
}

#[test]
fn boundary_segments_partition_each_edge_in_storage_order() {
    assert_validation_error(
        "/conditions/boundaries/0/end_index_exclusive",
        json!(5),
        "north edge from 0 to 4",
    );
    assert_validation_error(
        "/conditions/boundaries/1/end_index_exclusive",
        json!(2),
        "east edge from 0 to 3",
    );

    let mut document = dummy_document();
    document["conditions"]["boundaries"][0]["end_index_exclusive"] = json!(2);
    let mut extra = document["conditions"]["boundaries"][0].clone();
    extra["start_index"] = json!(2);
    extra["end_index_exclusive"] = json!(4);
    document["conditions"]["boundaries"]
        .as_array_mut()
        .unwrap()
        .insert(0, extra);
    let study: Study = serde_json::from_value(document.clone()).unwrap();
    study.validate().unwrap();

    for invalid_start in [1, 3, 4] {
        document["conditions"]["boundaries"][0]["start_index"] = json!(invalid_start);
        let study: Study = serde_json::from_value(document.clone()).unwrap();
        assert!(
            study
                .validate()
                .unwrap_err()
                .to_string()
                .contains("north edge")
        );
    }
}

#[test]
fn fields_can_be_scalar_and_elevation_sampling_requires_a_known_datum() {
    assert_validation_error("/outputs/fields", json!([]), "at least one field");
    assert_validation_error(
        "/outputs/fields/1/name",
        json!("dummy_signal"),
        "distinct names",
    );
    assert_validation_error("/outputs/fields/0/unit", json!("m/s"), "unit must be 1");
    assert_validation_error("/outputs/fields/1/unit", json!("1"), "unit must be m/s");
    assert_validation_error(
        "/domain/vertical_datum",
        json!({"kind": "unknown"}),
        "requires a known domain.vertical_datum",
    );

    let mut document = dummy_document();
    document["domain"]["vertical_datum"] = json!({"kind": "unknown"});
    document["outputs"]["fields"] = json!([
        {"name": "dummy_signal", "unit": "1", "dimensions": {"kind": "scalar"}}
    ]);
    let study: Study = serde_json::from_value(document).unwrap();
    study.validate().unwrap();
    assert_eq!(study.domain.vertical_datum, VerticalDatum::Unknown);
    assert_eq!(
        study.outputs.fields[0].dimensions,
        FieldDimensions::Scalar {}
    );
}

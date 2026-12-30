use super::dummy_document;
use hydroflow_model::{
    contract::Finite,
    study::{Study, StudyPoint},
};
use serde_json::{Value, json};

fn point(easting: f64, northing: f64) -> StudyPoint {
    StudyPoint {
        easting_m: Finite::new(easting).unwrap(),
        northing_m: Finite::new(northing).unwrap(),
    }
}

fn geometry_document() -> Value {
    let mut document = dummy_document();
    document["domain"]["probes"] = json!([
        {"id": "bridge", "point": {"easting_m": 700000.25, "northing_m": 6600000.75}},
        {"id": "Bridge", "point": {"easting_m": 700010.25, "northing_m": 6599993.25}}
    ]);
    document["domain"]["sections"] = json!([
        {
            "id": "reach",
            "start": {"easting_m": 700000.25, "northing_m": 6600000.75},
            "end": {"easting_m": 700010.25, "northing_m": 6599993.25}
        },
        {
            "id": "east-bank",
            "start": {"easting_m": 700010.25, "northing_m": 6599993.25},
            "end": {"easting_m": 700010.25, "northing_m": 6600000.75}
        }
    ]);
    document
}

#[test]
fn optional_geometry_is_canonical_and_named_geometry_round_trips() {
    let mut empty = dummy_document();
    empty["domain"]["probes"] = json!([]);
    empty["domain"]["sections"] = json!([]);
    let study: Study = serde_json::from_value(empty).unwrap();
    study.validate().unwrap();
    assert_eq!(serde_json::to_value(study).unwrap(), dummy_document());

    let document = geometry_document();
    let study: Study = serde_json::from_value(document.clone()).unwrap();
    study.validate().unwrap();
    assert_eq!(serde_json::to_value(study).unwrap(), document);
}

#[test]
fn cell_coordinates_follow_registration_and_storage_order() {
    // Each registration describes the same physical rectangle. Rows alone reverse.
    for (row_order, corner, registration, origin, first_row, last_row) in [
        (
            "north_to_south",
            "north_west",
            "cell_corner",
            (700000.25, 6600000.75),
            0,
            2,
        ),
        (
            "north_to_south",
            "north_west",
            "cell_centre",
            (700001.50, 6599999.50),
            0,
            2,
        ),
        (
            "south_to_north",
            "south_west",
            "cell_corner",
            (700000.25, 6599993.25),
            2,
            0,
        ),
        (
            "south_to_north",
            "south_west",
            "cell_centre",
            (700001.50, 6599994.50),
            2,
            0,
        ),
    ] {
        let mut document = geometry_document();
        let grid = &mut document["domain"]["grid"];
        grid["row_order"] = json!(row_order);
        grid["origin_corner"] = json!(corner);
        grid["pixel_registration"] = json!(registration);
        grid["origin_easting_m"] = json!(origin.0);
        grid["origin_northing_m"] = json!(origin.1);
        let study: Study = serde_json::from_value(document).unwrap();
        study.validate().unwrap();
        let grid = &study.domain.grid;
        assert_eq!(
            grid.cell_at(point(700000.25, 6600000.75)),
            Some((first_row, 0))
        );
        assert_eq!(
            grid.cell_at(point(700010.25, 6599993.25)),
            Some((last_row, 3))
        );
        let internal_row = if first_row == 0 { 1 } else { 2 };
        assert_eq!(
            grid.cell_at(point(700002.75, 6599998.25)),
            Some((internal_row, 1))
        );
        for (x, y) in [
            (700000.25_f64.next_down(), 6600000.75),
            (700010.25_f64.next_up(), 6600000.75),
            (700000.25, 6599993.25_f64.next_down()),
            (700000.25, 6600000.75_f64.next_up()),
        ] {
            assert_eq!(grid.cell_at(point(x, y)), None);
        }
    }
}

#[test]
fn rejects_ambiguous_units_and_point_reference_metadata() {
    for (pointer, replacement) in [
        ("/domain/probes", Value::Null),
        ("/domain/sections", Value::Null),
        ("/domain/probes/0/id", json!(" ")),
        (
            "/domain/probes/0/point",
            json!({"easting_ft": 12, "northing_ft": 23}),
        ),
        (
            "/domain/probes/0/point",
            json!({"easting_m": 12, "northing_m": 23, "epsg": 4326}),
        ),
        ("/domain/sections/0/start/easting_m", json!("700000.25")),
    ] {
        let mut document = geometry_document();
        *document.pointer_mut(pointer).unwrap() = replacement;
        assert!(
            serde_json::from_value::<Study>(document).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn rejects_duplicate_ids_outside_coordinates_and_degenerate_sections() {
    for (pointer, replacement, expected) in [
        (
            "/domain/probes/1/id",
            json!("bridge"),
            "domain.probes[1].id duplicates geometry ID",
        ),
        (
            "/domain/sections/1/id",
            json!("bridge"),
            "domain.sections[1].id duplicates geometry ID",
        ),
        (
            "/domain/sections/1/id",
            json!("reach"),
            "domain.sections[1].id duplicates geometry ID",
        ),
        (
            "/domain/probes/0/point/easting_m",
            json!(700000.25_f64.next_down()),
            "domain.probes[0].point",
        ),
        (
            "/domain/sections/0/start/easting_m",
            json!(699999.0),
            "domain.sections[0].start",
        ),
        (
            "/domain/sections/1/end/northing_m",
            json!(6600000.75_f64.next_up()),
            "domain.sections[1].end",
        ),
        (
            "/domain/sections/0/end",
            json!({"easting_m": 700000.25, "northing_m": 6600000.75}),
            "finite positive length",
        ),
    ] {
        let mut document = geometry_document();
        *document.pointer_mut(pointer).unwrap() = replacement;
        let study: Study = serde_json::from_value(document).unwrap();
        let error = study.validate().unwrap_err().to_string();
        assert!(error.contains(expected), "{pointer}: {error}");
    }
}

#[test]
fn hydraulic_conversion_validates_geometry_without_changing_solver_input() {
    let input = include_str!("../../examples/hydraulic.json");
    let original: Study = serde_json::from_str(input).unwrap();
    let hydro = original.hydraulic_study().unwrap();
    let mut document: Value = serde_json::from_str(input).unwrap();
    let x = document["domain"]["grid"]["origin_easting_m"].clone();
    let y = document["domain"]["grid"]["origin_northing_m"].clone();
    document["domain"]["probes"] = json!([
        {"id": "grid-origin", "point": {"easting_m": x, "northing_m": y}}
    ]);
    let study: Study = serde_json::from_value(document.clone()).unwrap();
    assert_eq!(study.hydraulic_study().unwrap(), hydro);
    document["domain"]["probes"][0]["point"]["easting_m"] = json!(-1e100);
    let study: Study = serde_json::from_value(document).unwrap();
    let error = study.hydraulic_study().unwrap_err().to_string();
    assert!(error.contains("domain.probes[0].point"), "{error}");
}

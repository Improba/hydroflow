//! Fine zones, by the rules of docs/contracts/fine-zones.md.

#[path = "refinement/readers.rs"]
mod readers;

use hydroflow_model::study::Study;
use serde_json::{Value, json};

const WEST: f64 = 700_000.0;
const SOUTH: f64 = 6_600_000.0;

/// Eight columns and six rows of 4 m. The ground is flat but for a dry bank on the last column.
fn document() -> Value {
    let mut study: Value =
        serde_json::from_str(include_str!("../../examples/hydraulic.json")).unwrap();
    let (columns, rows) = (8, 6);
    let bank = |k: usize| k % columns == columns - 1;
    let values = |wet: f64, dry: f64| {
        (0..columns * rows)
            .map(|k| if bank(k) { dry } else { wet })
            .collect::<Vec<_>>()
    };
    let grid = &mut study["domain"]["grid"];
    grid["columns"] = json!(columns);
    grid["rows"] = json!(rows);
    grid["origin_easting_m"] = json!(WEST);
    grid["origin_northing_m"] = json!(SOUTH + 24.0);
    grid["cell_width_m"] = json!(4.0);
    grid["cell_height_m"] = json!(4.0);
    study["domain"]["terrain"]["elevation_m"] = json!(values(0.0, 2.0));
    study["conditions"]["initial"] = json!({
        "depth_m": values(1.0, 0.0),
        "qx_m2_s": values(0.5, 0.0),
        "qy_m2_s": values(0.0, 0.0),
    });
    for (edge, count) in [columns, rows, columns, rows].into_iter().enumerate() {
        study["conditions"]["boundaries"][edge]["end_index_exclusive"] = json!(count);
    }
    study["numerics"]["scheme"] = json!({"kind": "staggered"});
    study["numerics"]["manning"]["zone_ids"] = json!(vec![0; columns * rows]);
    study
}

fn zone(points: &[[f64; 2]], level: u32) -> Value {
    let outline: Vec<_> = points.iter().map(|[x, y]| [WEST + x, SOUTH + y]).collect();
    json!({"id": "Mill", "outline": outline, "level": level})
}

/// Inside the cell at column 3 and row 2 from the south.
const INSIDE: [[f64; 2]; 3] = [[13.0, 9.0], [15.0, 9.0], [15.0, 11.0]];

fn with(refinement: Value) -> Value {
    let mut study = document();
    study["domain"]["refinement"] = refinement;
    study
}

fn parse(document: Value) -> Study {
    serde_json::from_value(document).unwrap()
}

#[test]
fn a_zone_is_rounded_graded_and_reported() {
    let plain = parse(document());
    assert!(plain.hydraulic_study().unwrap().division.is_none());
    assert!(
        !serde_json::to_string(&plain)
            .unwrap()
            .contains("refinement")
    );

    let study = parse(with(json!({"zones": [zone(&INSIDE, 2)]})));
    study.validate().unwrap();
    let (hydraulic, report) = study.refined_study().unwrap();
    let report = report.unwrap();
    assert_eq!(report.zones[0].drawn_area_m2, 2.0);
    assert_eq!(report.zones[0].refined_area_m2, 16.0);
    assert_eq!(report.zones[0].cell_side_m, 1.0);
    // One cell in 16, its four neighbours in 4.
    assert_eq!((report.refined_cells, report.transition_cells), (1, 4));
    assert_eq!(report.transition_area_m2, 64.0);
    assert_eq!((report.starting_cells, report.computed_cells), (48, 75));
    assert_eq!(report.ground_sample_m, None);
    assert_eq!(report.initial_volume_change_m3, 0.0);
    let division = hydraulic.division.unwrap();
    let divided: Vec<_> = (0..48).filter(|&k| division.levels[k] > 0).collect();
    assert_eq!(divided, [11, 18, 19, 20, 27]);
    assert_eq!((division.levels[19], division.levels[18]), (2, 1));
    assert_eq!(hydraulic.h, plain.hydraulic_study().unwrap().h);
}

#[test]
fn a_finer_ground_keeps_the_level_and_tells_of_dry_hollows() {
    // The last two columns. Their grounds rise by 0.1 m from a half to the next.
    let points = [[25.0, 9.0], [31.0, 9.0], [31.0, 11.0], [25.0, 11.0]];
    let (rows, columns, divisions) = (3, 3, 2);
    let mut elevation = Vec::new();
    for _ in 0..rows * divisions {
        // Column 5, column 6, then the bank with a hollow below the water level of 1 m.
        elevation.extend([0.0, 0.0, -0.1, 0.1, 0.4, 3.6]);
    }
    let ground = json!({
        "first_row": 2, "first_column": 5, "rows": rows, "columns": columns,
        "divisions": divisions, "elevation_m": elevation,
    });
    let study = parse(with(json!({"zones": [zone(&points, 1)], "ground": ground})));
    let (hydraulic, report) = study.refined_study().unwrap();
    let (division, report) = (hydraulic.division.unwrap(), report.unwrap());
    let starts = division.starts([8, 6]);
    let (river, bank) = (2 * 8 + 6, 2 * 8 + 7);
    assert_eq!(
        division.bed[starts[river]..starts[river + 1]],
        [-0.1, 0.1, -0.1, 0.1]
    );
    for cell in starts[river]..starts[river + 1] {
        assert_eq!(division.bed[cell] + division.h[cell], 1.0);
        assert_eq!(division.qx[cell], 0.5 * division.h[cell]);
    }
    assert_eq!(division.h[starts[bank]..starts[bank + 1]], [0.0; 4]);
    assert_eq!(report.dry_cells_below_level, 2);
    assert_eq!(report.largest_depth_below_level_m, 0.6);
    assert_eq!(report.ground_sample_m, Some(2.0));
}

#[test]
fn what_a_divided_grid_does_not_support_is_refused() {
    let good = || with(json!({"zones": [zone(&INSIDE, 1)]}));
    parse(good()).validate().unwrap();
    type Change = fn(&mut Value);
    let changes: [(Change, &str); 13] = [
        (
            |s| s["numerics"]["scheme"] = json!({"kind": "second_order"}),
            "fine zones need numerics.scheme staggered",
        ),
        (
            |s| {
                s["domain"]["structures"] = json!([{
                    "id": "dyke", "line": [[WEST + 4.0, SOUTH], [WEST + 4.0, SOUTH + 24.0]],
                    "openings": [{"top_m": 0.5, "contraction": 0.61, "coefficient": 0.9}], "source": "Test",
                }]);
            },
            "fine zones do not support structures yet",
        ),
        (
            |s| s["numerics"]["threads"] = json!(2),
            "runs on one thread",
        ),
        (
            |s| s["domain"]["refinement"]["zones"] = json!([]),
            "needs at least one zone",
        ),
        (
            |s| s["domain"]["refinement"]["zones"][0]["level"] = json!(13),
            "needs a level from 1 to 12",
        ),
        (
            |s| s["domain"]["refinement"]["zones"][0]["level"] = json!(11),
            "more than 4000000",
        ),
        (
            |s| s["domain"]["refinement"]["zones"][0]["outline"][0][0] = json!(WEST - 1.0),
            "has point 0 outside the grid",
        ),
        (
            |s| {
                let outline = &mut s["domain"]["refinement"]["zones"][0]["outline"];
                outline.as_array_mut().unwrap().truncate(2);
            },
            "needs an outline of 3",
        ),
        (
            |s| {
                let bow = zone(&[[5.0, 5.0], [9.0, 9.0], [9.0, 5.0], [5.0, 9.0]], 1);
                s["domain"]["refinement"]["zones"][0] = bow;
            },
            "crosses, touches or repeats itself",
        ),
        (
            |s| {
                let zones = s["domain"]["refinement"]["zones"].as_array_mut().unwrap();
                zones.push(zones[0].clone());
            },
            "two zones named",
        ),
        (
            |s| s["domain"]["refinement"]["ground"] = ground(1, 1),
            "does not cover the divided cell",
        ),
        (
            |s| s["domain"]["refinement"]["ground"] = ground(8, 1),
            "ground goes beyond the grid",
        ),
        (
            |s| {
                s["domain"]["refinement"]["ground"] = ground(0, 8);
                s["domain"]["refinement"]["ground"]["elevation_m"] = json!([0.0]);
            },
            "ground needs 192 elevations, found 1",
        ),
    ];
    for (change, part) in changes {
        let mut study = good();
        change(&mut study);
        let why = parse(study).validate().unwrap_err().to_string();
        assert!(why.contains(part), "expected {part} in {why}");
    }
}

/// Ground of all rows over some columns, two samples along each cell side.
fn ground(first_column: u32, columns: u32) -> Value {
    json!({
        "first_row": 0, "first_column": first_column, "rows": 6, "columns": columns,
        "divisions": 2, "elevation_m": vec![0.0; (6 * columns * 4) as usize],
    })
}

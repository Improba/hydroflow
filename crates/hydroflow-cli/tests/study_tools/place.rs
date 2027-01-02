//! Maxima, arrival and durations read at one place of a run.

use super::*;

const LAKE: &str = include_str!("../../../hydroflow-model/examples/hydraulic.json");

/// Water released over a flat floor beside a cell of high ground that stays dry.
fn release() -> Value {
    let mut study: Value = serde_json::from_str(LAKE).unwrap();
    study["domain"]["terrain"]["elevation_m"] = json!([10.0, 10.0, 10.0, 10.0, 10.0, 90.0]);
    study["domain"]["probes"] = json!([
        {"id": "Mill", "point": place(&study, 0)},
    ]);
    study["conditions"]["initial"]["depth_m"] = json!([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.01, 0.9]});
    study
}

/// Middle of a cell of the study.
pub(super) fn place(study: &Value, cell: usize) -> Value {
    let grid = &study["domain"]["grid"];
    let read = |name: &str| grid[name].as_f64().unwrap();
    let columns = grid["columns"].as_u64().unwrap() as usize;
    assert_eq!(grid["pixel_registration"], "cell_corner");
    json!({
        "easting_m": read("origin_easting_m") + ((cell % columns) as f64 + 0.5) * read("cell_width_m"),
        "northing_m": read("origin_northing_m") - ((cell / columns) as f64 + 0.5) * read("cell_height_m"),
    })
}

fn at(workspace: &Workspace, id: &str, point: &Value) -> Output {
    let text = ["easting_m", "northing_m"].map(|axis| point[axis].to_string());
    workspace.in_root(&["at", id, &text[0], &text[1]])
}

#[test]
fn a_place_gives_its_maxima_and_how_long_it_was_flooded() {
    let workspace = Workspace::new();
    let study = release();
    fs::write(workspace.0.join("release.json"), study.to_string()).unwrap();
    let run = output_json(&workspace.in_root(&["run", "release.json"]), 0);
    let id = run_id(&run);

    // The release starts at 1 m and can only fall: its maximum is the initial state.
    let done = workspace.in_root(&["at", id, "Mill"]);
    let mill = output_json(&done, 0);
    assert_eq!(mill["probe"], "Mill");
    assert_eq!(mill["max_depth_m"], 1.0);
    assert_eq!(mill["max_level_m"], 11.0);
    assert_eq!(mill["max_depth_time_s"], 0.0);
    assert!(mill.get("maximum_note").is_none());
    let [low, high] = [0, 1].map(|k| &mill["thresholds"][k]);
    assert_eq!(
        (&low["depth_m"], &low["arrival_time_s"]),
        (&json!(0.01), &json!(0.0))
    );
    assert_eq!(
        (&low["duration_s"], &low["open_at_end"]),
        (&json!(4.0), &json!(true))
    );
    let over = high["duration_s"].as_f64().unwrap();
    assert!(
        over > 0.0 && over < 4.0 && high["open_at_end"] == false,
        "{high}"
    );
    assert!(stderr(&done).contains("still above at the end"), "{done:?}");

    // The same cell by its position, and a neighbour that the water reaches later.
    let same = output_json(&at(&workspace, id, &place(&study, 0)), 0);
    assert_eq!(same["thresholds"], mill["thresholds"]);
    let next = output_json(&at(&workspace, id, &place(&study, 1)), 0);
    assert!(next["thresholds"][0]["arrival_time_s"].as_f64().unwrap() > 0.0);
    let rest = next["thresholds"][1].as_object().unwrap();
    assert!(!rest.contains_key("arrival_time_s"), "{rest:?}");

    // The neighbour was deepest when the run ended. Mill only fell.
    assert_eq!(next["max_depth_time_s"], next["elapsed_s"]);
    let last = next["at_end_note"].as_str().unwrap();
    assert!(last.contains("reached at the end of the run"), "{last}");
    assert!(mill.get("at_end_note").is_none());

    let dry = at(&workspace, id, &place(&study, 5));
    assert!(output_json(&dry, 0).get("max_depth_m").is_none());
    assert!(stderr(&dry).contains("never"), "{dry:?}");
    diagnostic(
        &workspace.in_root(&["at", id, "0", "0"]),
        1,
        "outside the grid",
    );
    diagnostic(
        &workspace.in_root(&["at", id, "Inn"]),
        1,
        "Declared probes: Mill",
    );
}

#[test]
fn a_place_in_a_divided_cell_says_what_its_values_rest_on() {
    let workspace = Workspace::new();
    let mut study = fine_zones::study();
    fs::write(workspace.0.join("plain.json"), study.to_string()).unwrap();
    let plain = output_json(&workspace.in_root(&["run", "plain.json"]), 0);
    diagnostic(
        &workspace.in_root(&["at", run_id(&plain), "Mill"]),
        5,
        "no outputs.hazard, so its maximum maps",
    );

    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.05]});
    fs::write(workspace.0.join("zone.json"), study.to_string()).unwrap();
    let run = output_json(&workspace.in_root(&["run", "zone.json"]), 0);
    let id = run_id(&run);
    let mill = workspace.in_root(&["at", id, "Mill"]);
    assert!(stderr(&mill).contains("rest on means"), "{mill:?}");
    assert!(stderr(&mill).contains("steep wave"), "{mill:?}");
    let mill = output_json(&mill, 0);
    assert_eq!(mill["divided_cell"], true);
    let maps = output_json(&workspace.in_root(&["export", "hazard", id, "maps"]), 0);
    assert!(maps["maximum_note"].as_str().unwrap().contains("too high"));
    assert_eq!(maps["maximum_note"], mill["maximum_note"]);
    // The same level as the map: the mean over the fine cells, apart from ground plus mean depth.
    let level = mill["max_level_m"].as_f64().unwrap();
    output_json(
        &workspace.in_root(&["export", "refined", id, "fine.csv"]),
        0,
    );
    let table = fs::read_to_string(workspace.0.join("fine.csv")).unwrap();
    let centre = ["easting_m", "northing_m"].map(|axis| mill["cell"][axis].as_f64().unwrap());
    let levels: Vec<f64> = (table.lines().skip(1))
        .map(|line| line.split(',').map(|v| v.parse().unwrap()).collect())
        .filter(|row: &Vec<f64>| (0..2).all(|axis| (row[axis] - centre[axis]).abs() < 2.0))
        .filter(|row| row[5] > 1e-6)
        .map(|row| row[4] + row[5])
        .collect();
    let mean = levels.iter().sum::<f64>() / levels.len() as f64;
    assert!((level - mean).abs() < 1e-9, "{level} {mean}");

    let far = workspace.in_root(&["at", id, "Far"]);
    assert!(!stderr(&far).contains("rest on means"));
    assert_eq!(output_json(&far, 0)["divided_cell"], false);
}

/// The highest level of a divided cell averages fine cells that peaked at different times, some of
/// them before the end. Only its mean depth is greatest at the last instant.
#[test]
fn the_end_of_a_run_dates_only_the_mean_depth_of_a_divided_cell() {
    let workspace = Workspace::new();
    let mut study = release();
    study["domain"]["grid"]["cell_height_m"] = json!(5.0);
    study["domain"]["terrain"]["elevation_m"] = json!([0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let (west, north) = (700_005.5, 6_600_000.5);
    study["domain"]["refinement"] = json!({"zones": [{"id": "Fine", "level": 2, "outline": [
        [west, north], [west + 4.5, north], [west + 4.5, north - 4.5], [west, north - 4.5]]}]});
    study["numerics"]["scheme"] = json!({"kind": "staggered"});
    study["conditions"]["duration_s"] = json!(2);
    fs::write(workspace.0.join("divided.json"), study.to_string()).unwrap();
    let run = output_json(&workspace.in_root(&["run", "divided.json"]), 0);
    let read = output_json(&at(&workspace, run_id(&run), &place(&study, 1)), 0);
    assert_eq!(read["divided_cell"], true);
    assert_eq!(read["max_depth_time_s"], read["elapsed_s"]);
    let note = read["at_end_note"].as_str().unwrap();
    assert!(note.contains("greatest mean water depth"), "{note}");
}

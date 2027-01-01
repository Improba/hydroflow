//! A side that holds several conditions, from the study file to its water balance.

use super::*;

const SIDE: f64 = 2.0;
const ROWS: usize = 12;
const COLUMNS: usize = 16;

fn signal(value: f64) -> Value {
    json!({"constant": value})
}

/// From north to south along the west edge: a wall, an inflow, a wall, a level and a free outflow.
fn study(zone: bool) -> Value {
    let mut study: Value = serde_json::from_str(include_str!(
        "../../../hydroflow-model/examples/hydraulic.json"
    ))
    .unwrap();
    let cells = ROWS * COLUMNS;
    let grid = &mut study["domain"]["grid"];
    grid["columns"] = json!(COLUMNS);
    grid["rows"] = json!(ROWS);
    grid["cell_width_m"] = json!(SIDE);
    grid["cell_height_m"] = json!(SIDE);
    let corner = ["origin_easting_m", "origin_northing_m"].map(|k| grid[k].as_f64().unwrap());
    study["domain"]["terrain"]["elevation_m"] = json!(vec![0.0; cells]);
    study["domain"]["probes"] = json!([]);
    if zone {
        let outline = [[1.0, -6.0], [7.0, -6.0], [7.0, -19.0], [1.0, -19.0]]
            .map(|[x, y]| [corner[0] + x, corner[1] + y]);
        study["domain"]["refinement"] =
            json!({"zones": [{"id": "Side", "level": 1, "outline": outline}]});
    }
    let still = vec![0.0; cells];
    study["conditions"]["duration_s"] = json!(20);
    study["conditions"]["initial"] =
        json!({"depth_m": vec![1.0; cells], "qx_m2_s": still, "qy_m2_s": still});
    let wall = json!({"kind": "wall"});
    let hydraulic = |value: Value| json!({"kind": "hydraulic", "value": value});
    let segment = |edge: &str, start: usize, end: usize, condition: &Value| json!({"edge": edge, "start_index": start, "end_index_exclusive": end, "condition": condition});
    study["conditions"]["boundaries"] = json!([
        segment("north", 0, COLUMNS, &wall),
        segment("east", 0, ROWS, &wall),
        segment("south", 0, COLUMNS, &wall),
        segment("west", 0, 2, &wall),
        segment(
            "west",
            2,
            5,
            &hydraulic(json!({"discharge": {"inflow_m2_s": signal(0.25)}}))
        ),
        segment("west", 5, 7, &wall),
        segment(
            "west",
            7,
            10,
            &hydraulic(json!({"level": {"stage_m": signal(0.8)}}))
        ),
        segment("west", 10, 12, &hydraulic(json!("outflow"))),
    ]);
    study["numerics"]["scheme"] = json!({"kind": "staggered"});
    study["numerics"]["manning"]["zone_ids"] = json!(vec![0; cells]);
    study["outputs"]["every_steps"] = json!(10);
    study
}

#[test]
fn a_side_with_several_conditions_runs_from_its_file_to_its_balance() {
    let workspace = Workspace::new();
    for zone in [false, true] {
        fs::write(workspace.0.join("study.json"), study(zone).to_string()).unwrap();
        for command in ["validate", "estimate"] {
            let done = workspace.execute(&[command, "study.json"]);
            assert!(done.status.success(), "{command}: {done:?}");
        }
        let manifest = output_json(&workspace.in_root(&["run", "study.json"]), 0);
        assert_eq!(manifest["state"], "completed");
        let read = |name: &str| manifest["diagnostics"][name].as_f64().unwrap();
        assert!(read("relative_residual").abs() <= 1e-12);
        // Three faces of 2 m bring 0.25 m2/s for 20 s. The level stays below the lake.
        let brought = read("inflow_m3");
        assert!((brought / 30.0 - 1.0).abs() <= 1e-12, "{brought}");
        assert!(read("outflow_m3") > 10.0);
        // Water leaves over the level and the free side. A wall parts the inflow from them.
        assert!(!manifest["warnings"].to_string().contains("beside water"));
        let mut beside = study(zone);
        beside["conditions"]["boundaries"][5]["condition"] =
            beside["conditions"]["boundaries"][4]["condition"].clone();
        fs::write(workspace.0.join("beside.json"), beside.to_string()).unwrap();
        let manifest = output_json(&workspace.in_root(&["run", "beside.json"]), 0);
        let warnings = manifest["warnings"].to_string();
        assert!(
            warnings.contains("on the west side, segments 3 and 4 from the north, t="),
            "{warnings}"
        );
    }
    let mut stopped = study(false);
    stopped["conditions"]["boundaries"][4]["condition"]["value"] = json!({"discharge": {
        "inflow_m2_s": {"series": {"interpolation": "hold", "samples": [
            {"time_s": 0.0, "value": 0.25}, {"time_s": 5.0, "value": 0.0},
        ]}},
    }});
    fs::write(workspace.0.join("stopped.json"), stopped.to_string()).unwrap();
    diagnostic(
        &workspace.execute(&["validate", "stopped.json"]),
        3,
        "must be greater than 0. A discharge cannot stop, even for a while: use wall",
    );
    let mut river = study(false);
    river["conditions"]["boundaries"][4]["condition"]["value"] =
        json!({"level": {"stage_m": signal(2.0), "tangent_m_s": signal(0.1)}});
    fs::write(workspace.0.join("river.json"), river.to_string()).unwrap();
    diagnostic(
        &workspace.execute(&["validate", "river.json"]),
        3,
        "boundaries.west.segments[1] with a nonzero tangent_m_s",
    );
}

/// A river by three faces of the west, and its normal depth on the whole east.
#[test]
fn a_river_runs_from_its_file_to_its_warnings() {
    let workspace = Workspace::new();
    for zone in [false, true] {
        let with = |river: Value| {
            let mut study = study(zone);
            let sides = &mut study["conditions"]["boundaries"];
            sides[1]["condition"] =
                json!({"kind": "hydraulic", "value": {"normal_depth": {"slope": 0.001}}});
            sides[4]["condition"]["value"] = json!({"river_inflow": river});
            sides[7]["condition"] = json!({"kind": "wall"});

            study
        };
        let rising = json!({"series": {"interpolation": "linear", "samples": [
            {"time_s": 0.0, "value": 0.0}, {"time_s": 10.0, "value": 3.0},
        ]}});
        let bare = with(json!({"discharge_m3_s": rising}));
        fs::write(workspace.0.join("river.json"), bare.to_string()).unwrap();
        let missing = "No river slope given, west side, segment 2 from the north: the critical";
        for command in ["validate", "estimate"] {
            let done = workspace.execute(&[command, "river.json"]);
            assert!(done.status.success(), "{command}: {done:?}");
            let told = String::from_utf8_lossy(&done.stdout).contains(missing);
            assert!(command != "estimate" || told, "{done:?}");
        }
        let manifest = output_json(&workspace.in_root(&["run", "river.json"]), 0);
        assert_eq!(manifest["state"], "completed");
        assert!(
            manifest["warnings"][0]
                .as_str()
                .unwrap()
                .starts_with(missing)
        );
        let read = |name: &str| manifest["diagnostics"][name].as_f64().unwrap();
        assert!((read("inflow_m3") / 45.0 - 1.0).abs() <= 1e-12);
        assert!(read("outflow_m3") > 0.0 && read("relative_residual").abs() <= 1e-12);

        let steep = with(json!({"discharge_m3_s": signal(3.0), "slope": 0.5}));
        fs::write(workspace.0.join("steep.json"), steep.to_string()).unwrap();
        let manifest = output_json(&workspace.in_root(&["run", "steep.json"]), 0);
        let first = manifest["warnings"][0].as_str().unwrap();
        assert!(first.starts_with("Torrent by the river slope given, west side"));
        let mut other = steep.clone();
        other["numerics"]["scheme"] = json!({"kind": "first_order"});
        other["domain"]
            .as_object_mut()
            .unwrap()
            .remove("refinement");
        fs::write(workspace.0.join("other.json"), other.to_string()).unwrap();
        diagnostic(
            &workspace.execute(&["validate", "other.json"]),
            3,
            "river_inflow.slope serves with scheme staggered only",
        );
    }
}

/// A torrent by three faces of the west and the level of a river on the whole east. A level that
/// rises drowns the torrent.
#[test]
fn a_torrent_runs_until_it_drowns() {
    let workspace = Workspace::new();
    for zone in [false, true] {
        let with = |stage: f64| {
            let mut study = study(zone);
            let sides = &mut study["conditions"]["boundaries"];
            sides[1]["condition"] =
                json!({"kind": "hydraulic", "value": {"river_level": {"stage_m": signal(stage)}}});
            sides[4]["condition"]["value"] = json!({"supercritical_inflow": {
                "depth_m": signal(0.25), "inflow_m2_s": signal(2.0),
            }});
            sides[6]["condition"] = json!({"kind": "wall"});
            sides[7]["condition"] = json!({"kind": "wall"});
            let cells = ROWS * COLUMNS;
            study["conditions"]["initial"]["depth_m"] = json!(vec![0.2; cells]);
            study
        };
        fs::write(workspace.0.join("torrent.json"), with(0.1).to_string()).unwrap();
        let manifest = output_json(&workspace.in_root(&["run", "torrent.json"]), 0);
        let read = |name: &str| manifest["diagnostics"][name].as_f64().unwrap();
        assert!((read("inflow_m3") / 240.0 - 1.0).abs() <= 1e-12);
        assert!(read("relative_residual").abs() <= 1e-12);

        fs::write(workspace.0.join("drowned.json"), with(3.0).to_string()).unwrap();
        let done = workspace.in_root(&["run", "drowned.json"]);
        assert!(!done.status.success());
        let manifest: Value = serde_json::from_slice(&done.stdout).unwrap();
        let warnings: Vec<_> = (manifest["warnings"].as_array().unwrap().iter())
            .map(|warning| warning.as_str().unwrap())
            .collect();
        let [.., failed, cause] = warnings[..] else {
            panic!("{warnings:?}");
        };
        assert!(failed.starts_with("Hydraulic calculation failed at t="));
        assert!(
            cause.starts_with("Drowned inlet, west side, cell "),
            "{cause}"
        );
        assert!(cause.contains("conjugate depth 1.6854 m."), "{cause}");
        assert!(cause.ends_with("Use river_inflow or move the inlet."));

        let mut slow = with(0.1);
        slow["conditions"]["boundaries"][4]["condition"]["value"]["supercritical_inflow"]["depth_m"] =
            signal(0.9);
        fs::write(workspace.0.join("slow.json"), slow.to_string()).unwrap();
        diagnostic(
            &workspace.execute(&["validate", "slow.json"]),
            3,
            "boundaries.west.segments[1].supercritical_inflow above the critical discharge",
        );
    }
}

//! Readers of a run whose grid is divided in places.

use std::io::Read;

use hydroflow_app::{
    Application, estimate,
    export::{
        ExportInput, ExportKind,
        readings::{ProfileInput, sample_profile, sample_series},
    },
    validate_study,
};

use sha2::{Digest, Sha256};

use super::*;

const WEST: f64 = 700_000.0;
const SOUTH: f64 = 6_600_000.0;

/// A lake at 1 m over three by three cells of 4 m. The middle one is divided in four, with these
/// grounds from south to north then west to east.
fn lake(middle: [f64; 4]) -> Value {
    let mut study: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    study["domain"]["grid"] = json!({
        "columns": 3, "rows": 3, "origin_easting_m": WEST, "origin_northing_m": SOUTH + 12.0,
        "origin_corner": "north_west", "pixel_registration": "cell_corner",
        "axis_order": "easting_northing", "row_order": "north_to_south",
        "cell_width_m": 4.0, "cell_height_m": 4.0, "missing_data": "reject",
    });
    study["domain"]["terrain"]["elevation_m"] = json!(vec![0.0; 9]);
    let outline = [[5.0, 5.0], [7.0, 5.0], [7.0, 7.0]].map(|[x, y]| [WEST + x, SOUTH + y]);
    let [south_west, south_east, north_west, north_east] = middle;
    study["domain"]["refinement"] = json!({
        "zones": [{"id": "Mill", "level": 1, "outline": outline}],
        "ground": {
            "first_row": 1, "first_column": 1, "rows": 1, "columns": 1, "divisions": 2,
            "elevation_m": [north_west, north_east, south_west, south_east],
        },
    });
    study["conditions"]["initial"] =
        json!({"depth_m": vec![1.0; 9], "qx_m2_s": vec![0.0; 9], "qy_m2_s": vec![0.0; 9]});
    for edge in 0..4 {
        study["conditions"]["boundaries"][edge]["end_index_exclusive"] = json!(3);
    }
    study["numerics"]["scheme"] = json!({"kind": "staggered"});
    study["numerics"]["manning"]["zone_ids"] = json!(vec![0; 9]);
    study["outputs"]["hazard"] = json!({"depth_thresholds_m": [0.1]});
    study
}

fn run(app: &Application, study: &Value) -> RunId {
    let study = validate_study(&serde_json::to_vec(study).unwrap()).unwrap();
    let id = app.launch(&study, LaunchPolicy::Fresh).unwrap();
    let manifest = app.wait(&id, Duration::from_secs(30)).unwrap();
    assert_eq!(manifest.state, RunState::Completed);
    id
}

/// Surface of the three cells along the middle row at the last saved instant.
fn surfaces(archive: &RunArchive) -> Vec<Option<f64>> {
    let input: ProfileInput = serde_json::from_value(json!({
        "target": "segment", "frame_index": 2,
        "start": {"easting_m": WEST, "northing_m": SOUTH + 6.0},
        "end": {"easting_m": WEST + 12.0, "northing_m": SOUTH + 6.0},
    }))
    .unwrap();
    let profile = sample_profile(archive, &input).unwrap();
    (profile.spans.iter())
        .map(|span| span.surface_m.map(|level| level.get()))
        .collect()
}

#[test]
fn the_level_of_a_divided_cell_is_that_of_its_wet_fine_cells() {
    // Half the cell on a step, then one and two fine cells above the water.
    for middle in [
        [0.5, 0.5, 0.0, 0.0],
        [0.5, 2.0, 0.0, 0.0],
        [2.0, 2.0, 0.0, 0.0],
    ] {
        let root = TestRoot::new();
        let app = root.app();
        let id = run(&app, &lake(middle));
        let archive = RunArchive::open(&root.0.join(id.as_str())).unwrap();
        assert_eq!(surfaces(&archive), [Some(1.0); 3], "{middle:?}");

        let maps = app.export_hazard(&id, &root.0.join("maps")).unwrap();
        for map in maps.rasters {
            let basis = match map.quantity {
                "max_level" => "divided cells: mean of the highest levels of the fine cells",
                _ => "divided cells: from means",
            };
            assert_eq!(map.divided_cells, Some(basis));
            let raster = fs::read(root.0.join("maps").join(map.file)).unwrap();
            let said = basis.as_bytes();
            assert!(raster.windows(said.len()).any(|bytes| bytes == said));
        }
        let level = fs::read(root.0.join("maps/max_level.tif")).unwrap();
        // The raster holds its nine values of 1 m one after the other.
        let values = 1.0_f64.to_le_bytes().repeat(9);
        assert!(
            level.windows(values.len()).any(|bytes| bytes == values),
            "{middle:?}"
        );
    }
}

#[test]
fn a_section_that_meets_a_divided_cell_says_that_it_rests_on_means() {
    // The south half of the middle cell is dry and its north half carries all the water.
    let mut study = lake([2.0, 2.0, 0.0, 0.0]);
    study["conditions"]["initial"]["qx_m2_s"] = json!(vec![1.0; 9]);
    let point = |x: f64, y: f64| json!({"easting_m": WEST + x, "northing_m": SOUTH + y});
    let line = |id: &str, x: f64, y: f64| json!({"id": id, "start": point(x, y), "end": point(x, y + 2.0)});
    let away = line("Away", 2.0, 4.0);
    study["domain"]["sections"] = json!([line("Dry", 6.0, 4.0), line("Wet", 6.0, 6.0), away]);
    let root = TestRoot::new();
    let app = root.app();
    let id = run(&app, &study);
    let archive = RunArchive::open(&root.0.join(id.as_str())).unwrap();

    let export = ExportInput {
        run_id: id.clone(),
        kind: ExportKind::Series,
    };
    let export = app.export(&export).unwrap();
    let mut csv = String::new();
    let (_, mut file) = app.open_export(&id, &export.sha256).unwrap();
    file.read_to_string(&mut csv).unwrap();
    for (name, divided) in [("Dry", true), ("Wet", true), ("Away", false)] {
        let input = serde_json::from_value(json!({"target": "section", "id": name})).unwrap();
        let series = serde_json::to_value(sample_series(&archive, &input).unwrap()).unwrap();
        // The mean of the study cell, where the fine cells carry 0 and 2 m3/s.
        let first = series["data"]["samples"][0]["discharge_m3_s"]
            .as_f64()
            .unwrap();
        assert_eq!(first.abs(), 2.0 * if divided { 0.5 } else { 1.0 }, "{name}");
        let note = series["data"]["note"].as_str();
        assert_eq!(note.is_some(), divided, "{name}");
        assert!(note.is_none_or(|note| note.contains("Extend the section")));
        let rows: Vec<_> = (csv.lines())
            .filter(|row| row.contains(&format!(",section,\"{name}\",")))
            .collect();
        assert!(
            rows.len() == 3
                && rows
                    .iter()
                    .all(|row| row.contains("left_normal_cell_integral")),
            "{rows:?}"
        );
    }
    let warned = |id: &RunId| {
        let archive = RunArchive::open(&root.0.join(id.as_str())).unwrap();
        (archive.manifest().warnings.iter())
            .any(|warning| warning.as_str().contains("of 3 sections"))
    };
    assert!(warned(&id));
    let moved = [("Dry", 2.0), ("Wet", 10.0), ("Away", 2.0)];
    study["domain"]["sections"] = moved.iter().map(|(id, x)| line(id, *x, 4.0)).collect();
    assert!(!warned(&run(&app, &study)));
}

#[test]
fn an_archive_without_the_stored_level_gives_none_for_a_divided_cell() {
    let root = TestRoot::new();
    let id = run(&root.app(), &lake([0.5, 0.5, 0.0, 0.0]));
    let path = root.0.join(id.as_str());
    // As written before the level was stored.
    fs::remove_dir_all(path.join("fields/divided_level")).unwrap();
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(path.join("manifest.json")).unwrap()).unwrap();
    let artefacts = manifest["artefacts"].as_array_mut().unwrap();
    artefacts.retain(|entry| !entry["path"].as_str().unwrap().contains("divided_level"));
    let bytes: u64 = (artefacts.iter())
        .filter(|entry| entry["kind"] == "field")
        .map(|entry| entry["size_bytes"].as_u64().unwrap())
        .sum();
    manifest["resources"]["field_bytes"] = json!(bytes);
    fs::write(path.join("manifest.json"), manifest.to_string()).unwrap();
    let archive = RunArchive::open(&path).unwrap();
    assert_eq!(surfaces(&archive), [Some(1.0), None, Some(1.0)]);
}

#[test]
fn a_comparison_says_that_it_reads_means() {
    let root = TestRoot::new();
    let app = root.app();
    let left = run(&app, &lake([0.5, 0.5, 0.0, 0.0]));
    let right = run(&app, &lake([0.0, 0.0, 0.5, 0.5]));
    let comparison = app.compare(&left, &right).unwrap();
    for variable in &comparison.variables {
        assert_eq!(variable.max_absolute_difference, 0.0);
    }
    let note = comparison.note.unwrap();
    assert!(note.contains("means over each study cell"), "{note}");

    let mut plain = lake([0.0; 4]);
    plain["domain"]
        .as_object_mut()
        .unwrap()
        .remove("refinement");
    let plain = run(&app, &plain);
    assert_eq!(app.compare(&plain, &plain).unwrap().note, None);
    assert!(app.compare(&plain, &left).unwrap().note.is_some());
}

#[test]
fn a_moved_ground_is_a_changed_assumption() {
    let root = TestRoot::new();
    let app = root.app();
    // Two columns of ground under a zone that touches the middle one only.
    let mut study = lake([0.0; 4]);
    let ground = &mut study["domain"]["refinement"]["ground"];
    ground["columns"] = json!(2);
    ground["elevation_m"] = json!([0.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.5, 0.5]);
    let before = serde_json::to_vec(&study).unwrap();
    study["domain"]["refinement"]["ground"]["first_column"] = json!(0);
    let after = serde_json::to_vec(&study).unwrap();
    let plan = Operation::Launch
        .preview(&app, &after, Some(&before))
        .unwrap();
    let change = &plan["changed_assumptions"]["changes"]["domain.refinement.ground"];
    assert_eq!(change["before"]["first_column"], 1);
    assert_eq!(change["after"]["first_column"], 0);
    assert_eq!(change["before"]["sha256"], change["after"]["sha256"]);
}

#[test]
fn the_estimate_names_the_cells_and_the_measurements_that_it_uses() {
    let said = |study: &Value| {
        let study = validate_study(&serde_json::to_vec(study).unwrap()).unwrap();
        estimate(&study).unwrap()
    };
    let mut study = lake([0.0; 4]);
    study["domain"]["refinement"]
        .as_object_mut()
        .unwrap()
        .remove("ground");
    let zones = study["domain"]["refinement"]["zones"]
        .as_array_mut()
        .unwrap();
    let mut finer = zones[0].clone();
    finer["id"] = json!("Finer");
    finer["level"] = json!(2);
    zones.push(finer);
    let told = said(&study);
    let text = told.assumptions.join("\n");
    assert!(
        text.contains("Level 1 asks for cells of 2 m. A finer zone or a transition divides 1 of these study cells further, down to 1 m"),
        "{text}"
    );
    assert!(text.contains("Level 2 gives cells of 1 m"), "{text}");
    assert!(text.contains("rates measured on divided grids"), "{text}");
    assert!(!text.contains("D1 thread counts"), "{text}");

    // The level of the divided cells is stored beside the three fields.
    assert_eq!(told.chunks, 4 * told.frames);
    study["domain"]
        .as_object_mut()
        .unwrap()
        .remove("refinement");
    let told = said(&study);
    assert_eq!(told.chunks, 3 * told.frames);
    assert!(told.assumptions.join("\n").contains("D1 thread counts"));
}

/// A river over steps, with a discharge, a level, a probe and hazard maps. No
/// roughness: its power comes from the mathematics library of the machine.
fn whole_river(scheme: &str) -> Value {
    let (columns, rows) = (12_usize, 8_usize);
    let mut study = lake([0.0; 4]);
    study["domain"]
        .as_object_mut()
        .unwrap()
        .remove("refinement");
    study["domain"]["grid"]["columns"] = json!(columns);
    study["domain"]["grid"]["rows"] = json!(rows);
    let bed: Vec<_> = (0..columns * rows)
        .map(|k| {
            let (row, column) = (k / columns, k % columns);
            // Banks stand dry away from the ends of the river.
            let high = usize::from((2..10).contains(&column));
            let bank = (high * (2 * row).abs_diff(7)) as f64 / 8.0;
            bank + 0.0625 * ((row * 5 + column * 3) % 7) as f64
        })
        .collect();
    let depth: Vec<_> = (bed.iter()).map(|bed| f64::max(0.75 - bed, 0.0)).collect();
    study["domain"]["terrain"]["elevation_m"] = json!(bed);
    study["domain"]["probes"] = json!([
        {"id": "Mill", "point": {"easting_m": WEST + 20.0, "northing_m": SOUTH - 4.0}}
    ]);
    let still = vec![0.0; columns * rows];
    study["conditions"]["duration_s"] = json!(20);
    study["conditions"]["initial"] = json!({"depth_m": depth, "qx_m2_s": still, "qy_m2_s": still});
    let sides = [
        json!({"kind": "wall"}),
        json!({"kind": "hydraulic", "value": {"level": {"stage_m": {"constant": 0.625}}}}),
        json!({"kind": "wall"}),
        json!({"kind": "hydraulic", "value": {"discharge": {"inflow_m2_s": {"constant": 0.25}}}}),
    ];
    for (edge, condition) in sides.into_iter().enumerate() {
        let side = &mut study["conditions"]["boundaries"][edge];
        side["end_index_exclusive"] = json!([columns, rows][edge % 2]);
        side["condition"] = condition;
    }
    let numerics = study["numerics"].as_object_mut().unwrap();
    numerics.remove("manning");
    numerics.insert("cfl".into(), json!(0.5));
    numerics.insert("scheme".into(), json!({"kind": scheme}));
    study["outputs"]["every_steps"] = json!(10);
    study
}

#[test]
fn a_study_without_zones_keeps_the_bytes_of_the_program_before_them() {
    // Digests of the same studies run by the program built from commit 84b3eff, the last one
    // without fine zones. Each covers the path and the SHA-256 of every file of the run.
    for (scheme, before) in [
        (
            "first_order",
            "fda645a4ff2a6547beff9c83f582ef4ab6fdb0102fb6de359a6a15c7c52af3fd",
        ),
        (
            "second_order",
            "79696cb5f122a94445d007d512cda23bfd6d09c8b27cf506328892b2e063e4cb",
        ),
        (
            "staggered",
            "ee645234b2aebba722bf0d52f29c2ee7bae6d58651595fe7a76af4b3291251a4",
        ),
    ] {
        let root = TestRoot::new();
        let study = whole_river(scheme);
        let id = run(&root.app(), &study);
        let archive = RunArchive::open(&root.0.join(id.as_str())).unwrap();
        let files: String = (archive.manifest().artefacts.iter())
            .map(|entry| match entry.path.as_str() {
                path @ "events.jsonl" => {
                    format!("{path} {}\n", former_events(&root, id.as_str(), scheme))
                }
                path => format!("{path} {}\n", entry.sha256.as_str()),
            })
            .collect();
        let digest = format!("{:x}", Sha256::digest(&files));
        assert_eq!(digest, before, "{scheme}\n{files}");
    }
}

/// SHA-256 of the events without the warnings that came later: no friction, and inflow that touches
/// outflow. The level at the exit of this river calls for the second with the staggered scheme only.
fn former_events(root: &TestRoot, id: &str, scheme: &str) -> String {
    let events = std::fs::read_to_string(root.0.join(id).join("events.jsonl")).unwrap();
    let recent = |line: &&str| {
        line.contains("Water entered beside water leaving")
            || line.contains("Speed along the side can be wrong there")
            || line.contains("No friction:")
    };
    let (added, former): (Vec<_>, Vec<_>) = events.split_inclusive('\n').partition(recent);
    assert_eq!(added.len(), if scheme == "staggered" { 3 } else { 1 });
    format!("{:x}", Sha256::digest(former.concat()))
}

fn estimated(study: &Value) -> Value {
    let study = validate_study(&serde_json::to_vec(study).unwrap()).unwrap();
    serde_json::to_value(estimate(&study).unwrap()).unwrap()
}

/// Water held in the west of a flat channel of 24 by 3 cells of 4 m, and a zone of level 1 on
/// three dry cells further east.
fn dam_above_a_zone() -> Value {
    let (columns, rows) = (24, 3);
    let mut study = lake([0.0; 4]);
    study["domain"]["grid"]["columns"] = json!(columns);
    study["domain"]["terrain"]["elevation_m"] = json!(vec![0.0; columns * rows]);
    let outline = [[49.0, 1.0], [51.0, 1.0], [51.0, 11.0], [49.0, 11.0]];
    study["domain"]["refinement"] = json!({"zones": [{
        "id": "Mill", "level": 1, "outline": outline.map(|[x, y]| [WEST + x, SOUTH + y]),
    }]});
    let depth: Vec<_> = (0..columns * rows)
        .map(|k| if k % columns < 8 { 4.0 } else { 0.0 })
        .collect();
    let still = vec![0.0; columns * rows];
    study["conditions"]["initial"] = json!({"depth_m": depth, "qx_m2_s": still, "qy_m2_s": still});
    study["conditions"]["duration_s"] = json!(60);
    for edge in [0, 2] {
        study["conditions"]["boundaries"][edge]["end_index_exclusive"] = json!(columns);
    }
    for edge in 0..4 {
        study["conditions"]["boundaries"][edge]["condition"] = json!({"kind": "wall"});
    }
    study["numerics"]["manning"]["zone_ids"] = json!(vec![0; columns * rows]);
    study["numerics"]["cfl"] = json!(0.5);
    study["outputs"]["every_steps"] = json!(20);
    study
}

fn without_zones(study: &Value) -> Value {
    let mut whole = study.clone();
    let domain = whole["domain"].as_object_mut().unwrap();
    domain.remove("refinement");
    whole
}

#[test]
fn a_dry_zone_counts_the_shorter_steps_that_water_may_bring() {
    let study = dam_above_a_zone();
    let whole = without_zones(&study);
    let (told, plain) = (estimated(&study), estimated(&whole));
    // Three cells of 72 become twelve, and half the side halves the step.
    let cells = 81.0 / 72.0;
    let ratio = &told["refinement"]["work_ratio"];
    assert_eq!(ratio, &json!({"low": cells, "high": 2.0 * cells}));
    // The initial water does not see the zone, the scenarios do.
    assert_eq!(told["reference_steps"], plain["reference_steps"]);
    assert_eq!(told["steps"]["low"], plain["steps"]["low"]);
    let rate = 2.0 * 2.0 * (2.0 / 3.0 * 9.81 * 4.0_f64).sqrt() / 2.0 / 0.5;
    assert_eq!(told["steps"]["high"], 3 * (rate * 20.0).ceil() as u64);
    let said = told["assumptions"].to_string();
    for part in [
        "1.12 to 2.25 times",
        "two scenarios",
        "not guarantees",
        "between the two",
    ] {
        assert!(said.contains(part), "{said}");
    }

    // The water reaches the zone, and the work done falls within the range.
    let root = TestRoot::new();
    let app = root.app();
    let steps = [&study, &whole].map(|study| {
        let id = run(&app, study);
        let archive = RunArchive::open(&root.0.join(id.as_str())).unwrap();
        let manifest = serde_json::to_value(archive.manifest()).unwrap();
        manifest["diagnostics"]["step_count"].as_f64().unwrap()
    });
    let done = cells * steps[0] / steps[1];
    println!("steps {steps:?}, work ratio {done}");
    assert!(steps[0] > steps[1], "{steps:?}");
    assert!((cells..=2.0 * cells).contains(&done), "{done}");
}

#[test]
fn the_range_of_work_depends_on_the_grid_and_not_on_the_initial_water() {
    let dry = dam_above_a_zone();
    let mut wet = dry.clone();
    wet["conditions"]["initial"]["depth_m"] = json!(vec![4.0; 72]);
    let (dry, wet) = (estimated(&dry), estimated(&wet));
    assert_eq!(
        dry["refinement"]["work_ratio"],
        wet["refinement"]["work_ratio"]
    );
    assert_eq!(dry["steps"], wet["steps"]);
    assert!(wet["reference_steps"].as_u64() > dry["reference_steps"].as_u64());
}

#[test]
fn a_zone_that_could_exhaust_the_step_budget_is_announced() {
    let mut study = dam_above_a_zone();
    assert!(estimated(&study)["refinement"]["steps_over_budget"].is_null());
    // A step that asks for 0.6 million steps on cells of 4 m, so 1.2 million on cells of 2 m.
    let speed = 2.0 * (2.0 / 3.0 * 9.81 * 4.0_f64).sqrt();
    study["numerics"]["cfl"] = json!(60.0 * speed / 4.0 / 600_000.0);
    let told = estimated(&study);
    assert_eq!(told["reference_exceeds_step_budget"], false);
    let steps = told["refinement"]["steps_over_budget"].as_u64().unwrap();
    assert!((1_200_000..=1_200_003).contains(&steps), "{steps}");
    let said = told["assumptions"].to_string();
    for part in ["extreme scenario", "It would then stop at 1000000"] {
        assert!(said.contains(part), "{said}");
    }
}

#[test]
fn a_study_without_zones_keeps_its_estimate() {
    // Digests of the estimates given by the program built from commit aeea197, before the cost of
    // fine zones became a range.
    for (scheme, before) in [
        (
            "first_order",
            "a1d46cc5e7a7d921ddf5240b2835922e82f16c29121cdca2e6484fe79b864494",
        ),
        (
            "second_order",
            "3f5e93604e1e0d173f34e7791fcb073f25455193b0f3cf9834e6b4cfc5e0a54e",
        ),
        (
            "staggered",
            "5f1e892b5fd93728077f33e2e2c22ddce9007c4850c6d0e170eeb9ebb2c1800f",
        ),
    ] {
        let study = whole_river(scheme);
        let study = validate_study(&serde_json::to_vec(&study).unwrap()).unwrap();
        let told = serde_json::to_string(&estimate(&study).unwrap()).unwrap();
        let digest = format!("{:x}", Sha256::digest(&told));
        println!("{scheme} {digest}");
        assert_eq!(digest, before, "{scheme}\n{told}");
    }
}

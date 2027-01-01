use super::*;
use hydroflow_model::{contract::Count, hydraulic::Scheme, study::Numerics};

fn second_order(threshold: Option<f64>, workers: u32) -> Study {
    let mut kind = json!({"kind": "second_order"});
    if let Some(threshold) = threshold {
        kind["enrichment"] = json!({"threshold": threshold});
    }
    with_scheme(wet_bed(None), kind, workers)
}

fn with_scheme(mut study: Study, kind: Value, workers: u32) -> Study {
    let Numerics::Hydraulic {
        scheme, threads, ..
    } = &mut study.numerics
    else {
        unreachable!();
    };
    *scheme = Some(serde_json::from_value::<Scheme>(kind).unwrap());
    *threads = serde_json::from_value(json!(workers)).unwrap();
    study.validate().unwrap();
    study
}

#[cfg(target_os = "linux")]
#[test]
fn second_order_runs_resume_without_changing_a_bit() {
    check_resume(&second_order(None, 1));
}

#[cfg(target_os = "linux")]
#[test]
fn enriched_runs_resume_without_changing_a_bit() {
    check_resume(&second_order(Some(0.01), 1));
}

#[cfg(target_os = "linux")]
#[test]
fn staggered_runs_resume_without_changing_a_bit() {
    let mut study = wet_bed(None);
    // The scheme needs square cells.
    study.domain.grid.cell_height_m = study.domain.grid.cell_width_m;
    check_resume(&with_scheme(study, json!({"kind": "staggered"}), 1));
}

/// The run warns about the inflow beside the outflow, and its checkpoint must accept that.
#[cfg(target_os = "linux")]
#[test]
fn staggered_runs_with_several_conditions_on_a_side_resume_without_changing_a_bit() {
    let mut study = serde_json::to_value(wet_bed(None)).unwrap();
    // The water starts towards the outflow.
    for qx in (study["conditions"]["initial"]["qx_m2_s"].as_array_mut()).unwrap() {
        *qx = json!(-8.0 * qx.as_f64().unwrap());
    }
    let mut study: Study = serde_json::from_value(study).unwrap();
    study.domain.grid.cell_height_m = study.domain.grid.cell_width_m;
    let sides = &mut study.conditions.boundaries;
    let west = (sides.iter())
        .position(|side| side.edge == hydroflow_model::study::Edge::West)
        .unwrap();
    let mut outlet = sides[west].clone();
    sides[west].end_index_exclusive = Count::new(1).unwrap();
    outlet.start_index = serde_json::from_value(json!(1)).unwrap();
    outlet.condition = hydroflow_model::study::BoundaryCondition::Hydraulic {
        value: hydroflow_model::hydraulic::Boundary::Outflow,
    };
    sides.push(outlet);
    let saved = check_resume(&with_scheme(study, json!({"kind": "staggered"}), 1));
    assert!(String::from_utf8_lossy(&saved).contains(r#""first_meetings":[{"#));
}

/// The last time of a warning moves during the run, and the checkpoint must follow it.
#[cfg(target_os = "linux")]
#[test]
fn staggered_runs_with_a_river_resume_without_changing_a_bit() {
    let west = json!({"river_inflow": {
        "discharge_m3_s": {"series": {"interpolation": "linear", "samples": [
            {"time_s": 0.0, "value": 200.0}, {"time_s": 32.0, "value": 400.0},
        ]}},
        "slope": 0.5,
    }});
    let east = json!({"normal_depth": {"slope": 0.01}});
    let saved = check_resume(&with_ends(west, east));
    assert!(String::from_utf8_lossy(&saved).contains(r#""torrential_inflow_s":["#));
}

#[cfg(target_os = "linux")]
#[test]
fn staggered_runs_with_a_torrent_and_a_river_level_resume_without_changing_a_bit() {
    let signal = |interpolation: &str, samples: [[f64; 2]; 2]| {
        let samples = samples.map(|[t, value]| json!({"time_s": t, "value": value}));
        json!({"series": {"interpolation": interpolation, "samples": samples}})
    };
    let west = json!({"supercritical_inflow": {
        "depth_m": signal("hold", [[0.0, 1.0], [17.5, 1.25]]),
        "inflow_m2_s": signal("linear", [[0.0, 20.0], [32.0, 24.0]]),
    }});
    let east = json!({"river_level": {"stage_m": signal("linear", [[0.0, 1.0], [32.0, 1.5]])}});
    check_resume(&with_ends(west, east));
    // A high level pushes its water in faster than its waves.
    let west = json!({"river_level": {"stage_m": signal("linear", [[0.0, 0.5], [32.0, 1.0]])}});
    let east = json!({"normal_depth": {"slope": 0.5}});
    let mut study = with_ends(west, east);
    let initial = study.conditions.initial.as_mut().unwrap();
    for q in &mut initial.qx_m2_s {
        *q = hydroflow_model::contract::Finite::new(8.0).unwrap();
    }
    let saved = check_resume(&study);
    assert!(String::from_utf8_lossy(&saved).contains(r#""first_torrential_level_s":0"#));
}

/// The wet bed between these conditions on its west and east sides.
#[cfg(target_os = "linux")]
fn with_ends(west: serde_json::Value, east: serde_json::Value) -> Study {
    let mut study = wet_bed(None);
    study.domain.grid.cell_height_m = study.domain.grid.cell_width_m;
    let cells = study.domain.grid.cell_count();
    if let Numerics::Hydraulic { manning, .. } = &mut study.numerics {
        let rough = json!({
            "default": {"n": 0.03, "source": "Test"}, "zones": [], "zone_ids": vec![0; cells as usize]
        });
        *manning = Some(serde_json::from_value(rough).unwrap());
    }
    for side in &mut study.conditions.boundaries {
        let value = match side.edge {
            hydroflow_model::study::Edge::West => &west,
            hydroflow_model::study::Edge::East => &east,
            _ => continue,
        };
        side.condition = hydroflow_model::study::BoundaryCondition::Hydraulic {
            value: serde_json::from_value(value.clone()).unwrap(),
        };
    }
    with_scheme(study, json!({"kind": "staggered"}), 1)
}

#[cfg(target_os = "linux")]
#[test]
fn runs_with_fine_zones_resume_without_changing_a_bit() {
    let mut study = wet_bed(None);
    let grid = &mut study.domain.grid;
    grid.cell_height_m = grid.cell_width_m;
    let (west, north) = (grid.origin_easting_m.get(), grid.origin_northing_m.get());
    let corner = [west + 5.1, north - 4.9];
    let outline = [
        corner,
        [corner[0] + 1.0, corner[1]],
        [corner[0], corner[1] + 1.0],
    ];
    study.domain.refinement =
        serde_json::from_value(json!({"zones": [{"id": "Mill", "outline": outline, "level": 1}]}))
            .unwrap();
    study.domain.probes = serde_json::from_value(json!([
        {"id": "Mill", "point": {"easting_m": west + 5.2, "northing_m": north - 4.8}},
    ]))
    .unwrap();
    check_resume(&with_scheme(study, json!({"kind": "staggered"}), 1));
}

#[test]
fn schemes_change_the_result_and_workers_do_not() {
    let dir = TestDirectory::new();
    let app = dir.app();
    let depth = |mut study: Study| {
        study.conditions.duration_s = Count::new(2 * PERIOD_S).unwrap();
        let run = TestRun::launch(&app, &study);
        let manifest = app.wait(&run.id, TIMEOUT).unwrap();
        assert_eq!(manifest.state, RunState::Completed, "{manifest:?}");
        let archive = app.archive(&run.id).unwrap();
        artefact(&archive, "fields/depth/c/2/0/0")
            .sha256
            .as_str()
            .to_owned()
    };
    let first = depth(wet_bed(None));
    let plain = depth(second_order(None, 1));
    let rich = depth(second_order(Some(0.0), 1));
    assert!(first != plain && plain != rich && first != rich);
    assert_eq!(plain, depth(second_order(None, 3)));
    assert_eq!(rich, depth(second_order(Some(0.0), 3)));
}

#[cfg(target_os = "linux")]
#[test]
fn runs_with_structures_resume_without_changing_a_bit() {
    let mut study = wet_bed(None);
    let grid = &mut study.domain.grid;
    grid.cell_height_m = grid.cell_width_m;
    let (west, north) = (grid.origin_easting_m.get(), grid.origin_northing_m.get());
    study.domain.structures = serde_json::from_value(json!([{
        "id": "dyke",
        "line": [[west + 12.0, north], [west + 17.0, north - 20.0]],
        "openings": [
            {"top_m": 0.5, "contraction": 0.61, "coefficient": 0.9},
            {"bottom_m": [1.1, 1.3], "coefficient": 1.0},
        ],
        "source": "Test",
    }]))
    .unwrap();
    check_resume(&with_scheme(study, json!({"kind": "staggered"}), 1));
}

/// In the steady state the openings of the example pass the 14.4 m³/s that enter.
#[test]
fn the_dyke_example_reports_the_water_through_each_opening() {
    let study = validate_study(include_bytes!("../../../../data/examples/dyke/study.json"));
    let dir = TestDirectory::new();
    let app = dir.app();
    let archive = TestRun::launch(&app, &study.unwrap()).wait(RunState::Completed);
    let flows = &archive.manifest().diagnostics.as_ref().unwrap().structures;
    let names: Vec<_> = flows
        .iter()
        .map(|flow| (flow.structure.as_str(), flow.opening.get()))
        .collect();
    let expected = [
        ("dyke south", 0),
        ("sluice", 0),
        ("sluice", 1),
        ("dyke north", 0),
    ];
    assert_eq!(names, expected);
    let total: f64 = flows.iter().map(|flow| flow.discharge_m3_s.get()).sum();
    assert!((total / 14.4 - 1.0).abs() < 1e-3, "{total}");
    let series = archive.read_series().unwrap();
    let rows: Vec<_> = series
        .iter()
        .filter(|row| row.name == "structure_1_volume_m3")
        .collect();
    assert_eq!(rows.len(), 16);
    assert_eq!(rows[0].value.get(), 0.0);
    assert_eq!(rows[15].value, flows[1].volume_m3);
}

use hydroflow_model::{
    hydraulic::{Boundaries, Boundary, Signal, Stop},
    study::{Model, Study},
};
use serde_json::{Value, json};

const EXAMPLE: &str = include_str!("../../examples/hydraulic.json");

fn document() -> Value {
    serde_json::from_str(EXAMPLE).unwrap()
}

fn reject(document: Value, problem: &str) {
    let study: Study = serde_json::from_value(document).unwrap();
    let error = study.validate().unwrap_err().to_string();
    assert!(error.contains(problem), "expected {problem} in {error}");
}

#[test]
fn hydraulic_example_round_trips_with_explicit_units_and_schedule() {
    let example: Study = serde_json::from_str(EXAMPLE).unwrap();
    example.validate().unwrap();
    assert_eq!(example.model, Model::Swe2d);
    assert_eq!(example.step_count(), 4);
    assert_eq!(example.period_s(), 2);
    assert_eq!(example.runtime_ms(), None);
    assert_eq!(serde_json::to_value(&example).unwrap(), document());
    let dummy: Study = serde_json::from_str(super::DUMMY).unwrap();
    assert_eq!(dummy.period_s(), 2);
    assert_eq!(dummy.runtime_ms(), None);
    assert!(dummy.hydraulic_study().is_err());
}

#[test]
fn hydraulic_conversion_flips_all_rows_and_preserves_north_positive_discharge() {
    let mut source = document();
    source["conditions"]["initial"]["qx_m2_s"] = json!([1.0, 2.0, 3.0, -4.0, -5.0, -6.0]);
    source["conditions"]["initial"]["qy_m2_s"] = json!([-1.0, -2.0, -3.0, 4.0, 5.0, 6.0]);
    source["numerics"]["max_runtime_ms"] = json!(15);
    source["conditions"]["boundaries"][0]["condition"] = json!({
        "kind": "hydraulic", "value": {"level": {"stage_m": {"constant": 1.0}}}
    });
    source["conditions"]["boundaries"][1]["condition"] =
        json!({"kind": "hydraulic", "value": "outflow"});

    let study: Study = serde_json::from_value(source).unwrap();
    assert_eq!(study.runtime_ms(), Some(15));
    let input = study.hydraulic_study().unwrap();
    assert_eq!((input.nx, input.ny), (3, 2));
    assert_eq!((input.dx, input.dy), (5.0, 3.0));
    assert_eq!(input.bed, [0.05, 0.1, 0.4, 0.0, 0.2, 0.3]);
    assert_eq!(input.h, [0.95, 0.9, 0.6, 1.0, 0.8, 0.7]);
    assert_eq!(input.qx, [-4.0, -5.0, -6.0, 1.0, 2.0, 3.0]);
    assert_eq!(input.qy, [4.0, 5.0, 6.0, -1.0, -2.0, -3.0]);
    assert_eq!(input.manning.unwrap().zone_ids, [0, 0, 1, 0, 0, 0]);
    assert_eq!(input.stop, Stop::Time(4.0));
    assert_eq!(
        input.boundaries,
        Some(Boundaries {
            north: Boundary::Level {
                stage_m: Signal::Constant(1.0),
                tangent_m_s: Signal::Constant(0.0)
            },
            east: Boundary::Outflow,
            ..Boundaries::default()
        })
    );
}

#[test]
fn optional_study_fields_omit_cleanly_and_reject_explicit_null() {
    let mut source = document();
    source["numerics"]
        .as_object_mut()
        .unwrap()
        .remove("manning");
    let study: Study = serde_json::from_value(source.clone()).unwrap();
    assert_eq!(study.hydraulic_study().unwrap().manning, None);
    assert_eq!(serde_json::to_value(study).unwrap(), source);

    for (object, key) in [
        ("conditions", "initial"),
        ("numerics", "manning"),
        ("numerics", "max_runtime_ms"),
    ] {
        let mut malformed = source.clone();
        malformed[object][key] = Value::Null;
        assert!(
            serde_json::from_value::<Study>(malformed).is_err(),
            "{object}.{key}"
        );
    }
    source["conditions"]
        .as_object_mut()
        .unwrap()
        .remove("initial");
    reject(source, "conditions.initial is required");
}

#[test]
fn validates_model_specific_settings_and_outputs() {
    let dummy: Value = serde_json::from_str(super::DUMMY).unwrap();
    for (pointer, value, problem) in [
        (
            "/numerics",
            dummy["numerics"].clone(),
            "requires numerics.gravity",
        ),
        ("/numerics/gravity", json!(0.0), "gravity"),
        ("/numerics/cfl", json!(1.0), "cfl"),
        ("/numerics/dry_depth", json!(-1.0), "dry_depth"),
        (
            "/numerics/threads",
            json!(65),
            "numerics.threads must be at most 64",
        ),
        (
            "/domain/terrain",
            dummy["domain"]["terrain"].clone(),
            "requires domain.terrain.kind grid",
        ),
        (
            "/outputs/fields/0/name",
            json!("dummy_signal"),
            "incompatible with the study model",
        ),
        (
            "/outputs/fields/0/unit",
            json!("m/s"),
            "unit must be m for this field",
        ),
        (
            "/outputs/fields/0/dimensions",
            json!({"kind": "scalar"}),
            "horizontal grid with depth_average",
        ),
    ] {
        let mut source = document();
        *source.pointer_mut(pointer).unwrap() = value;
        reject(source, problem);
    }

    let mut source = document();
    source["domain"]["grid"]["row_order"] = json!("south_to_north");
    source["domain"]["grid"]["origin_corner"] = json!("south_west");
    reject(source, "requires domain.grid.row_order north_to_south");

    let mut source = dummy;
    source["conditions"]["initial"] = document()["conditions"]["initial"].clone();
    reject(
        source,
        "conditions.initial is supported only with model swe_2d",
    );
}

#[test]
fn validates_array_lengths_and_depth_in_study_row_order() {
    for pointer in [
        "/domain/terrain/elevation_m",
        "/conditions/initial/depth_m",
        "/conditions/initial/qx_m2_s",
        "/conditions/initial/qy_m2_s",
        "/numerics/manning/zone_ids",
    ] {
        let mut source = document();
        source
            .pointer_mut(pointer)
            .unwrap()
            .as_array_mut()
            .unwrap()
            .push(json!(0));
        reject(
            source,
            &format!("{} must have 6 values", pointer[1..].replace('/', ".")),
        );
    }
    let mut source = document();
    source["conditions"]["initial"]["depth_m"][1] = json!(-0.2);
    reject(source, "conditions.initial.depth_m[1] must be nonnegative");
}

#[test]
fn hydraulic_boundaries_exclude_dummy_open_and_require_periodic_pairs() {
    let mut source = document();
    source["conditions"]["boundaries"][0]["condition"] = json!({"kind": "open"});
    reject(
        source,
        "north edge must specify wall or a hydraulic condition",
    );

    let mut source = document();
    source["conditions"]["boundaries"][0]["condition"] = json!({
        "kind": "hydraulic", "value": {"periodic": {"bed_offset_m": 0}}
    });
    reject(source, "boundaries.south must also be periodic");
}

fn split_edges() -> Value {
    let mut source = document();
    let boundaries = source["conditions"]["boundaries"].as_array_mut().unwrap();
    // In study order, keep the first face closed and open the rest.
    for index in 0..4 {
        let mut tail = boundaries[index].clone();
        tail["start_index"] = json!(1);
        tail["condition"] = json!({"kind": "hydraulic", "value": "outflow"});
        boundaries[index]["end_index_exclusive"] = json!(1);
        boundaries.push(tail);
    }
    boundaries.reverse();
    source
}

#[test]
fn partitions_follow_columns_and_flip_rows_without_changing_the_archived_study() {
    let source = split_edges();
    let study: Study = serde_json::from_value(source.clone()).unwrap();
    let input = study.hydraulic_study().unwrap();
    let horizontal = Boundary::Partition {
        outflow: vec![false, true, true],
    };
    let vertical = Boundary::Partition {
        outflow: vec![true, false],
    };
    assert_eq!(
        input.boundaries,
        Some(Boundaries {
            west: vertical.clone(),
            east: vertical,
            north: horizontal.clone(),
            south: horizontal,
        })
    );
    assert_eq!(serde_json::to_value(study).unwrap(), source);
    // There is no second wire spelling of a partition in verification JSON.
    assert!(serde_json::to_value(input).is_err());
    assert!(
        serde_json::from_value::<Boundary>(json!({"partition":{"outflow":[true,false]}})).is_err()
    );
}

#[test]
fn equivalent_wall_and_outlet_segments_use_full_edge_conditions() {
    for (name, value) in [("wall", Boundary::Wall), ("outflow", Boundary::Outflow)] {
        let mut source = split_edges();
        for segment in source["conditions"]["boundaries"].as_array_mut().unwrap() {
            segment["condition"] = json!({"kind": "hydraulic", "value": name});
        }
        let study: Study = serde_json::from_value(source).unwrap();
        let sides = study.hydraulic_study().unwrap().boundaries.unwrap();
        for side in [sides.west, sides.east, sides.north, sides.south] {
            assert_eq!(side, value);
        }
    }
}

#[test]
fn segmented_edges_reject_missing_duplicate_or_periodic_segments() {
    for start in [0, 2, 3] {
        let mut source = split_edges();
        source["conditions"]["boundaries"][3]["start_index"] = json!(start);
        reject(source, "north edge from 0 to 3");
    }
    let mut source = split_edges();
    source["conditions"]["boundaries"][0]["condition"]["value"] =
        json!({"periodic":{"bed_offset_m":0}});
    reject(source, "periodic condition on a segmented west edge");
}

#[test]
fn segments_carry_any_mix_of_conditions_but_periodic_in_solver_order() {
    let river = json!({"river_inflow":{"discharge_m3_s":{"constant":0.0}}});
    let normal = json!({"normal_depth":{"slope":0.001}});
    let mut source = split_edges();
    // The list is reversed: west, south, east and north tails, then heads.
    source["conditions"]["boundaries"][0]["condition"]["value"] = river;
    source["conditions"]["boundaries"][3]["condition"]["value"] = normal;
    source["numerics"]["manning"] = json!({
        "default":{"n":0.03,"source":"Test"}, "zones":[], "zone_ids":[]
    });
    let study: Study = serde_json::from_value(source.clone()).unwrap();
    let sides = study.hydraulic_study().unwrap().boundaries.unwrap();
    assert_eq!(serde_json::to_value(&study).unwrap(), source);
    let river = Boundary::RiverInflow {
        discharge_m3_s: Signal::Constant(0.0),
        slope: None,
    };
    assert_eq!(
        sides.west,
        Boundary::Segments {
            parts: vec![Boundary::Wall, river],
            faces: vec![1, 0],
        }
    );
    assert_eq!(
        sides.north,
        Boundary::Segments {
            parts: vec![Boundary::Wall, Boundary::NormalDepth { slope: 0.001 }],
            faces: vec![0, 1, 1],
        }
    );
    // The original conditions of a whole side can now share it too.
    for value in [
        json!({"level":{"stage_m":{"constant":1}}}),
        json!({"discharge":{"inflow_m2_s":{"constant":1}}}),
        json!({"supercritical_inflow":{"depth_m":{"constant":1},"inflow_m2_s":{"constant":4}}}),
        json!({"river_level":{"stage_m":{"constant":1}}}),
    ] {
        let mut source = split_edges();
        source["conditions"]["boundaries"][0]["condition"]["value"] = value;
        let study: Study = serde_json::from_value(source).unwrap();
        study.validate().unwrap();
    }
}

#[test]
fn river_conditions_reject_negative_flow_and_a_slope_without_friction() {
    for (value, problem) in [
        (
            json!({"river_inflow":{"discharge_m3_s":{"constant":-1}}}),
            "river_inflow.discharge_m3_s must be zero or greater",
        ),
        (
            json!({"normal_depth":{"slope":0}}),
            "normal_depth.slope must be greater than 0",
        ),
        (
            json!({"normal_depth":{"slope":0.01}}),
            "needs a positive Manning coefficient",
        ),
    ] {
        let mut source = split_edges();
        source["numerics"]
            .as_object_mut()
            .unwrap()
            .remove("manning");
        source["conditions"]["boundaries"][0]["condition"]["value"] = value;
        reject(source, problem);
    }
}

#[test]
fn hydraulic_schedule_limits_cells_and_scheduled_outputs() {
    for (duration, period, columns, problem) in [
        (5, 2, 3, "must divide conditions.duration_s"),
        (100_001, 1, 3, "at most 100000 output intervals"),
        (4, 2, 2_000_001, "at most 4000000 grid cells"),
        (
            500,
            2,
            1_000_001,
            "at most 500000000 grid cells times output intervals",
        ),
    ] {
        let mut source = document();
        source["conditions"]["duration_s"] = json!(duration);
        source["outputs"]["every_steps"] = json!(period);
        source["domain"]["grid"]["columns"] = json!(columns);
        reject(source, problem);
    }
    let mut source = document();
    source["conditions"]["duration_s"] = json!(200_000);
    assert!(
        serde_json::from_value::<Study>(source)
            .unwrap()
            .validate()
            .is_ok()
    );
}

#[test]
fn hydraulic_serde_rejects_mixed_numerics_and_malformed_fields() {
    for (object, field, invalid) in [
        ("numerics", "time_step_s", json!(1)),
        ("numerics", "threads", json!(1.0)),
        ("numerics", "max_runtime_ms", json!(0)),
        ("conditions", "initial", json!({"depth_m": [1.0]})),
    ] {
        let mut source = document();
        source[object][field] = invalid;
        assert!(
            serde_json::from_value::<Study>(source).is_err(),
            "{object}.{field}"
        );
    }
    for invalid in [
        EXAMPLE.replace("\"threads\": 1", "\"threads\": 1, \"threads\": 1"),
        EXAMPLE.replace("\"threads\": 1", "\"extra\": 1"),
        EXAMPLE.replace("\"gravity\": 9.81", "\"gravity\": 1e999"),
    ] {
        assert!(serde_json::from_str::<Study>(&invalid).is_err());
    }
}

#[test]
fn schema_exposes_the_hydraulic_wire_types() {
    let schema = serde_json::to_value(schemars::schema_for!(Study)).unwrap();
    let definitions = &schema["$defs"];
    let variants = definitions["Numerics"]["anyOf"].as_array().unwrap();
    let numerics = variants
        .iter()
        .find(|variant| variant["properties"].get("gravity").is_some())
        .unwrap();
    assert_eq!(numerics["properties"]["threads"]["minimum"], 1);
    assert_eq!(numerics["properties"]["threads"]["maximum"], 64);
    assert_eq!(
        numerics["properties"]["max_runtime_ms"]["$ref"],
        "#/$defs/Count"
    );
    assert_eq!(
        definitions["InitialWater"]["properties"]["depth_m"]["items"]["minimum"],
        0
    );
    assert_eq!(
        definitions["Conditions"]["properties"]["initial"]["$ref"],
        "#/$defs/InitialWater"
    );
}

#[test]
fn structure_lines_use_the_projected_coordinates_of_the_grid() {
    let mut source = document();
    source["domain"]["grid"]["cell_height_m"] = json!(5.0);
    source["numerics"]["gravity"] = json!(9.81);
    source["numerics"]["scheme"] = json!({"kind": "staggered"});
    let grid = &source["domain"]["grid"];
    let corner = |key: &str| grid[key].as_f64().unwrap();
    let (west, north) = (corner("origin_easting_m"), corner("origin_northing_m"));
    source["domain"]["structures"] = json!([{
        "id": "weir",
        "line": [[west + 5.0, north], [west + 5.0, north - 10.0]],
        "openings": [{"bottom_m": [1.0, 2.0], "coefficient": 1.0}],
        "source": "Test",
    }]);
    let study: Study = serde_json::from_value(source.clone()).unwrap();
    assert_eq!(serde_json::to_value(&study).unwrap(), source);
    let input = study.hydraulic_study().unwrap();
    assert_eq!(input.structures[0].line, [[5.0, 10.0], [5.0, 0.0]]);
    // The first point is in the north, on the second row of the solver. Rows go northward.
    let faces = input.face_openings().unwrap();
    let found: Vec<_> = faces.iter().map(|f| (f.cell, f.bottom, f.sign)).collect();
    assert_eq!(found, [([1, 0], 1.75, -1.0), ([1, 1], 1.25, -1.0)]);

    // Rounding of projected coordinates passes, a point outside by less than half a cell does not.
    let mut outside = source.clone();
    outside["domain"]["structures"][0]["line"][0][1] = json!(north + 1e-8);
    let study: Study = serde_json::from_value(outside.clone()).unwrap();
    study.hydraulic_study().unwrap();
    outside["domain"]["structures"][0]["line"][0][1] = json!(north + 0.8);
    reject(outside, "line[0] lies outside the grid");

    let mut dummy: Value = serde_json::from_str(super::DUMMY).unwrap();
    dummy["domain"]["structures"] = source["domain"]["structures"].clone();
    reject(dummy, "domain.structures");
}

use hydroflow_model::hydraulic::{Boundaries, Boundary, Interpolation, Sample, Signal};
use serde_json::{Value, json};

use super::{HydraulicStudy, reject, study};

fn four_sides(west: Value, east: Value) -> Value {
    json!({"west": west, "east": east, "south": "wall", "north": "wall"})
}

fn samples(interpolation: Interpolation, knots: &[(f64, f64)]) -> Signal {
    Signal::Series {
        interpolation,
        samples: knots
            .iter()
            .map(|&(time_s, value)| Sample { time_s, value })
            .collect(),
    }
}

#[test]
fn absent_boundaries_stay_omitted_and_explicit_walls_round_trip() {
    let study = study();
    assert_eq!(study.boundaries, None);
    let default = Boundaries::default();
    let walls = four_sides(json!("wall"), json!("wall"));
    assert_eq!(serde_json::to_value(&default).unwrap(), walls);
    let mut value = serde_json::to_value(study).unwrap();
    assert!(value.get("boundaries").is_none());
    value["boundaries"] = walls;
    let restored: HydraulicStudy = serde_json::from_value(value.clone()).unwrap();
    restored.validate().unwrap();
    assert_eq!(restored.boundaries, Some(default));
    assert_eq!(serde_json::to_value(&restored).unwrap(), value);
}

#[test]
fn omitted_tangential_signals_are_visible_and_round_trip() {
    for (name, parameters) in [
        ("level", json!({"stage_m": {"constant": -0.75}})),
        ("discharge", json!({"inflow_m2_s": {"constant": 0.125}})),
        (
            "supercritical_inflow",
            json!({"depth_m": {"constant": 0.2}, "inflow_m2_s": {"constant": 1.0}}),
        ),
    ] {
        let mut value = serde_json::to_value(study()).unwrap();
        value["boundaries"] = four_sides(json!({name: parameters}), json!("outflow"));
        let decoded: HydraulicStudy = serde_json::from_value(value).unwrap();
        decoded.validate().unwrap();
        let resolved = serde_json::to_value(&decoded).unwrap();
        assert_eq!(
            resolved["boundaries"]["west"][name]["tangent_m_s"],
            json!({"constant": 0.0})
        );
        assert_eq!(
            serde_json::from_value::<HydraulicStudy>(resolved).unwrap(),
            decoded
        );
    }
}

#[test]
fn signals_interpolate_hold_and_report_strictly_future_knots() {
    let knots = [(0.0, 4.0), (2.0, -2.0), (3.0, 5.0)];
    let linear = samples(Interpolation::Linear, &knots);
    let hold = samples(Interpolation::Hold, &knots);
    let constant = Signal::Constant(-1.5);
    for (time, expected_linear, expected_hold, next_knot) in [
        (0.0, 4.0, 4.0, Some(2.0)),
        (1.0, 1.0, 4.0, Some(2.0)),
        (2.0, -2.0, -2.0, Some(3.0)),
        (2.5, 1.5, -2.0, Some(3.0)),
        (3.0, 5.0, 5.0, None),
        (f64::MAX, 5.0, 5.0, None),
    ] {
        assert_eq!(linear.value_at(time), expected_linear);
        assert_eq!(hold.value_at(time), expected_hold);
        assert_eq!(linear.next_knot(time), next_knot);
        assert_eq!(hold.next_knot(time), next_knot);
        assert_eq!(constant.value_at(time), -1.5);
        assert_eq!(constant.next_knot(time), None);
    }
    let before_knot = 2.0_f64.next_down();
    assert_eq!(hold.value_at(before_knot), 4.0);
    assert_eq!(hold.next_knot(before_knot), Some(2.0));
}

#[test]
fn linear_interpolation_stays_finite_for_extreme_samples() {
    let time = 2.0_f64.powi(1023);
    for (a, b) in [(f64::MAX, -f64::MAX), (-f64::MAX, f64::MAX)] {
        let signal = samples(Interpolation::Linear, &[(0.0, a), (time, b)]);
        assert_eq!(signal.value_at(time * 0.25), a * 0.5);
        assert_eq!(signal.value_at(time * 0.5), 0.0);
        assert_eq!(signal.value_at(time * 0.75), b * 0.5);
        assert_eq!(signal.value_at(time), b);
    }
    let signal = samples(
        Interpolation::Linear,
        &[(0.0, f64::MAX), (1.0, f64::MAX.next_down())],
    );
    let middle = signal.value_at(0.5);
    assert!((f64::MAX.next_down()..=f64::MAX).contains(&middle));
}

#[test]
fn validates_sample_counts_order_and_finiteness_with_input_paths() {
    let mut input = study();
    for (knots, problem) in [
        (
            vec![],
            "tangent_m_s.series.samples must contain a sample at time 0",
        ),
        (
            vec![(0.5, 1.0)],
            "tangent_m_s.series.samples[0].time_s must be 0",
        ),
        (
            vec![(0.0, 1.0), (0.0, 2.0)],
            "tangent_m_s.series.samples[1].time_s must be greater",
        ),
        (
            vec![(0.0, 1.0), (2.0, 2.0), (1.0, 1.0)],
            "tangent_m_s.series.samples[2].time_s must be greater",
        ),
        (
            vec![(0.0, 1.0), (f64::INFINITY, 2.0)],
            "tangent_m_s.series.samples[1].time_s must be finite",
        ),
        (
            vec![(0.0, f64::NAN)],
            "tangent_m_s.series.samples[0].value must be finite",
        ),
    ] {
        input.boundaries = Some(Boundaries {
            north: Boundary::Level {
                stage_m: Signal::Constant(1.0),
                tangent_m_s: samples(Interpolation::Linear, &knots),
            },
            ..Boundaries::default()
        });
        reject(&input, &format!("boundaries.north.level.{problem}"));
    }
}

#[test]
fn validates_positive_inflow_active_depth_and_signed_levels() {
    let mut input = study();
    input.boundaries = Some(Boundaries {
        west: Boundary::Discharge {
            inflow_m2_s: samples(Interpolation::Hold, &[(0.0, 1.0), (1.0, 0.0)]),
            tangent_m_s: Signal::Constant(-0.25),
        },
        ..Boundaries::default()
    });
    reject(
        &input,
        "boundaries.west.discharge.inflow_m2_s.series.samples[1].value must be greater than 0",
    );

    input.boundaries = Some(Boundaries {
        east: Boundary::SupercriticalInflow {
            depth_m: Signal::Constant(input.dry_depth),
            inflow_m2_s: Signal::Constant(0.25),
            tangent_m_s: Signal::Constant(0.0),
        },
        ..Boundaries::default()
    });
    reject(
        &input,
        "boundaries.east.supercritical_inflow.depth_m.constant must be greater",
    );

    input.boundaries = Some(Boundaries {
        south: Boundary::Level {
            stage_m: Signal::Constant(f64::NEG_INFINITY),
            tangent_m_s: Signal::Constant(-0.25),
        },
        ..Boundaries::default()
    });
    reject(
        &input,
        "boundaries.south.level.stage_m.constant must be finite",
    );
}

#[test]
fn validates_periodic_pairs_offsets_and_shifted_elevations() {
    let mut input = study();
    let periodic = |bed_offset_m| Boundary::Periodic { bed_offset_m };
    let mut boundaries = Boundaries {
        west: periodic(2.0),
        east: periodic(-2.0),
        south: periodic(1.0),
        north: periodic(-1.0),
    };
    input.boundaries = Some(boundaries.clone());
    input.validate().unwrap();

    for (east, problem) in [
        (Boundary::Wall, "boundaries.east must also be periodic"),
        (periodic(-1.9), "must have opposing periodic bed offsets"),
        (
            periodic(f64::NAN),
            "boundaries.east.periodic.bed_offset_m must be finite",
        ),
    ] {
        boundaries.east = east;
        input.boundaries = Some(boundaries.clone());
        reject(&input, problem);
    }

    boundaries.west = periodic(f64::MAX);
    boundaries.east = periodic(-f64::MAX);
    input.bed[1] = f64::MAX;
    input.boundaries = Some(boundaries);
    reject(
        &input,
        "boundaries.west.periodic.bed_offset_m produces a nonfinite shifted bed",
    );
}

#[test]
fn boundary_json_rejects_nulls_missing_fields_and_unknown_tags() {
    let mut value = serde_json::to_value(study()).unwrap();
    for invalid in [
        json!(null),
        json!({"west": "wall", "east": "outflow", "south": "wall"}),
        four_sides(json!(null), json!("outflow")),
        four_sides(json!({"wall": null}), json!("outflow")),
        four_sides(json!("free_outflow"), json!("wall")),
        four_sides(
            json!({"level": {"stage_m": {"constant": 1.0}, "tangent_m_s": null}}),
            json!("wall"),
        ),
        four_sides(
            json!({"level": {"stage_m": {"constant": null}}}),
            json!("wall"),
        ),
        four_sides(
            json!({"level": {"stage_m": {"series": {"samples": []}}}}),
            json!("wall"),
        ),
        four_sides(json!({"discharge": {"inflow_m2_s": 1.0}}), json!("wall")),
        four_sides(
            json!({"supercritical_inflow": {"depth_m": {"constant": 1.0}}}),
            json!("wall"),
        ),
        four_sides(
            json!({"periodic": {"bed_offset_m": 0.0, "extra": 1.0}}),
            json!("wall"),
        ),
    ] {
        value["boundaries"] = invalid;
        assert!(
            serde_json::from_value::<HydraulicStudy>(value.clone()).is_err(),
            "{value}"
        );
    }

    for duplicate in [
        r#"{"level":{"stage_m":{"constant":1},"stage_m":{"constant":2}}}"#,
        r#"{"level":{"stage_m":{"constant":1}},"level":{"stage_m":{"constant":2}}}"#,
    ] {
        assert!(
            serde_json::from_str::<Boundary>(duplicate).is_err(),
            "{duplicate}"
        );
    }
}

#[test]
fn boundary_schema_uses_optional_nonnullable_object_and_visible_defaults() {
    let schema = serde_json::to_value(schemars::schema_for!(HydraulicStudy)).unwrap();
    assert!(
        !schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("boundaries"))
    );
    assert_eq!(
        schema["properties"]["boundaries"]["$ref"],
        "#/$defs/Boundaries"
    );
    let definitions = &schema["$defs"];
    assert_eq!(
        definitions["Boundaries"]["required"],
        json!(["west", "east", "south", "north"])
    );
    assert_eq!(definitions["Sample"]["properties"]["time_s"]["minimum"], 0);
    let variants = definitions["Boundary"]["oneOf"].as_array().unwrap();
    for name in ["level", "discharge", "supercritical_inflow"] {
        let condition = variants
            .iter()
            .find_map(|variant| variant["properties"].get(name))
            .unwrap();
        assert_eq!(
            condition["properties"]["tangent_m_s"]["default"],
            json!({"constant": 0.0})
        );
        assert!(
            !condition["required"]
                .as_array()
                .unwrap()
                .contains(&json!("tangent_m_s"))
        );
    }
}

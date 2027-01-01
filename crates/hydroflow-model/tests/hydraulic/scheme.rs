use super::*;
use hydroflow_model::hydraulic::{Boundaries, Boundary};

fn with_scheme(scheme: Value) -> serde_json::Result<HydraulicStudy> {
    let mut document: Value = serde_json::from_str(STUDY_JSON).unwrap();
    document["scheme"] = scheme;
    serde_json::from_value(document)
}

#[test]
fn schemes_round_trip_and_stay_absent_when_omitted() {
    let plain = study();
    assert!(plain.scheme.is_none());
    assert!(!serde_json::to_string(&plain).unwrap().contains("scheme"));
    for scheme in [
        json!({"kind": "first_order"}),
        json!({"kind": "second_order"}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.002}}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.0}}),
        json!({"kind": "staggered"}),
    ] {
        let mut study = with_scheme(scheme.clone()).unwrap();
        study.dy = study.dx;
        study.validate().unwrap();
        assert_eq!(serde_json::to_value(&study).unwrap()["scheme"], scheme);
    }
}

#[test]
fn schemes_reject_unknown_options_and_unusable_thresholds() {
    for scheme in [
        Value::Null,
        json!("second_order"),
        json!({"kind": "third_order"}),
        json!({"kind": "first_order", "enrichment": {"threshold": 0.1}}),
        json!({"kind": "second_order", "enrichment": null}),
        json!({"kind": "staggered", "enrichment": {"threshold": 0.1}}),
        json!({"kind": "second_order", "enrichment": {}}),
        json!({"kind": "second_order", "enrichment": {"threshold": 0.1, "layers": 2}}),
    ] {
        assert!(with_scheme(scheme.clone()).is_err(), "{scheme}");
    }
    for threshold in [-0.1, 1.5] {
        let scheme = json!({"kind": "second_order", "enrichment": {"threshold": threshold}});
        reject(&with_scheme(scheme).unwrap(), "scheme.enrichment.threshold");
    }
}

#[test]
fn enrichment_rejects_periodic_sides() {
    let mut source = with_scheme(json!({
        "kind": "second_order", "enrichment": {"threshold": 0.002},
    }))
    .unwrap();
    let periodic = json!({
        "west": {"periodic": {"bed_offset_m": 0.0}},
        "east": {"periodic": {"bed_offset_m": 0.0}},
        "south": "wall",
        "north": "wall",
    });
    source.boundaries = Some(serde_json::from_value(periodic).unwrap());
    reject(&source, "scheme.enrichment");
}

#[test]
fn the_staggered_scheme_refuses_what_it_does_not_compute() {
    let mut plain = with_scheme(json!({"kind": "staggered"})).unwrap();
    plain.dy = plain.dx;
    plain.boundaries = Some(Boundaries::default());
    plain.validate().unwrap();
    type Change = fn(&mut HydraulicStudy);
    let changes: [(Change, &str); 3] = [
        (|s| s.dx *= 2.0, "square cells"),
        (|s| s.gravity = 9.80665, "gravity"),
        (|s| s.cfl = 0.95, "cfl"),
    ];
    for (change, part) in changes {
        let mut study = plain.clone();
        change(&mut study);
        reject(&study, part);
    }
    let side = |value: Value| {
        let mut study = plain.clone();
        study.boundaries.as_mut().unwrap().north = serde_json::from_value(value).unwrap();
        study
    };
    let signal = |value: f64| json!({"constant": value});
    for (value, part) in [
        (
            json!({"supercritical_inflow": {"depth_m": signal(0.2), "inflow_m2_s": signal(1.0)}}),
            "supercritical_inflow",
        ),
        (
            json!({"river_inflow": {"discharge_m3_s": signal(1.0), "slope": 0.0}}),
            "river_inflow.slope",
        ),
        (
            json!({"river_level": {"stage_m": signal(1.0)}}),
            "river_level. Use level for a known downstream level, river_inflow for a known discharge, or normal_depth",
        ),
        (
            json!({"level": {"stage_m": signal(2.0), "tangent_m_s": signal(0.1)}}),
            "tangent_m_s",
        ),
        (
            json!({"discharge": {"inflow_m2_s": signal(2.0), "tangent_m_s": signal(0.1)}}),
            "tangent_m_s",
        ),
    ] {
        reject(&side(value), part);
    }
    for value in [
        json!("outflow"),
        json!({"level": {"stage_m": signal(2.0)}}),
        json!({"discharge": {"inflow_m2_s": signal(2.0)}}),
        json!({"river_inflow": {"discharge_m3_s": signal(0.0)}}),
    ] {
        side(value).validate().unwrap();
    }
}

/// Each segment of a side may have its own condition, among those that the scheme computes.
#[test]
fn the_staggered_scheme_accepts_its_conditions_on_segments_only() {
    let mut plain = with_scheme(json!({"kind": "staggered"})).unwrap();
    plain.dy = plain.dx;
    let signal = |value: f64| json!({"constant": value});
    let split = |value: Value| {
        let mut study = plain.clone();
        let mut faces = vec![0; study.nx];
        faces[0] = 1;
        let other: Boundary = serde_json::from_value(value).unwrap();
        study.boundaries = Some(Boundaries {
            south: Boundary::Segments {
                parts: vec![Boundary::Wall, other],
                faces,
            },
            ..Boundaries::default()
        });
        study
    };
    let mut outflow = vec![false; plain.nx];
    outflow[0] = true;
    let mut mask = plain.clone();
    mask.boundaries = Some(Boundaries {
        south: Boundary::Partition { outflow },
        ..Boundaries::default()
    });
    mask.validate().unwrap();
    for value in [
        json!("outflow"),
        json!({"level": {"stage_m": signal(2.0)}}),
        json!({"discharge": {"inflow_m2_s": signal(2.0)}}),
        json!({"river_inflow": {"discharge_m3_s": signal(0.0)}}),
    ] {
        split(value).validate().unwrap();
    }
    for value in [
        json!({"supercritical_inflow": {"depth_m": signal(0.2), "inflow_m2_s": signal(1.0)}}),
        json!({"river_level": {"stage_m": signal(1.0)}}),
        json!({"level": {"stage_m": signal(2.0), "tangent_m_s": signal(0.1)}}),
    ] {
        let study = split(value);
        reject(&study, "scheme staggered");
        reject(&study, "boundaries.south.segments[1]");
    }
}

/// A slope needs friction beside it, and only the staggered scheme reads that of an inflow.
#[test]
fn slopes_of_rivers_need_friction_and_their_scheme() {
    let source = |scheme: &str| {
        let mut study = with_scheme(json!({"kind": scheme})).unwrap();
        study.dy = study.dx;
        study.boundaries = Some(
            serde_json::from_value(json!({
                "west": {"river_inflow": {"discharge_m3_s": {"constant": 1.0}, "slope": 0.01}},
                "east": {"normal_depth": {"slope": 0.01}},
                "south": "wall",
                "north": "wall",
            }))
            .unwrap(),
        );
        study
    };
    let mut study = source("staggered");
    study.manning = None;
    reject(&study, "river_inflow needs a positive Manning coefficient");
    study.boundaries.as_mut().unwrap().west = Boundary::Wall;
    reject(&study, "normal_depth needs a positive Manning coefficient");
    let mut study = source("staggered");
    let rough = json!({
        "default": {"n": 0.03, "source": "Test"}, "zones": [], "zone_ids": vec![0; study.nx * study.ny]
    });
    study.manning = Some(serde_json::from_value(rough).unwrap());
    study.validate().unwrap();
    for scheme in ["first_order", "second_order"] {
        let mut other = source(scheme);
        other.manning.clone_from(&study.manning);
        reject(
            &other,
            "river_inflow.slope serves with scheme staggered only",
        );
    }
}

#[test]
fn a_linear_signal_gives_its_rate_until_the_next_knot() {
    let of = |interpolation: &str| -> hydroflow_model::hydraulic::Signal {
        serde_json::from_value(
            json!({"series": {"interpolation": interpolation, "samples": [
                {"time_s": 0.0, "value": 1.0}, {"time_s": 2.0, "value": 5.0},
                {"time_s": 6.0, "value": 3.0},
            ]}}),
        )
        .unwrap()
    };
    let rates =
        |interpolation| [0.0, 1.9, 2.0, 5.0, 6.0, 9.0].map(|t| of(interpolation).rate_at(t));
    assert_eq!(rates("linear"), [2.0, 2.0, -0.5, -0.5, 0.0, 0.0]);
    assert_eq!(rates("hold"), [0.0; 6]);
    assert_eq!(of("hold").largest(), 5.0);
}

use super::*;
use crate::{execution::wet::Summary, model::parse_case};
use serde_json::{Value, json};

fn fixture(id: &str) -> (Case, &'static Path) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let path = root.join("validation/cases").join(id).join("case.toml");
    let text = std::fs::read_to_string(path).unwrap();
    (parse_case(&text).unwrap(), root)
}

fn initial(study: &HydraulicStudy) -> Frame {
    Frame {
        h: study.h.clone(),
        qx: study.qx.clone(),
        qy: study.qy.clone(),
    }
}

#[test]
fn uniform_study_matches_last_cell_center_and_includes_both_open_ends() {
    let (case, root) = fixture(UNIFORM);
    let setup = Strip::new(&case).unwrap();
    let reference = reference::read(root, &case, &setup).unwrap();
    for direction in [Direction::X, Direction::Y] {
        let input = setup.study(&case, direction);
        input.study.validate().unwrap();
        let study = &input.study;
        let boundaries = study.boundaries.as_ref().unwrap();
        let (upstream, downstream, wall_a, wall_b) = match direction {
            Direction::X => (
                &boundaries.west,
                &boundaries.east,
                &boundaries.south,
                &boundaries.north,
            ),
            Direction::Y => (
                &boundaries.south,
                &boundaries.north,
                &boundaries.west,
                &boundaries.east,
            ),
        };
        assert!(matches!(wall_a, Boundary::Wall));
        assert!(matches!(wall_b, Boundary::Wall));
        assert!(matches!(
            upstream,
            Boundary::Discharge {
                inflow_m2_s: Signal::Constant(1.0),
                ..
            }
        ));
        let stage = setup.depth + 0.001;
        assert!(
            matches!(downstream, Boundary::Level { stage_m: Signal::Constant(actual), .. } if *actual == stage)
        );
        assert_eq!(
            (*study.bed.first().unwrap(), *study.bed.last().unwrap()),
            (0.099, 0.001)
        );
        let mut frame = initial(study);
        assert_eq!(
            setup.relative_error(direction, &frame, &reference).unwrap(),
            0.0
        );
        let expected = 0.05;
        let outlet = study.nx * study.ny - 1;
        match direction {
            Direction::X => frame.qx[0] += expected,
            Direction::Y => frame.qy[outlet] += expected,
        }
        let fault = setup.relative_error(direction, &frame, &reference).unwrap();
        assert!((fault - expected).abs() < 1e-14);
    }
}

#[test]
fn paired_decay_studies_are_identical_and_final_errors_use_the_locked_discharge() {
    let (case, root) = fixture(DECAY);
    let (invariant, _) = fixture(DECAY_INVARIANTS);
    let setup = Strip::new(&case).unwrap();
    let other = Strip::new(&invariant).unwrap();
    let reference = reference::read(root, &case, &setup).unwrap();
    let q_ref = reference[0][1];
    for direction in [Direction::X, Direction::Y] {
        let input = setup.study(&case, direction);
        let replay = other.study(&invariant, direction);
        assert_eq!(
            serde_json::to_vec(&input.study).unwrap(),
            serde_json::to_vec(&replay.study).unwrap()
        );
        assert_eq!(input.study.stop, Stop::Time(10.0));
        input.study.validate().unwrap();
        let mut frame = initial(&input.study);
        let longitudinal = match direction {
            Direction::X => &mut frame.qx,
            Direction::Y => &mut frame.qy,
        };
        longitudinal.fill(q_ref);
        let last = longitudinal.len() - 1;
        longitudinal[last] = q_ref * 1.14;
        let fault = setup.relative_error(direction, &frame, &reference).unwrap();
        assert!((fault - 0.14).abs() < 1e-14);
    }
}

#[test]
fn reversals_are_cellwise_and_persist_across_zero_and_recovery() {
    let (case, _) = fixture(DECAY_INVARIANTS);
    let setup = Strip::new(&case).unwrap();
    let input = setup.study(&case, Direction::Y);
    let mut frame = initial(&input.study);
    let mut signs = SignChanges::new(&input.study);
    signs.observe(Direction::Y.longitudinal(&frame));
    frame.qy[0] = 0.0;
    frame.qy[1] = -0.0;
    signs.observe(Direction::Y.longitudinal(&frame));
    assert_eq!(signs.count, 0);
    frame.qy[0] = -0.024;
    frame.qy[1] = -0.025;
    signs.observe(Direction::Y.longitudinal(&frame));
    frame.qy[0] = 0.0;
    signs.observe(Direction::Y.longitudinal(&frame));
    frame.qy[0] = 0.024;
    signs.observe(Direction::Y.longitudinal(&frame));
    assert_eq!(signs.count, 3);
}

fn summary() -> Value {
    json!({
        "steps": 10, "elapsed_s": 10.0,
        "boundary_balance": {
            "inflow_m3": 3.0, "outflow_m3": 3.0, "backflow_m3": 3.0,
            "first_backflow_s": 0.0, "first_approximate_outflow_s": null,
        }
    })
}

#[test]
fn boundary_ledgers_require_explicit_warning_fields_and_expected_presence() {
    let (case, _) = fixture(DECAY);
    let mut study = Strip::new(&case).unwrap().study(&case, Direction::X).study;
    let summary: Summary = serde_json::from_value(summary()).unwrap();
    summary.validate_boundary_balance(&study).unwrap();
    let serialized = serde_json::to_value(summary.boundary_balance.as_ref().unwrap()).unwrap();
    assert_eq!(serialized["first_backflow_s"], 0.0);
    assert!(serialized["first_approximate_outflow_s"].is_null());
    let absent: Summary = serde_json::from_value(json!({"steps": 10, "elapsed_s": 10.0})).unwrap();
    assert!(
        absent
            .validate_boundary_balance(&study)
            .unwrap_err()
            .contains("omitted")
    );
    study.boundaries = None;
    assert!(
        summary
            .validate_boundary_balance(&study)
            .unwrap_err()
            .contains("unexpected")
    );
    absent.validate_boundary_balance(&study).unwrap();
    assert!(
        serde_json::from_value::<Summary>(
            json!({"steps": 10, "elapsed_s": 10.0, "boundary_balance": null})
        )
        .is_err()
    );
}

#[test]
fn malformed_boundary_ledgers_fail_closed() {
    let (case, _) = fixture(DECAY);
    let study = Strip::new(&case).unwrap().study(&case, Direction::Y).study;
    for (field, invalid) in [
        ("inflow_m3", json!(-1.0)),
        ("backflow_m3", json!(4.0)),
        ("first_backflow_s", json!(null)),
        ("first_approximate_outflow_s", json!(10.0)),
        ("first_approximate_outflow_s", json!(-0.25)),
    ] {
        let mut payload = summary();
        payload["boundary_balance"][field] = invalid;
        let bad: Summary = serde_json::from_value(payload).unwrap();
        assert!(bad.validate_boundary_balance(&study).is_err(), "{field}");
    }
    let mut missing = summary();
    missing["boundary_balance"]
        .as_object_mut()
        .unwrap()
        .remove("first_approximate_outflow_s");
    assert!(serde_json::from_value::<Summary>(missing).is_err());
    let (case, _) = fixture(UNIFORM);
    let study = Strip::new(&case).unwrap().study(&case, Direction::Y).study;
    let wrong: Summary = serde_json::from_value(summary()).unwrap();
    assert!(
        wrong
            .validate_boundary_balance(&study)
            .unwrap_err()
            .contains("no free outlet")
    );
}

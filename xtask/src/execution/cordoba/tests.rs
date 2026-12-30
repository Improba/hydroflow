use super::*;
use inputs::Station;

fn fixture() -> Experiment {
    Experiment {
        id: 8,
        x_in: 0.003,
        q: 0.125,
        outlet_stage: 1.0,
        bed: vec![0.0; NX],
        depth: vec![1.0; NX],
        stations: std::array::from_fn(|i| Station {
            row: i + 4,
            x: 4.0 + 0.05 * i as f64,
            stage: 1.0,
        }),
    }
}

fn case() -> Case {
    crate::model::parse_case(include_str!(
        "../../../../validation/cases/m01-ressauts-obstacle/case.toml"
    ))
    .unwrap()
}

fn copied(study: &HydraulicStudy) -> Frame {
    Frame {
        h: study.h.clone(),
        qx: study.qx.clone(),
        qy: study.qy.clone(),
    }
}

#[test]
fn rejects_changed_registration_and_unknown_observation_fields() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut definition = case();
    inputs::registered(root, &definition).unwrap();
    definition.metric[0].threshold[0].value *= 2.0;
    assert!(inputs::registered(root, &definition).is_err());
    let unexpected = r#"{"row":4,"x":4.0,"stage":1.0,"offset":0.1}"#;
    assert!(serde_json::from_str::<Station>(unexpected).is_err());
}

#[test]
fn checks_secant_across_gap_and_excludes_forcing_row() {
    let mut input = fixture();
    input.stations[20].x += 0.5;
    input.check_stations().unwrap();
    input.stations[20].stage += 0.2;
    assert!(input.check_stations().is_err());
    input.stations[20].stage = 1.0;
    input.stations[20].row = input.outlet_row();
    assert!(input.check_stations().is_err());
    input.stations[20].row = 24;
    input.stations[20].x = 5.624;
    assert!(input.check_stations().is_err());
    input.stations[20].x = 5.5;
    input.stations[20].stage = f64::NAN;
    assert!(input.check_stations().is_err());
}

#[test]
fn full_grid_and_both_components_use_previous_l1() {
    let mut study = fixture().study();
    let last = NX * NY - 1;
    study.qy[last] = -1.0;
    let mut end = copied(&study);
    end.h[last] += 1.0;
    end.qx[last] -= 2.0;
    end.qy[last] = 2.0;
    let changes = Changes::between(&study, &end).unwrap();
    assert_eq!(changes.relative_depth_l1, 1.0 / (NX * NY) as f64);
    assert_eq!(
        changes.relative_discharge_l1,
        5.0 / (0.125 * (NX * NY) as f64 + 1.0)
    );
    end.qy.pop();
    assert!(Changes::between(&study, &end).is_err());
}

#[test]
fn rejects_zero_denominator_nonfinite_and_nonphysical_endpoints() {
    let mut study = fixture().study();
    let mut frame = copied(&study);
    frame.qy[0] = f64::INFINITY;
    assert!(Changes::between(&study, &frame).is_err());
    frame.qy[0] = 0.0;
    frame.h[0] = -1.0;
    assert!(Changes::between(&study, &frame).is_err());
    frame.h[0] = 0.0;
    assert!(Changes::between(&study, &frame).is_err());
    frame.h[0] = 1.0;
    study.qx.fill(0.0);
    assert!(Changes::between(&study, &frame).is_err());
    study.qx.fill(0.125);
    study.h.fill(0.0);
    assert!(Changes::between(&study, &frame).is_err());
}

#[test]
fn both_changes_strict_and_three_consecutive() {
    let mut count = 0;
    let limit = RELATIVE_CHANGE;
    let below = limit.next_down();
    for (depth, discharge, expected) in [
        (below, below, 1),
        (0.0, 0.0, 2),
        (below, limit, 0),
        (below, below, 1),
        (limit, below, 0),
        (below, 0.0, 1),
        (below, below, 2),
        (0.0, below, REQUIRED),
    ] {
        count = Changes {
            relative_depth_l1: depth,
            relative_discharge_l1: discharge,
        }
        .streak(count);
        assert_eq!(count, expected);
    }
}

#[test]
fn subcritical_cells_alone_do_not_guarantee_admissible_face_states() {
    let mut input = fixture();
    let study = input.study();
    study.validate().unwrap();
    input.check_faces(&study.h, &study.qx).unwrap();
    input.outlet_stage = 0.01;
    assert!(input.check_faces(&study.h, &study.qx).is_err());
    input.outlet_stage = 1.0;
    input.q = 50.0;
    assert!(input.check_faces(&study.h, &study.qx).is_err());
    input.q = 0.125;
    let mut dry_last_row = study.h;
    dry_last_row[NX * (NY - 1)] = 0.0;
    assert!(input.check_faces(&dry_last_row, &study.qx).is_err());
}

#[test]
fn first_sidewall_interpolates_stage_and_preserves_signed_residuals() {
    let mut input = fixture();
    let mut study = input.study();
    study.h[NX..].fill(42.0);
    let col = 266;
    input.stations[0].x = 0.5 * (input.center(col) + input.center(col + 1));
    study.bed[col] = 0.25;
    study.h[col + 1] = 1.75;
    input.stations[20].stage += 0.001;
    let score = input.score(&input.profile(&study)).unwrap();
    let first = score.stations[0].model_minus_observed_m;
    assert!((first - 0.5).abs() < 1e-12);
    assert_eq!(score.stations[20].model_minus_observed_m, 1.0 - 1.001);
    assert_eq!(score.maximum_absolute_error_m, first);
    assert!(score.mean_absolute_error_m > score.mean_signed_error_m);
    assert!((score.mean_absolute_error_m - 0.501 / 21.0).abs() < 1e-12);
}

#[test]
fn aggregation_rejects_missing_runs_and_detects_last_station_offset() {
    let mut input = fixture();
    let profile = input.profile(&input.study());
    let mut maxima = [input.score(&profile).unwrap().maximum_absolute_error_m; 8];
    let definition = case();
    let threshold = &definition.metric[0].threshold[0];
    let mut report = Outcome::default();
    verdict(&mut report, threshold, &[], &maxima).unwrap();
    assert_eq!(report.verdict, "pass");
    assert_eq!(report.metrics[0].value, 0.0);
    input.stations[20].stage += 2.0 * threshold.value;
    maxima[7] = input.score(&profile).unwrap().maximum_absolute_error_m;
    let mut report = Outcome::default();
    assert!(verdict(&mut report, threshold, &[], &maxima[..7]).is_err());
    verdict(&mut report, threshold, &[], &maxima).unwrap();
    assert_eq!(report.verdict, "fail");
    assert_eq!(report.metrics[0].value, maxima[7]);
    assert!(!report.metrics[0].comparisons[0].passed);
    let mut timeout = Outcome::default();
    verdict(&mut timeout, threshold, &[8], &maxima[..7]).unwrap();
    assert_eq!(timeout.verdict, "fail");
    assert!(timeout.reason.unwrap().contains("no convergence"));
    assert!(timeout.metrics.is_empty());
}

#[test]
fn cumulative_balance_uses_positive_flux_magnitudes_and_detects_surplus() {
    assert_eq!(balance(1.0, 1.5, 2.0, 1.5).unwrap(), (0.0, 2.0));
    assert_eq!(balance(1.0, 1.75, 2.0, 1.5).unwrap(), (0.25, 2.0));
    assert_eq!(balance(1.0, 1.25, 2.0, 1.5).unwrap(), (-0.25, 2.0));
    assert!(balance(1.0, 1.0, f64::INFINITY, 0.0).is_err());
}

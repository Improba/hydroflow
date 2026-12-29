use super::*;
use hydroflow_model::hydraulic::{Boundaries, Boundary, Stop};
use serde_json::{Value, json};

fn study() -> HydraulicStudy {
    HydraulicStudy {
        schema_version: 1,
        nx: 2,
        ny: 2,
        dx: 2.0,
        dy: 3.0,
        gravity: 1.0,
        cfl: 0.9,
        dry_depth: 0.125,
        bed: vec![0.0, 3.0, 1.0, 1.0],
        h: vec![4.0, 1.0, 0.125, 0.0],
        qx: vec![12.0, 0.0, 0.0, 0.0],
        qy: vec![16.0, 0.0, 0.0, 0.0],
        manning: None,
        boundaries: None,
        stop: Stop::Time(16.0),
    }
}

fn initial(s: &HydraulicStudy) -> History {
    let mut history = History::new(s);
    history
        .observe(s, 0, 0.0, &s.h, &s.qx, &s.qy, BoundaryBalance::default())
        .unwrap();
    history
}

#[test]
fn scalars_and_northern_map_rows_include_initial_and_unsampled_states() {
    let s = study();
    let mut history = initial(&s);
    let summary = history.summary().unwrap();
    assert_eq!(summary.initial_volume_m3.get(), 30.75);
    assert_eq!(summary.affected_volume_fraction.get(), 1.0 / 5.125);
    let v: Value = serde_json::from_slice(&history.maxima(&s).unwrap()).unwrap();
    assert_eq!(v["max_bed_step_ratio"], json!([0.0, 0.0, 0.75, 3.0]));
    assert_eq!(v["max_froude"], json!([0.0, 0.0, 2.5, 0.0]));
    let balance = BoundaryBalance {
        inflow_m3: 4.0,
        backflow_m3: 2.0,
        outflow_m3: 1.0,
        ..Default::default()
    };
    history
        .observe(&s, 1, 0.125, &[1.0; 4], &[0.0; 4], &[0.0; 4], balance)
        .unwrap();
    history
        .observe(&s, 2, 1.0, &s.h, &s.qx, &s.qy, balance)
        .unwrap();
    let summary = history.summary().unwrap();
    assert_eq!(summary.backflow_m3.get(), 2.0);
    assert_eq!(summary.residual_m3.get(), -3.0);
    assert_eq!(summary.relative_residual.unwrap().get(), 3.0 / 30.75);
    assert_eq!(summary.max_abs_residual_m3.get(), 9.75);
    assert_eq!(summary.max_residual_step, 1);
    assert_eq!(summary.min_dt_s.unwrap().get(), 0.125);
    assert_eq!(summary.median_dt_s.unwrap().get(), 0.5);
    assert_eq!(summary.max_affected_volume_fraction.get(), 0.75);
    let v: Value = serde_json::from_slice(&history.maxima(&s).unwrap()).unwrap();
    assert_eq!(v["max_bed_step_ratio"], json!([1.0, 2.0, 3.0, 3.0]));
}

#[test]
fn dry_volume_and_periodic_seam() {
    let mut s = study();
    s.h.fill(0.0);
    let history = initial(&s);
    let summary = history.summary().unwrap();
    assert!(summary.relative_residual.is_none());
    assert_eq!(summary.max_affected_volume_fraction.get(), 0.0);
    let samples = history.samples(0).unwrap();
    assert!(
        !samples
            .iter()
            .any(|row| row.name == "min_dt_s" || row.name == "relative_residual")
    );
    history.validate_series_prefix(1, 1, &samples).unwrap();

    s.boundaries = Some(Boundaries {
        west: Boundary::Periodic { bed_offset_m: -9.0 },
        east: Boundary::Periodic { bed_offset_m: 9.0 },
        ..Default::default()
    });
    s.h.fill(1.0);
    let history = initial(&s);
    let v: Value = serde_json::from_slice(&history.maxima(&s).unwrap()).unwrap();
    assert_eq!(v["max_bed_step_ratio"], json!([9.0, 9.0, 6.0, 6.0]));
}

#[test]
fn restored_history_checks_state_clock_maps_and_series() {
    let s = study();
    let mut history = initial(&s);
    let mut samples = history.samples(0).unwrap();
    history
        .observe(&s, 1, 1.0, &s.h, &s.qx, &s.qy, BoundaryBalance::default())
        .unwrap();
    let saved = serde_json::to_vec(&history).unwrap();
    let restored: History = serde_json::from_slice(&saved).unwrap();
    let restart = Restart {
        step: 1,
        time: 1.0,
        h: s.h.clone(),
        qx: s.qx.clone(),
        qy: s.qy.clone(),
        balance: Default::default(),
    };
    restored.validate_restore(&s, &restart).unwrap();
    samples.extend(restored.samples(1).unwrap());
    restored.validate_series_prefix(1, 2, &samples).unwrap();
    samples.pop();
    assert!(restored.validate_series_prefix(1, 2, &samples).is_err());
    let mut bad = restored.clone();
    bad.maxima.max_froude[0] = 0.0;
    assert!(bad.validate_restore(&s, &restart).is_err());
    assert!(serde_json::from_value::<Steps>(json!([0.5, 0.5])).is_err());
}

#[test]
#[ignore = "requires the local frozen A03 study export"]
fn a03_diagnostics_match_independent_smoke_trace() {
    use hydroflow_engine::solver2d::integrate;
    use std::{fs, path::Path};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let study: HydraulicStudy =
        serde_json::from_slice(&fs::read(root.join(".work/a03.json")).unwrap()).unwrap();
    assert_eq!(study.stop, Stop::Steps(500));
    let report: Value = serde_json::from_slice(
        &fs::read(root.join("validation/reports/gates/d1/boundaries/smoke.json")).unwrap(),
    )
    .unwrap();
    let case = report["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "a03-conservation-volume")
        .unwrap();
    let metrics = case["metrics"].as_array().unwrap();
    let metric = |name| {
        metrics.iter().find(|m| m["name"] == name).unwrap()["value"]
            .as_f64()
            .unwrap()
    };
    let run = &case["runs"][0];
    let mut history = History::new(&study);
    integrate(&study, None, None, |step, time, h, qx, qy, balance| {
        history
            .observe(&study, step, time, h, qx, qy, balance)
            .map_err(|e| e.to_string())?;
        Ok(true)
    })
    .unwrap();
    let s = history.summary().unwrap();
    let drift = s.max_abs_residual_m3.get() / s.initial_volume_m3.get();
    println!(
        "A03 diagnostics {} initial-volume-scaled max drift {drift:e}",
        serde_json::to_string(&s).unwrap()
    );
    assert_eq!(s.step_count, 500);
    assert_eq!(s.elapsed_s.get(), run["elapsed_s"].as_f64().unwrap());
    assert_eq!(
        s.initial_volume_m3.get(),
        run["conservation"]["initial_volume_m3"].as_f64().unwrap()
    );
    assert_eq!(
        s.max_residual_step,
        run["conservation"]["max_drift_step"].as_u64().unwrap() as u32
    );
    assert_eq!(drift, metric("volume-drift"));
    assert_eq!((-s.min_depth_m.get()).max(0.0), metric("min-depth"));
    assert!(drift <= 1e-11 && s.min_depth_m.get() >= 0.0);
}

#[test]
fn median_spans_checkpoint_and_resumed_updates() {
    let mut steps = Steps::default();
    for time in [4.0, 12.0, 13.0] {
        steps.add(time).unwrap();
    }
    assert_eq!(steps.stats(), (Some(1.0), Some(4.0)));
    let mut restored: Steps = serde_json::from_slice(&serde_json::to_vec(&steps).unwrap()).unwrap();
    // Absolute observation times give intervals 4, 8, 1, 2, 1, 6.
    for time in [15.0, 16.0, 22.0] {
        restored.add(time).unwrap();
    }
    assert_eq!(restored.stats(), (Some(1.0), Some(3.0)));
}

use super::*;
use hydroflow_engine::solver2d::integrate_threaded_with_workers;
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
        scheme: None,
        boundaries: None,
        structures: vec![],
        division: None,
        stop: Stop::Time(16.0),
    }
}

fn initial(s: &HydraulicStudy) -> History {
    let mut history = History::new(s);
    history
        .observe(
            s,
            0,
            0.0,
            [&s.h, &s.qx, &s.qy],
            BoundaryBalance::default(),
            &[],
            None,
        )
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
        .observe(
            &s,
            1,
            0.125,
            [&[1.0; 4], &[0.0; 4], &[0.0; 4]],
            balance,
            &[],
            None,
        )
        .unwrap();
    history
        .observe(&s, 2, 1.0, [&s.h, &s.qx, &s.qy], balance, &[], None)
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
        .observe(
            &s,
            1,
            1.0,
            [&s.h, &s.qx, &s.qy],
            BoundaryBalance::default(),
            &[],
            None,
        )
        .unwrap();
    let saved = serde_json::to_vec(&history).unwrap();
    let restored: History = serde_json::from_slice(&saved).unwrap();
    let restart = Restart {
        enriched: None,
        faces: None,
        openings: None,
        fine: None,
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
fn series_of_structures_keep_their_names_at_each_date() {
    let mut s = study();
    (s.dy, s.cfl, s.gravity) = (2.0, 0.25, 9.81);
    (s.qx, s.qy) = (vec![0.0; 4], vec![0.0; 4]);
    s.scheme = Some(serde_json::from_value(json!({"kind": "staggered"})).unwrap());
    s.structures = serde_json::from_value(json!([{
        "id": "weir", "line": [[2.0, 0.0], [2.0, 4.0]], "source": "Test",
        "openings": [
            {"top_m": 4.0, "contraction": 1.0, "coefficient": 1.0},
            {"bottom_m": 5.0, "coefficient": 1.0},
        ],
    }]))
    .unwrap();
    s.validate().unwrap();
    let flow = OpeningFlow {
        width_m: 4.0,
        ..OpeningFlow::default()
    };
    let mut history = History::new(&s);
    let mut samples = Vec::new();
    for time in 0..3 {
        history
            .observe(
                &s,
                time,
                time as f64,
                [&s.h, &s.qx, &s.qy],
                BoundaryBalance::default(),
                &[flow; 2],
                None,
            )
            .unwrap();
        samples.extend(history.samples(time as u32).unwrap());
    }
    history.validate_series_prefix(1, 3, &samples).unwrap();
    for (from, to) in [
        ("structure_1_volume_m3", "structure_2_volume_m3"),
        ("structure_1_volume_m3", "structure_1_width_m"),
        ("structure_0_volume_m3", "structure_0_volume_m3x"),
    ] {
        for time in 0..3 {
            let mut bad = samples.clone();
            for row in &mut bad {
                if row.elapsed_s == time && row.name == from {
                    row.name = to.to_owned();
                }
            }
            assert!(history.validate_series_prefix(1, 3, &bad).is_err(), "{to}");
        }
    }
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
            .observe(&study, step, time, [h, qx, qy], balance, &[], None)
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

fn multiblock_study() -> HydraulicStudy {
    let mut study = study();
    study.nx = 193;
    study.ny = 131;
    study.gravity = 9.81;
    let cells = study.nx * study.ny;
    study.bed = (0..cells).map(|i| (i % 19) as f64).collect();
    study.h = vec![0.0; cells];
    study.qx = vec![0.0; cells];
    study.qy = vec![0.0; cells];
    study
}

#[test]
fn workers_preserve_sparse_history_maps_and_signed_minimum() {
    let mut s = multiblock_study();
    let cells = s.h.len();
    let depths: Vec<_> = (0..cells)
        .map(|i| match i % 23 {
            0 => 2.0_f64.powi((i % 99) as i32 - 51),
            1 => 0.125,
            2 => 0.125_f64.next_up(),
            _ => f64::MIN_POSITIVE,
        })
        .collect();
    let qx: Vec<_> = (0..cells).map(|i| (i % 11) as f64 - 5.0).collect();
    let qy: Vec<_> = (0..cells).map(|i| (i % 7) as f64 - 3.0).collect();
    s.h.fill(f64::MIN_POSITIVE);
    s.h[255] = -0.0;
    s.h[256] = 0.0;
    let mut later = depths.clone();
    later[256] = 0.0;
    later[cells - 1] = -0.0;
    let states = [&s.h, &later, &depths];
    let mut serial = History::new(&s);
    let mut expected = Vec::new();
    for (i, h) in states.iter().enumerate() {
        serial
            .observe(
                &s,
                i as u64,
                i as f64,
                [h, &qx, &qy],
                BoundaryBalance::default(),
                &[],
                None,
            )
            .unwrap();
        expected.push(serde_json::to_vec(&serial).unwrap());
    }
    let caller = std::thread::current().id();
    let caller_only = std::rc::Rc::new(());
    for threads in [1, 2, 22] {
        let mut history = History::new(&s);
        let mut scratch = MapScratch::default();
        let mut maps = Maps::empty(cells);
        let mut maps_scratch = MapScratch::default();
        let count = integrate_threaded_with_workers(
            &s,
            None,
            None,
            threads,
            |step, _, _, _, _, workers| {
                assert_eq!(step, 0);
                assert_eq!(std::thread::current().id(), caller);
                assert_eq!(std::rc::Rc::strong_count(&caller_only), 1);
                assert_eq!(workers.count(), threads);
                for (i, h) in states.iter().enumerate() {
                    let state = maps
                        .observe(
                            &s,
                            &history.bed_steps,
                            [h, &qx, &qy],
                            Some((workers, &mut maps_scratch)),
                        )
                        .unwrap();
                    let expected_min = [-0.0, 0.0, f64::MIN_POSITIVE][i];
                    assert_eq!(state.min_depth.to_bits(), expected_min.to_bits());
                    history
                        .observe(
                            &s,
                            i as u64,
                            i as f64,
                            [h, &qx, &qy],
                            BoundaryBalance::default(),
                            &[],
                            Some((workers, &mut scratch)),
                        )
                        .unwrap();
                    assert_eq!(serde_json::to_vec(&history).unwrap(), expected[i]);
                }
                assert_eq!(history.maxima(&s).unwrap(), serial.maxima(&s).unwrap());
                Ok(false)
            },
        )
        .unwrap();
        assert_eq!(count, threads);
    }
}

#[test]
fn workers_preserve_first_error_and_partial_maps_and_can_reuse_scratch() {
    let s = multiblock_study();
    let cells = s.h.len();
    let terrain = bed_steps(&s);
    let h = vec![1.0; cells];
    let mut qx = vec![1.0; cells];
    let mut qy = vec![1.0; cells];
    qx[256] = f64::NAN;
    qy[512] = f64::INFINITY;
    let mut divergent = terrain.clone();
    divergent[255] = f64::INFINITY;
    let mut serial = Maps::empty(cells);
    let mut parallel = serial.clone();
    let mut scratch = MapScratch::default();
    integrate_threaded_with_workers(&s, None, None, 4, |_, _, _, _, _, workers| {
        for (bed, x, y, error_cell) in [
            (&divergent, &qx, &qy, 255),
            (&terrain, &qx, &qy, 256),
            (&terrain, &s.qx, &qy, 512),
        ] {
            let expected = serial.observe(&s, bed, [&h, x, y], None).err().unwrap();
            let actual = parallel
                .observe(&s, bed, [&h, x, y], Some((workers, &mut scratch)))
                .err()
                .unwrap();
            assert!(
                expected
                    .to_string()
                    .ends_with(&format!("cell {error_cell}"))
            );
            assert_eq!(actual.to_string(), expected.to_string());
            assert_eq!(
                serde_json::to_vec(&parallel).unwrap(),
                serde_json::to_vec(&serial).unwrap()
            );
        }

        let state = [&h[..], &s.qx, &s.qy];
        let expected = serial.observe(&s, &terrain, state, None).unwrap();
        let actual = parallel
            .observe(&s, &terrain, state, Some((workers, &mut scratch)))
            .unwrap();
        assert_eq!(actual.volume.to_bits(), expected.volume.to_bits());
        assert_eq!(actual.affected.to_bits(), expected.affected.to_bits());
        assert_eq!(actual.min_depth.to_bits(), expected.min_depth.to_bits());
        assert_eq!(
            serde_json::to_vec(&parallel).unwrap(),
            serde_json::to_vec(&serial).unwrap()
        );
        Ok(false)
    })
    .unwrap();
}

#![cfg(feature = "cuda")]

use hydroflow_engine::solver2d::BoundaryBalance;
use hydroflow_gpu::{Report, Session};
use hydroflow_model::hydraulic::{Boundaries, Boundary, HydraulicStudy, Stop};

const ROW_BYTES: u64 = size_of::<[f64; 4]>() as u64;

fn grid(nx: usize, ny: usize) -> HydraulicStudy {
    let n = nx * ny;
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: 1.0,
        dy: 1.0,
        gravity: 9.81,
        cfl: 0.45,
        dry_depth: 1e-6,
        bed: vec![0.0; n],
        h: vec![0.0; n],
        qx: vec![0.0; n],
        qy: vec![0.0; n],
        manning: None,
        scheme: None,
        boundaries: None,
        structures: vec![],
        division: None,
        stop: Stop::Steps(12),
    }
}

fn moving_grid(nx: usize, ny: usize) -> HydraulicStudy {
    let mut study = grid(nx, ny);
    study.h.fill(2.0);
    study.qx.fill(0.25);
    study.qy.fill(-0.125);
    study.boundaries = Some(Boundaries {
        east: Boundary::Outflow,
        south: Boundary::Outflow,
        ..Default::default()
    });
    study
}

#[derive(Clone)]
struct Snapshot {
    step: u64,
    time: f64,
    fields: [Vec<f64>; 3],
    balance: BoundaryBalance,
}

fn balance_bits(balance: BoundaryBalance) -> [Option<u64>; 5] {
    [
        Some(balance.inflow_m3.to_bits()),
        Some(balance.outflow_m3.to_bits()),
        Some(balance.backflow_m3.to_bits()),
        balance.first_backflow_s.map(f64::to_bits),
        balance.first_approximate_outflow_s.map(f64::to_bits),
    ]
}

fn check_snapshot(dense: &Snapshot, observed: &Snapshot) -> Result<(), String> {
    let step = dense.step;
    if observed.step != step || observed.time.to_bits() != dense.time.to_bits() {
        return Err(format!(
            "expected step {step} at t={}, got step {} at t={}",
            dense.time, observed.step, observed.time,
        ));
    }
    if balance_bits(observed.balance) != balance_bits(dense.balance) {
        return Err(format!(
            "step {step}: boundary balance differs: {:?} vs {:?}",
            dense.balance, observed.balance,
        ));
    }
    for (name, (expected, actual)) in ["h", "qx", "qy"]
        .into_iter()
        .zip(dense.fields.iter().zip(&observed.fields))
    {
        if actual.len() != expected.len() {
            return Err(format!("step {step}: wrong {name} field length"));
        }
        for (i, (&expected, &actual)) in expected.iter().zip(actual).enumerate() {
            if actual.to_bits() != expected.to_bits() {
                return Err(format!(
                    "step {step}: {name}[{i}] differs: {:#018x} vs {:#018x}",
                    expected.to_bits(),
                    actual.to_bits(),
                ));
            }
        }
    }
    Ok(())
}

fn trace(session: &mut Session<'_>, include: impl Fn(u64) -> bool) -> (Report, Vec<Snapshot>) {
    let mut selections = Vec::new();
    let mut snapshots = Vec::new();
    let report = session
        .run(
            |step, time| {
                selections.push((step, time.to_bits()));
                include(step)
            },
            |step, time, h, qx, qy, balance| {
                snapshots.push(Snapshot {
                    step,
                    time,
                    fields: [h.to_vec(), qx.to_vec(), qy.to_vec()],
                    balance,
                });
                Ok(true)
            },
        )
        .unwrap();
    assert!(report.completed);
    assert_eq!(
        selections.iter().map(|&(step, _)| step).collect::<Vec<_>>(),
        (0..=report.steps).collect::<Vec<_>>()
    );
    assert_eq!(
        snapshots
            .iter()
            .map(|state| (state.step, state.time.to_bits()))
            .collect::<Vec<_>>(),
        selections
            .into_iter()
            .filter(|&(step, _)| include(step))
            .collect::<Vec<_>>()
    );
    (report, snapshots)
}

fn paired(
    study: &HydraulicStudy,
    period_s: Option<u32>,
    include: impl Fn(u64) -> bool + Copy,
) -> (Report, Report, Vec<Snapshot>) {
    let (dense, expected) = trace(&mut Session::new(study, None, period_s).unwrap(), include);
    let (observed, actual) = trace(
        &mut Session::new_observed(study, None, period_s).unwrap(),
        include,
    );

    assert_eq!(dense.steps, observed.steps);
    assert_eq!(dense.time.to_bits(), observed.time.to_bits());
    assert_eq!(balance_bits(dense.balance), balance_bits(observed.balance));
    assert_eq!(expected.len(), actual.len());
    for (expected, actual) in expected.iter().zip(&actual) {
        check_snapshot(expected, actual).unwrap();
    }

    (dense, observed, actual)
}

fn field_bytes(report: &Report) -> u64 {
    report.stats["full_state_download_bytes"].as_u64().unwrap()
}

fn packed_bytes(snapshot: &Snapshot) -> u64 {
    let [h, qx, qy] = &snapshot.fields;
    h.iter()
        .zip(qx)
        .zip(qy)
        .filter(|&((&h, &qx), &qy)| h.to_bits() | qx.to_bits() | qy.to_bits() != 0)
        .count() as u64
        * ROW_BYTES
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn fully_wet_moving_fields_clock_and_open_boundary_balance_match() {
    let study = moving_grid(19, 11);
    let (_, observed, snapshots) = paired(&study, None, |_| true);
    assert_eq!(snapshots.len(), 13);
    assert!(observed.balance.outflow_m3 > 0.0);
    assert!(observed.balance.first_approximate_outflow_s.is_some());
    assert!(
        snapshots
            .iter()
            .all(|snapshot| { snapshot.fields[0].iter().all(|&h| h > study.dry_depth) })
    );
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn sparse_rows_keep_signed_zero_films_and_the_partial_final_block() {
    let mut study = grid(19, 11);
    let last = study.h.len() - 1;
    let signed_zero = 42;
    let film = 0.5 * study.dry_depth;
    study.h[signed_zero] = -0.0;
    study.h[127] = 1.0;
    study.h[last] = film;
    // Isolate the film so the last valid row must be packed on every step.
    study.bed[last - 1] = 1.0;
    study.bed[last - study.nx] = 1.0;

    let (dense, observed, snapshots) = paired(&study, None, |_| true);
    assert_eq!(snapshots.len(), 13);
    assert!(snapshots[1].fields[0][128] > 0.0);
    assert_eq!(
        snapshots[1].fields[0][signed_zero].to_bits(),
        (-0.0_f64).to_bits()
    );
    assert_eq!(snapshots[1].fields[0][last].to_bits(), film.to_bits());

    let initial_bytes = study.h.len() as u64 * ROW_BYTES;
    let subsequent_bytes: u64 = snapshots[1..].iter().map(packed_bytes).sum();
    assert!(subsequent_bytes > 0);
    assert_eq!(field_bytes(&dense), initial_bytes * snapshots.len() as u64);
    assert_eq!(field_bytes(&observed), initial_bytes + subsequent_bytes);
    assert!(field_bytes(&observed) < field_bytes(&dense));
    assert_eq!(
        observed.stats["device_buffer_bytes"].as_u64().unwrap(),
        dense.stats["device_buffer_bytes"].as_u64().unwrap() + initial_bytes + ROW_BYTES
    );

    let pristine = &snapshots[1];
    let mut changed = pristine.clone();
    changed.fields[0][signed_zero] = 0.0;
    let error = check_snapshot(pristine, &changed).unwrap_err();
    assert!(error.contains("step 1: h[42]"), "{error}");
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn retreat_clears_a_previous_sparse_row() {
    let mut study = grid(19, 11);
    let outlet = study.h.len() - 1;
    study.stop = Stop::Steps(4);
    study.gravity = 1.0;
    study.cfl = 0.875;
    study.dry_depth = f64::from_bits(1);
    study.h[outlet] = f64::from_bits(12);
    study.qx[outlet] = study.h[outlet];
    study.bed[outlet - 1] = 1.0;
    study.bed[outlet - study.nx] = 1.0;
    study.boundaries = Some(Boundaries {
        east: Boundary::Outflow,
        ..Default::default()
    });

    // At unit velocity the two updates remove 10 and 2 subnormal units.
    let (_, observed, snapshots) = paired(&study, None, |_| true);
    assert_eq!(snapshots.len(), 5);
    for (state, bits) in snapshots.iter().zip([12, 2, 0, 0, 0]) {
        assert_eq!(state.fields[0][outlet].to_bits(), bits);
        assert_eq!(state.fields[1][outlet].to_bits(), bits);
    }
    assert_eq!(observed.balance.outflow_m3.to_bits(), 12);
    assert_eq!(
        field_bytes(&observed),
        (study.h.len() as u64 + 1) * ROW_BYTES
    );
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn empty_payload_keeps_the_clock_and_selected_callbacks() {
    let mut study = grid(19, 11);
    study.stop = Stop::Time(2.5);
    let (dense, observed, snapshots) = paired(&study, Some(1), |_| true);
    assert_eq!(
        snapshots.iter().map(|state| state.time).collect::<Vec<_>>(),
        [0.0, 1.0, 2.0, 2.5]
    );
    assert!(snapshots.iter().all(|snapshot| packed_bytes(snapshot) == 0));
    let initial_bytes = study.h.len() as u64 * ROW_BYTES;
    assert_eq!(field_bytes(&dense), 4 * initial_bytes);
    assert_eq!(field_bytes(&observed), initial_bytes);

    let (dense, observed, snapshots) = paired(&study, Some(1), |step| step % 2 == 1);
    assert_eq!(
        snapshots.iter().map(|state| state.time).collect::<Vec<_>>(),
        [1.0, 2.5]
    );
    assert_eq!(field_bytes(&dense), 2 * initial_bytes);
    // No transport launches on a dry grid. The first selected state
    // needs a dense read, then each clock tick reuses its exact values.
    assert_eq!(observed.stats["launch_count"], 0);
    assert_eq!(field_bytes(&observed), initial_bytes);
}

/// Run with `cargo test --release --features cuda --test observation fully_wet_timing -- --ignored --nocapture`.
#[test]
#[cfg(not(debug_assertions))]
#[ignore = "release timing requires exclusive access to a CUDA device and NVRTC"]
fn fully_wet_timing() {
    use std::{hint::black_box, time::Instant};

    let mut study = moving_grid(137, 71);
    study.stop = Stop::Steps(100);
    for (trial, order) in [[false, true], [true, false], [false, true], [true, false]]
        .into_iter()
        .enumerate()
    {
        let mut clocks = Vec::new();
        for observed in order {
            let start = Instant::now();
            let mut session = if observed {
                Session::new_observed(&study, None, None)
            } else {
                Session::new(&study, None, None)
            }
            .unwrap();
            let setup = start.elapsed();
            let start = Instant::now();
            let mut calls = 0;
            let report = session
                .run(
                    |_, _| true,
                    |step, _, h, qx, qy, _| {
                        black_box((h, qx, qy));
                        if step == 100 {
                            assert!(h.iter().all(|&depth| depth > study.dry_depth));
                        }
                        calls += 1;
                        Ok(true)
                    },
                )
                .unwrap();
            let run = start.elapsed();
            assert!(report.completed);
            assert_eq!(report.steps, 100);
            assert_eq!(calls, 101);
            clocks.push((report.time.to_bits(), balance_bits(report.balance)));
            let mode = if observed { "observed" } else { "dense" };
            println!(
                "pair {} {mode} setup={setup:?} run={run:?} stats={}",
                trial + 1,
                report.stats,
            );
        }
        assert_eq!(clocks[0], clocks[1]);
    }
}

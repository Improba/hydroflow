use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Interpolation, Manning, Roughness, Sample, Scheme,
    Signal, Stop,
};

use super::super::{Restart, integrate_threaded_with_workers};
use super::{State, face_speeds};
use crate::Real;

mod fine;
mod portions;
mod river_levels;
mod rivers;
mod structures;

fn study(nx: usize, ny: usize, d: Real, stop: Stop) -> HydraulicStudy {
    let zero = vec![0.0; nx * ny];
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: d,
        dy: d,
        gravity: 9.81,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: zero.clone(),
        h: zero.clone(),
        qx: zero.clone(),
        qy: zero,
        manning: None,
        scheme: Some(Scheme::Staggered {}),
        boundaries: None,
        structures: vec![],
        division: None,
        stop,
    }
}

fn level(stage_m: Signal) -> Boundary {
    Boundary::Level {
        stage_m,
        tangent_m_s: Signal::Constant(0.0),
    }
}

fn discharge(inflow_m2_s: Signal) -> Boundary {
    Boundary::Discharge {
        inflow_m2_s,
        tangent_m_s: Signal::Constant(0.0),
    }
}

fn series(interpolation: Interpolation, samples: &[(Real, Real)]) -> Signal {
    let samples = samples.iter();
    Signal::Series {
        interpolation,
        samples: samples
            .map(|&(time_s, value)| Sample { time_s, value })
            .collect(),
    }
}

/// Every accepted state of a run.
fn run(
    study: &HydraulicStudy,
    from: Option<&Restart>,
    period_s: Option<u32>,
    threads: usize,
) -> Vec<Restart> {
    study.validate().unwrap();
    let mut states = vec![];
    let used = integrate_threaded_with_workers(
        study,
        from,
        period_s,
        threads,
        |step, time, [h, qx, qy], balance, extra, _| {
            states.push(Restart {
                step,
                time,
                h: h.to_vec(),
                qx: qx.to_vec(),
                qy: qy.to_vec(),
                balance,
                enriched: extra.save(),
                faces: extra.save_faces(),
                openings: extra.save_openings(),
                fine: extra.save_fine(),
            });
            Ok(true)
        },
    )
    .unwrap();
    assert_eq!(used, threads);
    states
}

/// Steps and dry ground, rough by zone, fed by a flood and a falling level.
fn flood() -> HydraulicStudy {
    let (nx, ny) = (24, 16);
    let mut s = study(nx, ny, 0.5, Stop::Time(6.0));
    let mut seed = 7_u32;
    for c in 0..nx * ny {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        s.bed[c] = 0.25 * Real::from((seed >> 28) % 6);
        if c % nx < 10 {
            s.h[c] = 2.5 - s.bed[c];
            s.qx[c] = 0.1 * s.h[c];
        }
    }
    let rough = |n: Real| Roughness {
        n,
        source: "Test".into(),
    };
    s.manning = Some(Manning {
        default: rough(0.03),
        zones: vec![rough(0.08)],
        zone_ids: (0..nx * ny).map(|c| usize::from(c % 5 == 0)).collect(),
    });
    let flood = [(0.0, 0.2), (1.7, 1.5), (4.3, 0.4)];
    let stage = [(0.0, 2.5), (2.6, 0.2), (5.1, 1.9)];
    s.boundaries = Some(Boundaries {
        west: discharge(series(Interpolation::Linear, &flood)),
        east: Boundary::Outflow,
        south: level(series(Interpolation::Hold, &stage)),
        north: Boundary::Wall,
    });
    s
}

#[test]
fn a_lake_stays_at_rest_around_an_island_and_beside_a_level() {
    let (nx, ny) = (20, 14);
    let mut s = study(nx, ny, 1.0, Stop::Steps(60));
    for c in 0..nx * ny {
        let (x, y) = ((c % nx) as Real - 9.0, (c / nx) as Real - 6.0);
        s.bed[c] = 2.6 * (-(x * x + y * y) / 9.0).exp() + 0.02 * x;
        s.h[c] = (2.0 - s.bed[c]).max(0.0);
    }
    assert!(s.h.contains(&0.0));
    s.boundaries = Some(Boundaries {
        west: level(Signal::Constant(2.0)),
        ..Boundaries::default()
    });
    for state in run(&s, None, None, 1) {
        for c in 0..nx * ny {
            assert!((state.h[c] - s.h[c]).abs() < 1e-12);
            assert!(state.qx[c].abs() < 1e-12 && state.qy[c].abs() < 1e-12);
        }
    }
}

#[test]
fn threads_and_restarts_do_not_change_a_bit() {
    let s = flood();
    let whole = run(&s, None, Some(2), 1);
    assert_eq!(whole, run(&s, None, Some(2), 3));
    for from in [0, 1, 2, 40, whole.len() - 2] {
        let saved = &whole[from];
        saved.validate(&s, Some(2)).unwrap();
        assert_eq!(whole[from..], run(&s, Some(saved), Some(2), 1));
    }
}

#[test]
fn a_restart_needs_the_face_speeds_of_its_own_scheme() {
    let s = flood();
    let saved = run(&s, None, None, 1).swap_remove(9);
    let mut bare = saved.clone();
    bare.faces = None;
    assert!(bare.validate(&s, None).is_err());
    let mut short = saved.clone();
    short.faces.as_mut().unwrap()[1].pop();
    assert!(short.validate(&s, None).is_err());
    let mut other = s;
    other.scheme = None;
    assert!(saved.validate(&other, None).is_err());
}

#[test]
fn volumes_through_the_sides_account_for_all_the_water() {
    let s = flood();
    let cell = s.dx * s.dy;
    let volume = |state: &Restart| cell * state.h.iter().sum::<Real>();
    let states = run(&s, None, None, 1);
    let start = volume(&states[0]);
    for state in &states {
        let b = state.balance;
        let expected = start + b.inflow_m3 - b.outflow_m3;
        assert!((volume(state) / expected - 1.0).abs() < 1e-12);
        assert!(state.h.iter().all(|&h| h >= 0.0));
    }
    let end = states.last().unwrap().balance;
    assert!(end.inflow_m3 > 0.0 && end.outflow_m3 > 0.0);
    assert_eq!((end.backflow_m3, end.first_backflow_s), (0.0, None));
}

#[test]
fn steps_stop_at_signal_samples_and_output_times() {
    let states = run(&flood(), None, Some(2), 1);
    let times: Vec<Real> = states.iter().map(|state| state.time).collect();
    for wanted in [1.7, 2.0, 2.6, 4.0, 4.3, 5.1, 6.0] {
        assert!(times.contains(&wanted), "{wanted}");
    }
    assert_eq!(times.last(), Some(&6.0));
}

/// The volume through an imposed discharge is the sum of the values that start each step.
#[test]
fn a_signal_holds_its_first_value_during_each_step() {
    let mut s = study(8, 1, 1.0, Stop::Time(5.0));
    s.h.fill(1.0);
    let signal = series(Interpolation::Linear, &[(0.0, 0.1), (5.0, 1.1)]);
    s.boundaries = Some(Boundaries {
        west: discharge(signal.clone()),
        ..Boundaries::default()
    });
    let states = run(&s, None, None, 1);
    let held: Real = states
        .windows(2)
        .map(|w| (w[1].time - w[0].time) * signal.value_at(w[0].time))
        .sum();
    let entered = states.last().unwrap().balance.inflow_m3;
    assert!((entered / held - 1.0).abs() < 1e-13, "{entered} {held}");
}

#[test]
fn the_courant_number_of_the_study_sets_the_step() {
    let first = |cfl: Real| {
        let mut s = study(6, 6, 2.0, Stop::Steps(1));
        s.h.fill(1.5);
        s.cfl = cfl;
        run(&s, None, None, 1)[1].time
    };
    let wave = 2.0 * (2.0 / 3.0 * 9.81 * 1.5 as Real).sqrt();
    assert!((first(0.9) / (0.9 * 2.0 / wave) - 1.0).abs() < 1e-14);
    assert!((first(0.3) / (0.3 * 2.0 / wave) - 1.0).abs() < 1e-14);
}

#[test]
fn dry_ground_waits_and_then_takes_the_flood() {
    let mut s = study(5, 4, 1.0, Stop::Steps(3));
    let still = run(&s, None, None, 1);
    assert_eq!(still.last().unwrap().time, 3.0);
    s.stop = Stop::Time(20.0);
    s.boundaries = Some(Boundaries {
        west: level(series(Interpolation::Hold, &[(0.0, -1.0), (10.0, 0.5)])),
        ..Boundaries::default()
    });
    let states = run(&s, None, None, 1);
    assert_eq!((states[1].time, states[1].h[0]), (10.0, 0.0));
    let end = states.last().unwrap();
    assert!(end.h.iter().all(|&h| h > 0.3), "{:?}", end.h);
}

/// Speeds of the faces from the cells, and back to the cells after a step.
#[test]
fn cell_discharges_become_face_speeds_except_across_banks() {
    let mut s = study(4, 1, 1.0, Stop::Steps(1));
    s.bed = vec![0.0, 0.0, 3.0, 0.0];
    s.h = vec![1.0, 3.0, 0.0, 1.0];
    s.qx = vec![1.0, 5.0, 0.0, 2.0];
    // The third cell is a bank for its left neighbour, whose water just reaches it.
    let [u, v] = face_speeds(&s, &State::initial(&s));
    assert_eq!(u, [1.0, 1.5, 0.0, 0.0, 2.0]);
    assert_eq!(v, [0.0; 8]);
    s.bed[2] = 2.5;
    // Lower, it lets the water run with its speed.
    let [u, _] = face_speeds(&s, &State::initial(&s));
    assert_eq!(u[2], 5.0 / 3.0);
}

#[test]
fn a_steady_channel_reports_the_same_discharge_in_every_cell() {
    let mut s = study(20, 3, 1.0, Stop::Time(1200.0));
    for c in 0..60 {
        s.bed[c] = 0.2 * (-((c % 20) as Real - 10.0).powi(2) / 6.0).exp();
        s.h[c] = 1.0 - s.bed[c];
    }
    s.manning = Some(Manning {
        default: Roughness {
            n: 0.03,
            source: "Test".into(),
        },
        zones: vec![],
        zone_ids: vec![],
    });
    s.boundaries = Some(Boundaries {
        west: discharge(Signal::Constant(0.4)),
        east: level(Signal::Constant(1.0)),
        ..Boundaries::default()
    });
    let end = run(&s, None, None, 2).pop().unwrap();
    for c in 0..60 {
        assert!((end.qx[c] - 0.4).abs() < 1e-6, "{}", end.qx[c]);
        assert!(end.qy[c].abs() < 1e-12);
    }
}

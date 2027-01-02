use hydroflow_model::hydraulic::{
    Boundaries, Boundary, Enrichment, HydraulicStudy, Manning, Roughness, Scheme, Signal, Stop,
};

use super::super::{Restart, integrate_threaded_with_workers};
use crate::Real;

pub(super) const G: Real = 9.81;

pub(super) fn study(
    nx: usize,
    ny: usize,
    d: Real,
    threshold: Option<Real>,
    stop: Stop,
) -> HydraulicStudy {
    let zero = vec![0.0; nx * ny];
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx: d,
        dy: d,
        gravity: G,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: zero.clone(),
        h: zero.clone(),
        qx: zero.clone(),
        qy: zero,
        manning: None,
        scheme: Some(Scheme::SecondOrder {
            enrichment: threshold.map(|threshold| Enrichment { threshold }),
        }),
        boundaries: None,
        structures: vec![],
        division: None,
        stop,
    }
}

pub(super) fn rough(n: Real) -> Option<Manning> {
    Some(Manning {
        default: Roughness {
            n,
            source: "Test".into(),
        },
        zones: vec![],
        zone_ids: vec![],
    })
}

/// Every accepted state of a run.
pub(super) fn run(study: &HydraulicStudy, from: Option<&Restart>, threads: usize) -> Vec<Restart> {
    let mut states = vec![];
    let used = integrate_threaded_with_workers(
        study,
        from,
        None,
        threads,
        |step, time, [h, qx, qy], balance, enriched, _| {
            if let Some((region, ..)) = enriched.region {
                let mut cells = region.cells.flags().zip(region.near.flags());
                assert!(cells.all(|(cell, near)| near || !cell), "step {step}");
            }
            states.push(Restart {
                step,
                time,
                h: h.to_vec(),
                qx: qx.to_vec(),
                qy: qy.to_vec(),
                balance,
                enriched: enriched.save(),
                faces: None,
                openings: None,
                fine: None,
            });
            Ok(true)
        },
    )
    .unwrap();
    assert_eq!(used, threads);
    states
}

pub(super) fn volume(state: &Restart) -> Real {
    state.h.iter().sum()
}

/// Water released over random steps, with dry ground, friction and enrichment.
fn rubble(threshold: Option<Real>) -> HydraulicStudy {
    let (nx, ny) = (24, 16);
    let mut s = study(nx, ny, 0.5, threshold, Stop::Steps(120));
    let mut seed = 7_u32;
    for c in 0..nx * ny {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        s.bed[c] = 0.25 * Real::from((seed >> 28) % 6);
        if c % nx < 10 {
            s.h[c] = 2.5 - s.bed[c];
        }
    }
    s.manning = rough(0.03);
    s
}

#[test]
fn a_lake_stays_at_rest_around_an_island_and_beside_open_sides() {
    for threshold in [None, Some(0.0)] {
        let (nx, ny) = (20, 14);
        let mut s = study(nx, ny, 1.0, threshold, Stop::Steps(60));
        for c in 0..nx * ny {
            let (x, y) = ((c % nx) as Real - 9.0, (c / nx) as Real - 6.0);
            s.bed[c] = 2.6 * (-(x * x + y * y) / 9.0).exp() + 0.02 * x;
            s.h[c] = (2.0 - s.bed[c]).max(0.0);
        }
        assert!(s.h.contains(&0.0));
        s.boundaries = Some(Boundaries {
            west: Boundary::Level {
                stage_m: Signal::Constant(2.0),
                tangent_m_s: Signal::Constant(0.0),
            },
            ..Boundaries::default()
        });
        let states = run(&s, None, 1);
        for state in &states {
            for c in 0..nx * ny {
                assert!((state.h[c] - s.h[c]).abs() < 1e-12);
                assert!(state.qx[c].abs() < 1e-11 && state.qy[c].abs() < 1e-11);
            }
        }
    }
}

/// Fast water in every direction, which can drain a cell within one step.
fn burst(mut seed: u32, threshold: Option<Real>) -> HydraulicStudy {
    let n = 15;
    let mut s = study(n, n, 1.0, threshold, Stop::Steps(40));
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        Real::from(seed >> 16) / 65536.0
    };
    for c in 0..n * n {
        s.h[c] = 0.02 + 2.0 * next();
        s.qx[c] = s.h[c] * 30.0 * (next() - 0.5);
        s.qy[c] = s.h[c] * 30.0 * (next() - 0.5);
    }
    s
}

/// A halved step stands out from the full one after it.
fn retried(states: &[Restart]) -> bool {
    let dt = |i: usize| states[i + 1].time - states[i].time;
    (0..states.len() - 2).any(|i| dt(i) < 0.6 * dt(i + 1))
}

#[test]
fn wetting_and_retried_steps_keep_volume_and_positive_depths() {
    for threshold in [None, Some(0.0), Some(0.05)] {
        let (rubble, burst) = (rubble(threshold), burst(802, threshold));
        let thrown = run(&burst, None, 1);
        assert!(retried(&thrown));
        for states in [run(&rubble, None, 1), thrown] {
            let start = volume(&states[0]);
            for s in &states {
                assert!((volume(s) / start - 1.0).abs() < 1e-13);
                assert!(s.h.iter().all(|&h| h >= 0.0));
            }
        }
    }
}

#[test]
fn threads_and_restarts_do_not_change_a_bit() {
    for threshold in [None, Some(0.0), Some(0.05)] {
        for s in [rubble(threshold), burst(802, threshold)] {
            let whole = run(&s, None, 1);
            assert_eq!(whole, run(&s, None, 3));
            for from in [1, 2, 3, 5, 26, 39] {
                let saved = &whole[from];
                saved.validate(&s, None).unwrap();
                assert_eq!(whole[from..], run(&s, Some(saved), 1));
            }
        }
    }
}

#[test]
fn a_restart_must_match_the_enrichment_of_the_study() {
    let (plain, rich) = (rubble(None), rubble(Some(0.05)));
    let saved = run(&rich, None, 1).swap_remove(9);
    assert!(saved.validate(&plain, None).is_err());
    let mut broken = saved.clone();
    broken.enriched.as_mut().unwrap().vertical.pop();
    assert!(broken.validate(&rich, None).is_err());
    let mut bare = saved;
    bare.enriched = None;
    assert!(bare.validate(&rich, None).is_err());
}

#[test]
fn smooth_flow_converges_at_second_order() {
    let run = |n: usize| {
        let mut s = study(n, 1, 100.0 / n as Real, None, Stop::Time(4.0));
        for i in 0..n {
            let x = (i as Real + 0.5) / n as Real - 0.5;
            s.h[i] = 1.0 + 0.1 * (-200.0 * x * x).exp();
        }
        run(&s, None, 1).pop().unwrap().h
    };
    let finest = run(1600);
    let error = |n: usize| {
        let ratio = 1600 / n;
        let means = finest
            .chunks(ratio)
            .map(|c| c.iter().sum::<Real>() / ratio as Real);
        let h = run(n);
        h.iter()
            .zip(means)
            .map(|(a, b)| (a - b).abs())
            .sum::<Real>()
            / n as Real
    };
    let errors = [100, 200, 400].map(error);
    for pair in errors.windows(2) {
        let order = (pair[0] / pair[1]).log2();
        assert!(order > 1.7, "{errors:?}");
    }
}

#[test]
fn uniform_flow_down_a_slope_stays_uniform() {
    let (nx, slope, h, n): (usize, Real, Real, Real) = (32, 0.02, 0.4, 0.033);
    let speed = h.powf(2.0 / 3.0) * slope.sqrt() / n;
    for d in [0.5, 10.0] {
        let mut s = study(nx, 1, d, None, Stop::Steps(400));
        for i in 0..nx {
            s.bed[i] = -slope * d * i as Real;
            s.h[i] = h;
            s.qx[i] = h * speed;
        }
        s.manning = rough(n);
        let fall = slope * d * nx as Real;
        s.boundaries = Some(Boundaries {
            west: Boundary::Periodic { bed_offset_m: fall },
            east: Boundary::Periodic {
                bed_offset_m: -fall,
            },
            ..Boundaries::default()
        });
        let end = run(&s, None, 1).pop().unwrap();
        for i in 0..nx {
            assert!((end.h[i] / h - 1.0).abs() < 1e-11, "{}", end.h[i]);
            assert!((end.qx[i] / (h * speed) - 1.0).abs() < 1e-10);
        }
    }
}

/// Period of the first standing wave of a closed basin with k h = 1.
fn period(threshold: Option<Real>, turned: bool) -> Real {
    let (n, h) = (48, 10.0);
    let length = std::f64::consts::PI as Real * h;
    let (nx, ny) = if turned { (3, n) } else { (n, 3) };
    let mut s = study(nx, ny, length / n as Real, threshold, Stop::Time(9.0));
    for c in 0..nx * ny {
        let i = if turned { c / nx } else { c % nx };
        let x = (i as Real + 0.5) / n as Real;
        s.h[c] = h + 0.01 * (std::f64::consts::PI as Real * x).cos();
    }
    let states = run(&s, None, 1);
    let above = |s: &Restart| s.h[0] - h;
    let zeros: Vec<Real> = states
        .windows(2)
        .filter(|w| above(&w[0]) * above(&w[1]) < 0.0)
        .map(|w| {
            let (a, b) = (above(&w[0]), above(&w[1]));
            w[0].time + (w[1].time - w[0].time) * a / (a - b)
        })
        .collect();
    2.0 * (zeros[1] - zeros[0])
}

#[test]
fn enrichment_gives_waves_their_dispersion_along_both_axes() {
    let k: Real = 0.1;
    let airy = std::f64::consts::TAU as Real / (G * k * (1.0 as Real).tanh()).sqrt();
    let long = std::f64::consts::TAU as Real / (k * (G * 10.0).sqrt());
    for turned in [false, true] {
        let plain = period(None, turned);
        let rich = period(Some(0.0), turned);
        assert!((plain / long - 1.0).abs() < 0.01, "{plain} {long}");
        assert!((rich / airy - 1.0).abs() < 0.02, "{rich} {airy}");
    }
    assert!(airy / long > 1.14);
}

#[test]
fn enrichment_stays_where_the_threshold_asks_for_it() {
    let mut s = study(200, 1, 2.0, Some(0.01), Stop::Time(6.0));
    for i in 0..200 {
        let x = (i as Real - 60.0) / 5.0;
        s.h[i] = 10.0 + 0.5 * (-x * x).exp();
    }
    let shares: Vec<usize> = run(&s, None, 1)
        .iter()
        .map(|s| {
            let cells = &s.enriched.as_ref().unwrap().cells;
            // Far water that has not moved is plain after the first choice.
            assert!(s.step < 7 || cells[199] & super::region::ON == 0);
            cells
                .iter()
                .filter(|&&f| f & super::region::ON != 0)
                .count()
        })
        .collect();
    assert_eq!(shares[0], 200);
    assert!((5..100).contains(&shares[12]), "{shares:?}");
    // A wave close to the threshold does not switch at every choice.
    let off = shares[25..].iter().filter(|&&n| n == 0).count();
    assert_eq!(off, 0, "{shares:?}");
}

#[test]
fn a_dry_bank_beside_a_side_does_not_push_still_water() {
    let level = Boundary::Level {
        stage_m: Signal::Constant(0.5),
        tangent_m_s: Signal::Constant(0.0),
    };
    for (threshold, west) in [
        (None, Boundary::Wall),
        (None, level.clone()),
        (Some(0.0), Boundary::Wall),
        (Some(0.0), level),
    ] {
        let mut s = study(3, 1, 1.0, threshold, Stop::Steps(20));
        s.bed = vec![0.0, 1.0, 1.0];
        s.h[0] = 0.5;
        s.boundaries = Some(Boundaries {
            west,
            ..Boundaries::default()
        });
        let end = run(&s, None, 1).pop().unwrap();
        assert!(end.qx[0].abs() < 1e-14 && (end.h[0] - 0.5).abs() < 1e-14);
    }
}

#[test]
fn enriched_uniform_flow_crosses_open_sides_unchanged() {
    let (n, slope, h, roughness): (usize, Real, Real, Real) = (30, 0.02, 0.5, 0.02);
    let q = h.powf(5.0 / 3.0) * slope.sqrt() / roughness;
    for turned in [false, true] {
        let (nx, ny) = if turned { (3, n) } else { (n, 3) };
        let mut s = study(nx, ny, 2.0, Some(0.0), Stop::Steps(200));
        for c in 0..nx * ny {
            let i = if turned { c / nx } else { c % nx };
            s.bed[c] = -slope * 2.0 * i as Real;
            s.h[c] = h;
        }
        s.manning = rough(roughness);
        let inflow = Boundary::SupercriticalInflow {
            depth_m: Signal::Constant(h),
            inflow_m2_s: Signal::Constant(q),
            tangent_m_s: Signal::Constant(0.0),
        };
        let walls = Boundaries::default();
        s.boundaries = Some(if turned {
            s.qy.fill(q);
            Boundaries {
                south: inflow,
                north: Boundary::Outflow,
                ..walls
            }
        } else {
            s.qx.fill(q);
            Boundaries {
                west: inflow,
                east: Boundary::Outflow,
                ..walls
            }
        });
        let end = run(&s, None, 1).pop().unwrap();
        assert!(end.h.iter().all(|v| (v / h - 1.0).abs() < 1e-11));
    }
}

#[test]
fn pressure_never_moves_water_below_a_high_dry_threshold() {
    let mut s = rubble(Some(0.0));
    s.dry_depth = 0.05;
    for h in &mut s.h {
        *h = if *h > 0.05 { *h } else { 0.0 };
    }
    for state in &run(&s, None, 1)[..100] {
        state.validate(&s, None).unwrap();
    }
}

#[test]
fn an_isolated_puddle_keeps_its_time_step_and_friction() {
    let mut s = study(3, 3, 1.0, None, Stop::Time(100.0));
    s.bed = vec![1.0; 9];
    (s.bed[4], s.h[4], s.qx[4]) = (0.0, 0.5, 0.05);
    s.manning = rough(0.05);
    let states = run(&s, None, 1);
    assert!(states.len() > 100);
    // Water shut in by dry banks slows by friction alone: dq/dt = -g n² q² / h^(7/3).
    let rate = G * 0.05 * 0.05 / (0.5 as Real).powf(7.0 / 3.0);
    let exact = 0.05 / (1.0 + rate * 0.05 * 100.0);
    let end = states.last().unwrap().qx[4];
    assert!((end / exact - 1.0).abs() < 0.01, "{end} {exact}");
    s.scheme = None;
    // At first order the banks stop it as walls do.
    let first = run(&s, None, 1).pop().unwrap().qx[4];
    assert!(first.abs() < 1e-9, "{first}");
}

/// Critical flow over a crest needs a head of 1.5 (q^2/g)^(1/3). The margin
/// allows for the loss at vertical faces.
#[test]
fn vertical_steps_do_not_raise_a_sill() {
    let (q, bed) = (1.0, |x: Real| if x > 25.0 && x < 35.0 { 1.0 } else { 0.0 });
    let mut study = study(120, 1, 0.5, None, Stop::Time(120.0));
    for i in 0..120 {
        let x = 0.5 * (i as Real + 0.5);
        study.bed[i] = bed(x);
        study.h[i] = if x < 25.0 { 1.7 } else { 0.0 };
    }
    study.boundaries = Some(Boundaries {
        west: Boundary::Discharge {
            inflow_m2_s: Signal::Constant(q),
            tangent_m_s: Signal::Constant(0.0),
        },
        east: Boundary::Outflow,
        south: Boundary::Wall,
        north: Boundary::Wall,
    });
    let states = run(&study, None, 1);
    let h = states.last().unwrap().h[20];
    let head = h + q * q / (2.0 * G * h * h) - 1.0;
    let ideal = 1.5 * (q * q / G).cbrt();
    assert!(
        (head / ideal - 1.0).abs() < 0.1,
        "head {head}, ideal {ideal}"
    );
}

#[test]
fn still_water_ignores_films_on_banks_and_falling_beds_at_open_sides() {
    let still = |s: &HydraulicStudy, limit: Real| {
        for state in run(s, None, 1) {
            let most = state.qx.iter().fold(0.0, |a: Real, q| a.max(q.abs()));
            assert!(most < limit, "{most} at step {}", state.step);
        }
    };
    for film in [1e-12, 1e-9, 1e-6] {
        let mut s = study(3, 1, 1.0, None, Stop::Steps(50));
        s.bed = vec![0.0, 1.0, 1.0];
        s.h = vec![0.5, film, film];
        still(&s, 10.0 * film);
    }
    let mut s = study(3, 1, 1.0, None, Stop::Steps(3000));
    s.bed = vec![1.8, 1.8, 0.46];
    s.h = s.bed.iter().map(|z| 3.0 - z).collect();
    let level = || Boundary::Level {
        stage_m: Signal::Constant(3.0),
        tangent_m_s: Signal::Constant(0.0),
    };
    s.boundaries = Some(Boundaries {
        west: level(),
        east: level(),
        south: Boundary::Wall,
        north: Boundary::Wall,
    });
    still(&s, 1e-12);
}

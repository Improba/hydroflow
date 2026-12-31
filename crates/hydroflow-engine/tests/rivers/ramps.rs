//! Levels that cross the ground during a step, and sides that hardly let water through.

use hydroflow_engine::solver2d::Restart;
use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Interpolation, Signal};

use super::{hard::everywhere, support::*};

/// One dry cell at zero beside a level.
fn pit(size: f64, points: &[(f64, f64)]) -> HydraulicStudy {
    let seconds = points.last().unwrap().0;
    let mut s = dry((1, 1), [size, size], |_, _| 0.0, seconds);
    let stage_m = series(points);
    sides(&mut s, Boundary::Wall, Boundary::RiverLevel { stage_m });
    s
}

/// Volume of critical flow over a bed at zero, for a depth that changes linearly.
fn critical(width: f64, depths: [f64; 2], seconds: f64) -> f64 {
    let whole = |d: f64| 0.4 * d.max(0.0).powf(2.5);
    let [a, b] = depths;
    width * G.sqrt() * (whole(b) - whole(a)) / (b - a) * seconds
}

#[test]
fn a_dry_wait_costs_a_few_steps() {
    // The level needs 1000 s to reach the ground and 100 s to rise by 0.1 m.
    let rising = 100.0;
    let s = pit(0.5, &[(0.0, -1.0), (1000.0 + rising, 0.1)]);
    everywhere(&s, |s, states| {
        let wait = states.iter().filter(|x| x.time < 1000.0).count();
        assert!(wait < 12, "{:?} {wait}", s.scheme);
        // At rest near the level, two waves cross the cell in each step.
        let fastest = 2.0 * (G * 0.1_f64).sqrt();
        assert!(states.len() < 20 + (rising * fastest / (0.5 * s.cfl)) as usize);
        assert!((states.last().unwrap().h[0] / 0.1 - 1.0).abs() < 0.02);
    });
}

#[test]
fn a_level_that_passes_the_ground_gives_its_critical_volume() {
    // The cell is so wide that its water never slows the inflow.
    for points in [
        [(0.0, -9.0), (9.0, 1.0)],
        [(0.0, -0.1), (2.0, 1.0)],
        [(0.0, 1.0), (9.0, -0.5)],
    ] {
        let s = pit(1000.0, &points);
        let volume = critical(1000.0, [points[0].1, points[1].1], points[1].0);
        everywhere(&s, |s, states| {
            let entered = states.last().unwrap().balance.inflow_m3;
            let error = entered / volume - 1.0;
            assert!(error.abs() < 0.002, "{:?} {points:?} {error}", s.scheme);
            assert!(states.len() < 8);
        });
    }
}

#[test]
fn a_rough_bank_does_not_cut_a_rise_into_tiny_steps() {
    // The level reaches 200 cells at different times within two seconds.
    let bed = |_, j: usize| ((j * 73) % 200) as f64 * 0.005;
    let mut s = dry((1, 200), [10.0, 10.0], bed, 2.0);
    let stage_m = series(&[(0.0, 0.0), (2.0, 1.0)]);
    sides(&mut s, Boundary::RiverLevel { stage_m }, Boundary::Wall);
    let volume: f64 = (0..200)
        .map(|j| critical(10.0, [-bed(0, j), 1.0 - bed(0, j)], 2.0))
        .sum();
    for scheme in [first(), second()] {
        s.scheme = scheme;
        let states = run(&s, None, 1);
        assert!(states.len() < 30, "{}", states.len());
        let entered = states.last().unwrap().balance.inflow_m3;
        assert!((0.9..1.0).contains(&(entered / volume)), "{entered}");
        for at in [1, states.len() / 2] {
            assert_eq!(run(&s, Some(&states[at]), 3), states[at..]);
        }
    }
}

#[test]
fn only_a_jump_keeps_its_earlier_value_at_the_end_of_a_step() {
    let (start, stop) = (1e6, 1e6 + 1e-3);
    let mut linear = dry((1, 1), [1.0, 1.0], |_, _| 0.0, stop);
    let points = [(0.0, 0.0), (start, 0.0), (stop, 1.0)];
    sides(&mut linear, river(series(&points)), Boundary::Wall);
    everywhere(&linear, |_, states| {
        let entered = states.last().unwrap().balance.inflow_m3;
        assert!((entered / (0.5 * (stop - start)) - 1.0).abs() < 1e-12);
    });
    let mut held = linear.clone();
    let mut jump = series(&[(0.0, 0.0), (start, 0.5), (stop, 1.0)]);
    if let Signal::Series { interpolation, .. } = &mut jump {
        *interpolation = Interpolation::Hold;
    }
    sides(&mut held, river(jump), Boundary::Wall);
    everywhere(&held, |_, states| {
        let entered = states.last().unwrap().balance.inflow_m3;
        assert!((entered / (0.5 * (stop - start)) - 1.0).abs() < 1e-12);
    });
}

/// Kinetic and potential energy above a bed at zero, per unit mass and width.
fn energy(s: &HydraulicStudy, x: &Restart) -> f64 {
    let cell = |c: usize| {
        let h = x.h[c];
        let discharge = x.qx[c].hypot(x.qy[c]);
        let kinetic = if h > 1e-6 {
            0.5 * discharge * discharge / h
        } else {
            0.0
        };
        kinetic + G * h * (0.5 * h + s.bed[c])
    };
    (0..x.h.len()).map(cell).sum()
}

#[test]
fn a_side_that_hardly_lets_water_through_acts_almost_as_a_wall() {
    let bed = |i, _| [0.08, 0.04, 0.0][i];
    let mut s = dry((3, 1), [1.0, 1.0], bed, 4.0);
    s.h = vec![0.0, 0.0015, 0.003];
    s.manning = rough(1e-6);
    let most = |s: &HydraulicStudy, states: &[Restart]| {
        let all = states.iter().map(|x| energy(s, x));
        all.fold(0.0, f64::max) / energy(s, &states[0])
    };
    let walls = |s: &HydraulicStudy| {
        let mut walls = s.clone();
        walls.boundaries = None;
        run(&walls, None, 1)
    };
    let small = |discharge| river(Signal::Constant(discharge));
    for side in [small(1e-12), small(1e-8), small(1e-6), normal(1e-22)] {
        let outlet = matches!(side, Boundary::NormalDepth { .. });
        sides(&mut s, Boundary::Wall, side);
        everywhere(&s, |s, states| {
            if outlet && s.scheme.is_none() {
                // The first order makes this film supercritical, between walls too
                // (S-19). It then leaves freely, whatever the slope outside.
                return;
            }
            let (here, wall) = (most(s, states), most(s, &walls(s)));
            assert!(here < wall + 1e-3, "{:?} {here} {wall}", s.scheme);
        });
    }
    // The states tend to those between walls, except for the pressure of enriched cells.
    sides(&mut s, Boundary::Wall, small(1e-13));
    for scheme in [first(), second()] {
        s.scheme = scheme;
        let (here, wall) = (run(&s, None, 1), walls(&s));
        assert_eq!(here.len(), wall.len());
        let (a, b) = (here.last().unwrap(), wall.last().unwrap());
        assert!(a.h.iter().zip(&b.h).all(|(a, b)| (a - b).abs() < 1e-9));
    }
}

#[test]
fn a_slow_river_enters_and_leaves_in_uniform_flow() {
    // Froude numbers from 0.01 to 0.3.
    for slope in [1e-6_f64, 1e-5, 1e-4, 1e-3] {
        let (n, h) = (0.035, 2.0_f64);
        let u = h.powf(2.0 / 3.0) * slope.sqrt() / n;
        let bed = |i, _| -slope * 20.0 * i as f64;
        let mut s = dry((6, 1), [20.0, 20.0], bed, 2000.0);
        (s.h, s.qx, s.manning) = (vec![h; 6], vec![h * u; 6], rough(n));
        let inlet = river(Signal::Constant(20.0 * h * u));
        sides(&mut s, inlet, normal(slope));
        everywhere(&s, |s, states| {
            let depths = &states.last().unwrap().h;
            assert!(
                depths.iter().all(|d| (d / h - 1.0).abs() < 1e-12),
                "{:?}",
                s.scheme
            );
        });
    }
}

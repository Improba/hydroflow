//! Sudden, thin and opposing water beside rivers, which once ran away or was missed.

use hydroflow_engine::solver2d::Restart;
use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Scheme, Signal, Stop};

use super::support::*;

fn schemes() -> [Option<Scheme>; 3] {
    [first(), second(), enriched()]
}

/// One row of cells between a wall in the west and a condition in the east.
fn row(h: &[f64], d: f64, bed: fn(usize) -> f64, east: Boundary, seconds: f64) -> HydraulicStudy {
    let mut s = dry((h.len(), 1), [d, d], |i, _| bed(i), seconds);
    s.h = h.to_vec();
    sides(&mut s, Boundary::Wall, east);
    s
}

fn fastest(states: &[Restart]) -> f64 {
    let speed = |s: &Restart| {
        let cells = (0..s.h.len()).filter(|&c| s.h[c] > 1e-6);
        cells
            .map(|c| s.qx[c].hypot(s.qy[c]) / s.h[c])
            .fold(0.0, f64::max)
    };
    states.iter().map(speed).fold(0.0, f64::max)
}

/// The three schemes in the four directions.
pub fn everywhere(s: &HydraulicStudy, check: impl Fn(&HydraulicStudy, &[Restart])) {
    for scheme in schemes() {
        let mut s = s.clone();
        s.scheme = scheme;
        for way in 0..4 {
            let s = turn(&s, way);
            check(&s, &run(&s, None, 1));
        }
    }
}

#[test]
fn a_river_enters_against_a_fast_flow_without_running_away() {
    for (h, u, q) in [(0.001, 12.0, 0.01), (1e-5, 20.0, 1e-3), (0.5, 9.0, 0.2)] {
        let mut s = row(&[h], 1.0, |_| 0.0, river(Signal::Constant(q)), 0.5);
        s.qx = vec![h * u];
        everywhere(&s, |s, states| {
            assert!(fastest(states) <= u, "{:?}", s.scheme);
            let entered = states.last().unwrap().balance.inflow_m3;
            assert!((entered / (0.5 * q) - 1.0).abs() < 1e-12);
        });
    }
}

#[test]
fn a_level_that_rises_over_dry_ground_is_seen_in_time() {
    for start in [0.0, -1.0] {
        let stage_m = series(&[(0.0, start), (10.0, 1.0)]);
        let s = row(&[0.0], 1.0, |_| 0.0, Boundary::RiverLevel { stage_m }, 10.0);
        everywhere(&s, |_, states| {
            let depth = states.last().unwrap().h[0];
            assert!((0.95..=1.0).contains(&depth), "{depth} from {start}");
        });
    }
}

#[test]
fn a_step_beside_a_river_side_does_not_launch_a_film() {
    // At rest on a ledge of 1 m. A wall gives the film 0.005 m/s in its first step.
    // The first order goes wrong later in the cell below, even between walls.
    let film = [0.0, 1e-4];
    for east in [level(0.0), normal(0.01), river(Signal::Constant(0.0))] {
        let mut s = row(&film, 10.0, |i| i as f64, east, 1.0);
        s.manning = rough(1e-6);
        s.stop = Stop::Steps(1);
        everywhere(&s, |_, states| assert!(fastest(states) < 0.05));
    }
    // On a slope it slides no faster than the fall over the whole bed allows.
    let film = [0.0, 0.0, 1e-4];
    let mut s = row(&film, 10.0, |i| i as f64, level(0.0), 1.0);
    s.stop = Stop::Steps(1);
    everywhere(&s, |_, states| {
        assert!(fastest(states) < (2.0 * G * 2.0_f64).sqrt());
    });
}

#[test]
fn a_step_counts_the_waves_of_the_cell_and_of_the_river_together() {
    let mut s = dry((1, 1), [1.0, 1.0], |_, _| 0.0, 0.06);
    (s.h, s.qy) = (vec![0.01], vec![0.1]);
    let flood = river(series(&[(0.0, 0.0), (0.06, 20.0)]));
    sides(&mut s, flood, Boundary::Wall);
    everywhere(&s, |s, states| {
        for pair in states.windows(2) {
            let (dt, h) = (pair[1].time - pair[0].time, pair[0].h[0]);
            let (u, v) = (pair[0].qx[0].abs() / h, pair[0].qy[0].abs() / h);
            // All of the river enters over one side. The mean of its two ends counts.
            let mean = 0.5 * 20.0 * (pair[0].time + pair[1].time) / 0.06;
            let critical = (G * mean).cbrt();
            let still = (G * h).sqrt();
            let (inlet, cell) = (2.0 * critical, u.max(v) + still);
            assert!(dt * (inlet + cell) <= 1.0, "{:?} {dt}", s.scheme);
        }
        let entered = states.last().unwrap().balance.inflow_m3;
        assert!((entered / 0.6 - 1.0).abs() < 1e-12);
    });
}

#[test]
fn no_discharge_is_a_wall_at_each_step() {
    // The river stops at 0.2 s and starts again at 0.6 s.
    let pause = [(0.0, 0.3), (0.2, 0.0), (0.6, 0.0), (0.8, 0.3)];
    let depths = [1.0, 0.8, 1e-4, 0.9, 1.0];
    let bed = |i| [0.0, 0.1, 0.6, 0.2, 0.1][i];
    for scheme in [first(), second()] {
        let mut s = row(&depths, 1.0, bed, river(series(&pause)), 1.0);
        s.scheme = scheme;
        s.qx = depths.map(|h| 0.5 * h).to_vec();
        let states = run(&s, None, 1);
        let from = states.iter().position(|x| x.time == 0.2).unwrap();
        let to = states.iter().position(|x| x.time == 0.6).unwrap();
        let mut walls = s.clone();
        walls.boundaries = None;
        walls.stop = Stop::Time(0.4);
        (walls.h, walls.qx) = (states[from].h.clone(), states[from].qx.clone());
        let same = run(&walls, None, 1);
        assert!(same.len() > 2);
        for (a, b) in same.iter().zip(&states[from..=to]).take(same.len() - 1) {
            assert_eq!((&a.h, &a.qx, &a.qy), (&b.h, &b.qx, &b.qy));
        }
        // A pause does not depend on where the run restarts.
        for step in [from - 1, from, from + 1, to] {
            assert_eq!(run(&s, Some(&states[step]), 1), states[step..]);
        }
    }
}

#[test]
fn a_film_leaves_down_a_slope_no_faster_than_uniform_flow() {
    // The slope goes on past the outlet and gives energy to the film.
    let mut s = row(
        &[0.0, 0.0, 0.01],
        10.0,
        |i| 2.0 - i as f64,
        normal(0.1),
        200.0,
    );
    s.manning = rough(0.01);
    let uniform = 0.01_f64.powf(2.0 / 3.0) * 0.1_f64.sqrt() / 0.01;
    everywhere(&s, |_, states| assert!(fastest(states) < uniform));
}

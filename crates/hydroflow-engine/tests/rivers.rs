//! Rivers that enter and leave the grid. Expected values come from volumes,
//! Manning's formula and the gradually varied flow equation, never from a run.

#[path = "rivers/support.rs"]
mod support;

#[path = "rivers/rest.rs"]
mod rest;

#[path = "rivers/hard.rs"]
mod hard;

#[path = "rivers/ramps.rs"]
mod ramps;

#[path = "rivers/exchange.rs"]
mod exchange;

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Stop};
use support::*;

const SLOPE: f64 = 0.002;
const N: f64 = 0.035;

/// A V-shaped valley with banks of 1 in 10. The river enters through eleven of
/// its 21 rows and leaves through the whole opposite side.
fn valley(points: &[(f64, f64)], seconds: f64) -> HydraulicStudy {
    let bed = |i, j: usize| SLOPE * 10.0 * (40 - i) as f64 + 0.5 * (j as f64 - 10.0).abs();
    let mut s = dry((40, 21), [10.0, 5.0], bed, seconds);
    s.manning = rough(N);
    let wall = Boundary::Wall;
    let west = split(&[(5, wall.clone()), (16, river(series(points))), (21, wall)]);
    sides(&mut s, west, normal(SLOPE));
    s
}

/// Depths across the valley at the level that carries `total` by Manning's law.
fn manning_section(total: f64) -> Vec<f64> {
    let depth = |level: f64, j: usize| (level - 0.5 * (j as f64 - 10.0).abs()).max(0.0);
    let carried = |level| -> f64 {
        (0..21)
            .map(|j| 5.0 * depth(level, j).powf(5.0 / 3.0) * SLOPE.sqrt() / N)
            .sum()
    };
    let (mut low, mut high) = (0.0, 10.0);
    for _ in 0..100 {
        let middle = 0.5 * (low + high);
        if carried(middle) < total {
            low = middle;
        } else {
            high = middle;
        }
    }
    (0..21).map(|j| depth(low, j)).collect()
}

#[test]
fn a_flood_enters_a_dry_valley_with_exactly_its_volume() {
    let points = [(0.0, 0.0), (300.0, 60.0), (900.0, 0.0)];
    for scheme in [first(), second(), enriched()] {
        let mut s = valley(&points, 1500.0);
        s.scheme = scheme;
        let mut seen: Option<Vec<f64>> = None;
        for way in 0..4 {
            let turned = turn(&s, way);
            let last = end(&turned);
            // Half of 900 s times 60 m³/s.
            let (entered, left) = (last.balance.inflow_m3, last.balance.outflow_m3);
            assert!((entered / 27_000.0 - 1.0).abs() < 1e-12, "{entered}");
            assert_eq!(last.balance.backflow_m3, 0.0);
            let kept = volume(&turned, &last);
            assert!((kept + left - entered).abs() < 1e-12 * 27_000.0);
            assert!(left > 0.5 * entered);
            let [h, _] = unturn(&s, &last, way);
            let same = seen.get_or_insert_with(|| h.clone());
            let apart = h.iter().zip(same.iter()).map(|(a, b)| (a - b).abs());
            let apart = apart.fold(0.0, f64::max);
            assert!(apart < 1e-9);
        }
    }
}

#[test]
fn a_steady_river_settles_at_the_manning_depth_and_conveyance() {
    let total = 30.0;
    let section = manning_section(total);
    let mut whole = 0.0;
    for h in &section {
        whole += h.powf(5.0 / 3.0);
    }
    for scheme in [first(), second()] {
        let mut s = valley(&[(0.0, total)], 4000.0);
        s.scheme = scheme;
        for way in 0..4 {
            let last = end(&turn(&s, way));
            let [h, q] = unturn(&s, &last, way);
            let mut worst = 0.0_f64;
            for j in 0..21 {
                for i in 10..30 {
                    worst = worst.max((h[j * 40 + i] - section[j]).abs());
                }
            }
            let inlet = (0..21)
                .map(|j| (5.0 * q[j * 40] / total - section[j].powf(5.0 / 3.0) / whole).abs())
                .fold(0.0, f64::max);
            let passed: f64 = (0..21).map(|j| 5.0 * q[j * 40 + 20]).sum();
            assert!(worst < 1e-3);
            assert!(inlet < 1e-2);
            assert!((passed / total - 1.0).abs() < 1e-3);
        }
    }
}

/// Depths of steady flow towards a side with the given depth there, by the
/// gradually varied flow equation in steps of a tenth of a cell.
fn backwater(q: f64, slope: f64, n: f64, out: f64, cells: usize, dx: f64) -> Vec<f64> {
    let rise = |h: f64| {
        let friction = n * n * q * q / h.powf(10.0 / 3.0);
        (slope - friction) / (1.0 - q * q / (G * h * h * h))
    };
    let step = -dx / 10.0;
    let mut h = out;
    let mut depths = vec![0.0; cells];
    for k in 0..10 * cells {
        if k % 10 == 5 {
            depths[cells - 1 - k / 10] = h;
        }
        let a = rise(h);
        let b = rise(h + 0.5 * step * a);
        let c = rise(h + 0.5 * step * b);
        let d = rise(h + step * c);
        h += step * (a + 2.0 * b + 2.0 * c + d) / 6.0;
    }
    depths
}

#[test]
fn backwater_and_drawdown_follow_the_gradually_varied_flow_equation() {
    let (q, slope, n, cells, dx) = (2.0, 0.001, 0.03, 50, 20.0);
    // Normal depth 1.47 m, critical depth 0.74 m.
    let normal_at = |s: f64| (q * n / f64::sqrt(s)).powf(0.6);
    let mild = 0.0002;
    let steep = 0.003;
    let floor = slope * dx * 0.5;
    for (outlet, out) in [
        (level(floor + 2.5), 2.5),
        (level(floor + 1.0), 1.0),
        (normal(mild), normal_at(mild)),
        (normal(steep), normal_at(steep)),
    ] {
        let expected = backwater(q, slope, n, out, cells, dx);
        for scheme in [first(), second()] {
            let bed = |i, _| slope * dx * (cells as f64 - 0.5 - i as f64);
            let mut s = dry((cells, 1), [dx, 5.0], bed, 8_000.0);
            s.manning = rough(n);
            s.scheme = scheme;
            sides(&mut s, river(series(&[(0.0, 5.0 * q)])), outlet.clone());
            let states = run(&s, None, 1);
            let last = states.last().unwrap();
            // Cell discharges differ slightly from the flux that conserves water.
            let earlier = states.iter().find(|state| state.time > 7_000.0).unwrap();
            let left = last.balance.outflow_m3 - earlier.balance.outflow_m3;
            let passed = left / (last.time - earlier.time) / 5.0;
            let off = |i: usize| (last.h[i] - expected[i]).abs();
            let worst = (0..cells).map(off).fold(0.0, f64::max);
            assert!(worst < 0.03);
            assert!((passed / q - 1.0).abs() < 1e-3);
        }
    }
}

#[test]
fn a_steep_river_leaves_a_low_level_freely_and_backs_up_from_a_high_one() {
    let (q, slope, n, cells, dx) = (2.0, 0.02, 0.02, 80, 5.0);
    // Normal depth 0.47 m at Froude number 2. Its conjugate depth is 1.11 m.
    let depth = f64::powf(q * n / f64::sqrt(slope), 0.6);
    for scheme in [first(), second()] {
        for (out, holds) in [(-1.0, false), (0.6, false), (1.0, false), (1.6, true)] {
            let bed = |i, _| slope * dx * (cells as f64 - 1.0 - i as f64);
            let mut s = dry((cells, 1), [dx, 5.0], bed, 1500.0);
            s.manning = rough(n);
            s.scheme = scheme.clone();
            sides(&mut s, river(series(&[(0.0, 5.0 * q)])), level(out));
            let last = end(&s);
            assert!((last.h[40] - depth).abs() < 1e-3);
            assert_eq!(last.balance.first_loose_level_s.is_some(), !holds);
            let wanted = if holds { out } else { depth };
            assert!((last.h[cells - 1] - wanted).abs() < 0.05 * wanted);
        }
    }
}

#[test]
fn a_river_that_stops_drains_through_every_outlet() {
    for scheme in [first(), second(), enriched()] {
        for outlet in [normal(SLOPE), level(-1.0)] {
            let mut s = valley(&[(0.0, 40.0), (600.0, 40.0), (601.0, 0.0)], 20_000.0);
            s.scheme = scheme.clone();
            s.boundaries.as_mut().unwrap().east = outlet.clone();
            let last = end(&s);
            let entered = 600.0 * 40.0 + 20.0;
            let kept = volume(&s, &last);
            assert!((last.balance.inflow_m3 / entered - 1.0).abs() < 1e-12);
            assert!((kept + last.balance.outflow_m3 - entered).abs() < 1e-12 * entered);
            assert!(kept < 0.01 * entered);
        }
    }
}

#[test]
fn restarts_and_workers_repeat_every_bit() {
    for scheme in [first(), second(), enriched()] {
        let mut s = valley(&[(0.0, 0.0), (20.0, 80.0), (60.0, 10.0)], 1.0);
        s.stop = Stop::Steps(60);
        s.scheme = scheme;
        let wall = Boundary::Wall;
        s.boundaries.as_mut().unwrap().east =
            split(&[(8, wall), (14, level(0.5)), (21, normal(SLOPE))]);
        s.boundaries.as_mut().unwrap().north = split(&[(9, normal(0.1)), (40, level(4.0))]);
        let whole = run(&s, None, 1);
        assert_eq!(run(&s, None, 3), whole);
        for step in 0..60 {
            assert_eq!(run(&s, Some(&whole[step]), 1 + step % 3), whole[step..]);
        }
    }
}

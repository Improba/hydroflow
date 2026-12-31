//! Volumes and warnings beside levels that change, as a reader of the balance sees them.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Signal, Stop};

use super::{hard::everywhere, support::*};

/// One cell at rest, 1 m deep, beside a level.
fn pool(size: f64, points: &[(f64, f64)]) -> HydraulicStudy {
    let seconds = points.last().unwrap().0;
    let mut s = dry((1, 1), [size, size], |_, _| 0.0, seconds);
    s.h = vec![1.0];
    let stage_m = series(points);
    sides(&mut s, Boundary::Wall, Boundary::RiverLevel { stage_m });
    s
}

fn close(a: f64, b: f64, part: f64) -> bool {
    (a - b).abs() <= part * b.abs()
}

/// Volumes in and out through one metre over one second, from water that stays at
/// rest and 1 m deep, for a depth outside that changes linearly between two depths.
fn exchanged([from, to]: [f64; 2]) -> [f64; 2] {
    let c = G.sqrt();
    let speed = |d: f64| {
        if d <= 1.0 {
            2.0 * c - 2.0 * (G * d).sqrt()
        } else {
            -(d - 1.0) * (0.5 * G * (1.0 + 1.0 / d)).sqrt()
        }
    };
    let count = 100_000;
    let mut volumes = [0.0; 2];
    for k in 0..count {
        let d = from + (to - from) * (k as f64 + 0.5) / count as f64;
        let flux = d * speed(d) / count as f64;
        volumes[usize::from(flux > 0.0)] += flux.abs();
    }
    volumes
}

#[test]
fn a_level_that_turns_the_flow_counts_both_ways() {
    let s = pool(100.0, &[(0.0, 0.8), (1.0, 1.2)]);
    let [inflow, outflow] = exchanged([0.8, 1.2]).map(|v| 100.0 * v);
    let mut fine = s.clone();
    (fine.cfl, fine.scheme) = (1e-3, second());
    let fine = end(&fine).balance;
    everywhere(&s, |s, states| {
        let last = states.last().unwrap();
        let b = last.balance;
        assert!(states.len() < 4);
        assert!(close(b.inflow_m3, inflow, 0.01) && close(b.outflow_m3, outflow, 0.01));
        assert!(close(b.inflow_m3, fine.inflow_m3, 0.02));
        assert!(close(b.outflow_m3, fine.outflow_m3, 0.02));
        let kept = volume(s, last) - 1e4;
        assert!((kept - b.inflow_m3 + b.outflow_m3).abs() < 1e-10);
    });
}

#[test]
fn a_tide_of_one_step_a_side_counts_every_exchange() {
    let points: Vec<_> = (0..=40)
        .map(|k| (5.0 * f64::from(k), 1.0 + [-0.01, 0.01][k as usize % 2]))
        .collect();
    let s = pool(100.0, &points);
    let mut fine = s.clone();
    (fine.cfl, fine.scheme) = (0.01, second());
    let fine = end(&fine).balance;
    everywhere(&s, |s, states| {
        let last = states.last().unwrap();
        let b = last.balance;
        assert!(close(b.inflow_m3, fine.inflow_m3, 0.05), "{b:?} {fine:?}");
        assert!(close(b.outflow_m3, fine.outflow_m3, 0.05), "{b:?} {fine:?}");
        let kept = volume(s, last) - 1e4;
        assert!((kept - b.inflow_m3 + b.outflow_m3).abs() < 1e-9);
    });
}

#[test]
fn a_change_lost_to_rounding_counts_as_none() {
    let mut s = dry((2, 1), [1.0, 1.0], |_, _| 2000.0, 1.0);
    let week = 7.0 * 86_400.0;
    let stage_m = series(&[(0.0, 1999.0), (week, 1_999.000_001)]);
    sides(&mut s, Boundary::RiverLevel { stage_m }, level(2001.0));
    everywhere(&s, |s, states| {
        let last = states.last().unwrap();
        assert_eq!(last.time, 1.0);
        let gained = last.balance.inflow_m3 - last.balance.outflow_m3;
        assert!((volume(s, last) - gained).abs() < 1e-12);
    });
}

#[test]
fn values_near_the_smallest_number_stop_nothing() {
    for q in [1e-200, 1e-300, 1e-310] {
        let mut s = dry((1, 3), [1.0, 1.0], |_, j| 0.1 * j as f64, 1.0);
        sides(&mut s, river(Signal::Constant(q)), Boundary::Wall);
        everywhere(&s, |_, states| {
            assert!(close(states.last().unwrap().balance.inflow_m3, q, 1e-12));
        });
    }
    // Water leaves the side faster than its waves, towards a hair of depth outside.
    let mut s = pool(1.0, &[(0.0, 1e-301), (0.01, 2e-301)]);
    s.qx = vec![-10.0];
    everywhere(&s, |_, states| {
        assert_eq!(states.last().unwrap().balance.outflow_m3, 0.0);
    });
}

#[test]
fn a_level_too_low_to_obey_is_reported_once_it_is() {
    // The outflow is critical below 4/9 m, which the level reaches after 0.139 s.
    let falling = pool(100.0, &[(0.0, 0.5), (1.0, 0.1)]);
    everywhere(&falling, |s, states| {
        let first = states.last().unwrap().balance.first_loose_level_s;
        // Some step begins there, and none starts late.
        let first = first.unwrap_or_else(|| panic!("{:?}", s.scheme));
        let after = states.iter().find(|x| x.time > first).unwrap();
        assert!(first < 0.15 && after.time > 0.13, "{first} {}", after.time);
        assert_eq!(after.balance.first_loose_level_s, Some(first));
    });
    // Here the cell drains before the level gets there, but longer steps that the
    // Courant limit refused would have reached it. At 0.35 m some steps just do.
    let high = pool(1.0, &[(0.0, 0.5), (0.5, 0.37), (0.8, 1.0)]);
    everywhere(&high, |_, states| {
        assert_eq!(states.last().unwrap().balance.first_loose_level_s, None);
    });
}

#[test]
fn a_refused_step_leaves_no_warning_at_second_order() {
    // The first step is tried again at half its length, which the level does not
    // spend below the critical depth. A later step does.
    let mut s = dry((2, 1), [1.0, 1.0], |i, _| [0.6335, 0.0][i], 0.3213);
    s.h = vec![0.2078, 0.2105];
    s.qx = s.h.iter().map(|h| -0.7578 * h).collect();
    let stage_m = series(&[(0.0, 0.09456), (0.3888, 0.02968)]);
    sides(&mut s, Boundary::Wall, Boundary::RiverLevel { stage_m });
    for scheme in [second(), enriched()] {
        s.scheme = scheme;
        for way in 0..4 {
            let states = run(&turn(&s, way), None, 1);
            let seen = |x: usize| states[x].balance.first_loose_level_s;
            assert_eq!((seen(1), seen(2)), (None, Some(states[1].time)));
        }
    }
}

#[test]
fn a_side_half_way_to_a_wall_pushes_half_as_much() {
    // One per cent of the wave speed opens the side fully.
    let unit = 0.005 * G.sqrt();
    let mut s = dry((1, 1), [1.0, 1.0], |_, _| 0.0, 1e-6);
    s.h = vec![1.0];
    sides(&mut s, river(Signal::Constant(unit)), Boundary::Wall);
    // Depth behind the bore that brings the water in.
    let (mut low, mut high) = (1.0, 2.0);
    for _ in 0..100 {
        let h = 0.5 * (low + high);
        let speed = (h - 1.0) * (0.5 * G * (1.0 + 1.0 / h)).sqrt();
        if h * speed < unit { low = h } else { high = h }
    }
    let open = unit * unit / low + 0.5 * G * (low * low - 1.0);
    s.stop = Stop::Time(1e-6);
    everywhere(&s, |s, states| {
        let last = states.last().unwrap();
        let gained = last.qx[0].hypot(last.qy[0]) / 1e-6;
        assert!(
            close(gained, 0.5 * open, 1e-3),
            "{:?} {}",
            s.scheme,
            gained / open
        );
    });
}

#[test]
fn a_refused_step_does_not_leave_its_water() {
    // The first try reaches a level that has moved by one rounding and wets the cell.
    // The shorter step that follows sees no change of the level at all.
    let mut s = dry((1, 1), [1.0, 1.0], |_, _| 1000.0, 3600.0);
    s.dry_depth = 0.01;
    let stage_m = series(&[(0.0, 1000.01), (3600.0, 1_000.010_000_000_000_1)]);
    sides(
        &mut s,
        Boundary::RiverLevel {
            stage_m: stage_m.clone(),
        },
        Boundary::Wall,
    );
    everywhere(&s, |s, states| {
        let still = states
            .iter()
            .filter(|x| stage_m.value_at(x.time) == 1000.01);
        assert!(still.clone().count() > 1);
        for state in still {
            assert_eq!(volume(s, state), 0.0, "{:?} at {}", s.scheme, state.time);
        }
        assert!(states.last().unwrap().h[0] < 0.02);
    });
}

/// Water that leaves for a part of the step takes its velocity along the side with it.
#[test]
fn a_turning_level_takes_the_momentum_along_the_side() {
    for stages in [[0.96, 1.36], [1.36, 0.96]] {
        let mut s = pool(100.0, &[(0.0, stages[0]), (1.0, stages[1])]);
        s.qy = vec![1.0];
        let seam = Boundary::Periodic { bed_offset_m: 0.0 };
        let sides = s.boundaries.as_mut().unwrap();
        (sides.south, sides.north) = (seam.clone(), seam);
        for scheme in [first(), second()] {
            s.scheme = scheme;
            for way in 0..4 {
                let turned = turn(&s, way);
                let last = end(&turned);
                let b = last.balance;
                assert!(b.inflow_m3 > 1.0 && b.outflow_m3 > 0.1);
                let along = if way < 2 { last.qy[0] } else { last.qx[0] };
                let lost = (1.0 - along.abs()) * 1e4;
                assert!(close(lost, b.outflow_m3, 0.01), "{lost} {b:?}");
            }
        }
    }
}

/// The speed at the end of a step limits it, not that of the mean discharge.
#[test]
fn a_rising_discharge_obeys_the_courant_number_at_its_end() {
    let mut s = dry((1, 1), [1.0, 1.0], |_, _| 0.0, 1.0);
    sides(
        &mut s,
        river(series(&[(0.0, 0.0), (1.0, 1.0)])),
        Boundary::Wall,
    );
    everywhere(&s, |s, states| {
        let last = states.last().unwrap();
        assert!(close(last.balance.inflow_m3, 0.5, 1e-12));
        // Water on dry ground enters as fast as its waves, which also run along the
        // side: three times their speed over the two axes.
        let dt = states[1].time;
        let courant = 3.0 * (G * dt).cbrt() * dt;
        assert!(courant < 0.9 + 1e-9, "{:?} {courant}", s.scheme);
    });
}

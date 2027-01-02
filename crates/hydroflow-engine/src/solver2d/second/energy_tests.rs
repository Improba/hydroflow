//! No water may run away. Most cases come from independent reviews.

use hydroflow_model::hydraulic::{Boundaries, Boundary, HydraulicStudy, Stop};

use super::super::Restart;
use super::{
    pressure::INERTIA,
    tests::{G, run, study},
};
use crate::Real;

/// Highest speed over a run, for a strip in each of the four directions.
fn fastest(bed: &[Real], h: &[Real], u: Real, east: Boundary, stop: Stop) -> Real {
    let n = bed.len();
    let mut top = 0.0;
    for turn in 0..4 {
        let (nx, ny) = if turn < 2 { (n, 1) } else { (1, n) };
        let mut s = study(nx, ny, 1.0, None, stop);
        (s.bed, s.h) = (bed.to_vec(), h.to_vec());
        let q = h.iter().map(|h| h * if turn % 2 == 0 { u } else { -u });
        let q = q.collect();
        if turn < 2 {
            s.qx = q;
        } else {
            s.qy = q;
        }
        if turn % 2 == 1 {
            s.bed.reverse();
            s.h.reverse();
            s.qx.reverse();
            s.qy.reverse();
        }
        let wall = Boundary::Wall;
        let [mut w, mut e, mut south, mut north] = std::array::from_fn(|_| wall.clone());
        *[&mut e, &mut w, &mut north, &mut south][turn] = east.clone();
        s.boundaries = Some(Boundaries {
            west: w,
            east: e,
            south,
            north,
        });
        for state in run(&s, None, 1) {
            for c in 0..n {
                if state.h[c] > s.dry_depth {
                    top = Real::max(top, state.qx[c].hypot(state.qy[c]) / state.h[c]);
                }
            }
        }
    }
    top
}

/// Water falls by at most the drop of the bed, which bounds its speed.
#[test]
fn steps_do_not_launch_films() {
    let (wall, free) = (Boundary::Wall, Boundary::Outflow);
    let (few, many) = (Stop::Steps(100), Stop::Time(20.0));
    let film = [5.5e-6, 0.0];
    assert!(fastest(&[0.0, 1.0], &film, 0.5, wall.clone(), few) <= 0.5);
    let mut bed = vec![0.2; 24];
    let mut h = vec![0.001; 24];
    (bed[23], h[23]) = (0.0, 0.1);
    assert!(fastest(&bed, &h, 0.1, free.clone(), many) < 3.0);
    for high in [0.05, 1.0, 5.0] {
        for ratio in [0.1, 0.49, 0.5, 0.51, 1.0, 3.0] {
            let h = [0.005, 0.005 * ratio, 0.005 * ratio];
            for side in [&wall, &free] {
                for bed in [
                    [0.0, high, high],
                    [high, high, 0.0],
                    [0.0, high, 2.0 * high],
                ] {
                    // A free side at the top of a slope stands for an endless slope.
                    if bed[2] > bed[1] && *side == free {
                        continue;
                    }
                    let top = fastest(&bed, &h, 0.0, side.clone(), few);
                    let most = 1.5 * (2.0 * G * (2.0 * high + 0.02)).sqrt();
                    assert!(top < most, "{top} over {most} for {bed:?} {ratio} {side:?}");
                }
            }
        }
    }
}

/// Energy of the water above a bed level of zero, with the vertical part if any.
fn energy(s: &HydraulicStudy, state: &Restart) -> Real {
    let mut sum = 0.0;
    for c in 0..s.bed.len() {
        let h = state.h[c];
        sum += G * h * (s.bed[c] + 0.5 * h);
        if h > s.dry_depth {
            let w = state.enriched.as_ref().map_or(0.0, |e| e.vertical[c]);
            let (qx, qy) = (state.qx[c], state.qy[c]);
            sum += 0.5 * (qx * qx + qy * qy + INERTIA * w * w) / h;
        }
    }
    sum
}

/// Closed random domains with films, cliffs, deep and fast water. Over 30,000 of them,
/// six gained more than 1% of the free energy and the worst 29%. None did on cells
/// half as large.
#[test]
fn closed_water_does_not_gain_energy() {
    let cases = std::env::var("CASES").map_or(400, |v| v.parse().unwrap());
    let mut gains = vec![];
    for seed in 1..=cases {
        let mut noise = 0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed) | 1;
        let mut pick = move |n: usize| {
            noise ^= noise << 13;
            noise ^= noise >> 7;
            noise ^= noise << 17;
            (noise >> 20) as usize % n
        };
        let (nx, ny) = [(3, 1), (1, 4), (8, 1), (4, 4), (20, 1)][pick(5)];
        let d = [0.1, 1.0, 10.0][pick(3)];
        let threshold = [None, Some(0.0), Some(0.002)][pick(3)];
        let mut s = study(nx, ny, d, threshold, Stop::Steps(80));
        let (tall, fast) = ([0.0, 0.1, 1.0, 10.0][pick(4)], [0.0, 0.5, 20.0][pick(3)]);
        for c in 0..nx * ny {
            s.bed[c] = tall * pick(11) as Real / 10.0;
            s.h[c] = [0.0, 2e-6, 2e-5, 1e-3, 0.01, 0.1, 0.5, 2.0][pick(8)];
            let mut speed = || fast * (pick(21) as Real - 10.0) / 10.0;
            (s.qx[c], s.qy[c]) = (s.h[c] * speed(), s.h[c] * speed());
        }
        if ny == 1 {
            s.qy.fill(0.0);
        }
        if nx == 1 {
            s.qx.fill(0.0);
        }
        let states = run(&s, None, 1);
        // The state before the first step holds no vertical motion yet.
        let first = energy(&s, &states[0]);
        let floor = s.bed.iter().copied().fold(Real::INFINITY, Real::min);
        let mass: Real = s.h.iter().sum();
        let free = first - G * mass * floor;
        let top = states.iter().map(|x| energy(&s, x)).fold(first, Real::max);
        let gain = (top - first) / free.max(1e-12);
        gains.push((gain, seed, threshold));
    }
    gains.sort_by(|a, b| b.0.total_cmp(&a.0));
    let above = |limit: Real| gains.iter().filter(|g| g.0 > limit).count();
    println!(
        "gains {:?} above 1% {} 5% {}",
        &gains[..12.min(gains.len())],
        above(0.01),
        above(0.05)
    );
    assert!(gains[0].0 < 0.05, "{:?}", gains[0]);
}

/// Thin water released high above dry ground, on fine and very coarse cells.
#[test]
fn wetting_a_slope_is_limited_by_gravity() {
    for (d, bed, h, time) in [
        (1.0, [2.0, 1.0, 0.0], [1e-5, 0.0, 0.0], 40.0),
        (1.0, [2.0, 1.0, 0.0], [1e-3, 0.0, 0.0], 40.0),
        (100.0, [200.0, 100.0, 0.0], [1.1e-6; 3], 13600.0),
    ] {
        let mut s = study(3, 1, d, None, Stop::Time(time));
        (s.bed, s.h) = (bed.to_vec(), h.to_vec());
        let states = run(&s, None, 1);
        let first = energy(&s, &states[0]);
        for state in &states {
            assert!(
                energy(&s, state) < 1.05 * first,
                "{bed:?} {h:?} {}",
                state.time
            );
        }
    }
}

/// Water that a free side lets back in runs down as from an endless slope, and
/// nothing else may drive it.
#[test]
fn free_sides_do_not_feed_the_water() {
    let mut s = study(4, 1, 0.1, Some(0.0), Stop::Time(1.0));
    s.bed = vec![0.0, 0.05, 0.1, 0.15];
    s.h = vec![0.0, 0.0, 0.05, 0.1];
    let speed = |s: &HydraulicStudy| {
        let mut top = 0.0;
        for state in run(s, None, 1) {
            for c in 0..4 {
                if state.h[c] > s.dry_depth {
                    top = Real::max(top, state.qx[c].abs() / state.h[c]);
                }
            }
        }
        top
    };
    let (wall, free) = (Boundary::Wall, Boundary::Outflow);
    for turned in [false, true] {
        let (mut west, mut east) = (wall.clone(), free.clone());
        if turned {
            std::mem::swap(&mut west, &mut east);
            s.bed.reverse();
            s.h.reverse();
        }
        s.boundaries = Some(Boundaries {
            west,
            east,
            south: wall.clone(),
            north: wall.clone(),
        });
        let top = speed(&s);
        assert!(top < G * 0.5 * 1.0, "{top}");
    }
}

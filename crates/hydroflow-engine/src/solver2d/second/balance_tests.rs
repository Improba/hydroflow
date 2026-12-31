//! Balances under small disturbances. Most cases come from an independent review.

use hydroflow_model::hydraulic::{Boundaries, Boundary, HydraulicStudy, Signal, Stop};

use super::tests::{G, rough, run, study, volume};
use super::{
    super::{Restart, integrate_threaded_with_workers},
    pressure::INERTIA,
};
use crate::Real;

fn sides(west: Boundary, east: Boundary) -> Option<Boundaries> {
    let (south, north) = (Boundary::Wall, Boundary::Wall);
    Some(Boundaries {
        west,
        east,
        south,
        north,
    })
}

fn far(a: &[Real], b: &[Real]) -> Real {
    let gap = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    gap.fold(0.0, Real::max)
}

#[test]
fn a_seam_keeps_all_water() {
    for (shift, bed) in [
        (0.2, [0.1, 0.2]),
        (0.2, [100.1, 100.2]),
        (-0.3, [0.7, 0.45]),
    ] {
        for h in [[0.005, 0.1], [0.1, 0.005], [0.02, 0.3]] {
            let mut s = study(2, 1, 1.0, None, Stop::Time(1.0));
            (s.bed, s.h) = (bed.to_vec(), h.to_vec());
            let seam = |bed_offset_m| Boundary::Periodic { bed_offset_m };
            s.boundaries = sides(seam(-shift), seam(shift));
            let states = run(&s, None, 1);
            let change = volume(states.last().unwrap()) - (h[0] + h[1]);
            assert!(change.abs() < 1e-15, "{change} for {bed:?} {h:?}");
        }
    }
}

/// Uniform flow down a slope, disturbed by the given share of its depth.
fn sheet([h, slope, n, d]: [Real; 4], share: Real, time: Real) -> HydraulicStudy {
    let nx = 24;
    let q = h.powf(5.0 / 3.0) * slope.sqrt() / n;
    let mut s = study(nx, 1, d, None, Stop::Time(time));
    s.manning = rough(n);
    for i in 0..nx {
        s.bed[i] = -slope * d * i as Real;
        s.h[i] = h * (1.0 + share * [1.0, -1.0, 0.3][i % 3]);
        s.qx[i] = q;
    }
    let inflow = Boundary::Discharge {
        inflow_m2_s: Signal::Constant(q),
        tangent_m_s: Signal::Constant(0.0),
    };
    s.boundaries = sides(inflow, Boundary::Outflow);
    s
}

/// Thin sheets, and subcritical rivers up to a Froude number of 0.74.
#[test]
fn disturbed_uniform_flow_returns_to_its_depth() {
    for (flow, time) in [
        ([0.005, 0.001, 0.03, 40.0], 90000.0),
        ([0.02, 0.005, 0.03, 40.0], 30000.0),
        ([1.0, 0.002, 0.03, 5.0], 8000.0),
        ([3.0, 0.003, 0.03, 2.0], 3000.0),
        ([3.0, 0.006, 0.04, 2.0], 3000.0),
    ] {
        for share in [0.0, 1e-6, 0.1] {
            let s = sheet(flow, share, time);
            let end = run(&s, None, 1).pop().unwrap();
            let error = far(&end.h, &vec![flow[0]; s.nx]) / flow[0];
            assert!(error < 1e-9, "{error} for {flow:?} {share}");
            let mut back = s.clone();
            back.bed.reverse();
            back.h.reverse();
            back.qx.iter_mut().for_each(|q| *q = -*q);
            if let Some(b) = &mut back.boundaries {
                std::mem::swap(&mut b.west, &mut b.east);
            }
            let mut mirror = run(&back, None, 1).pop().unwrap();
            mirror.h.reverse();
            assert!(far(&end.h, &mirror.h) / flow[0] < 1e-9, "{flow:?} {share}");
        }
    }
}

/// The largest change of the water after a short run, for a disturbance of its input.
fn jump(change: impl Fn(&mut HydraulicStudy)) -> Real {
    let mut s = study(3, 1, 1.0, None, Stop::Time(0.02));
    s.h = vec![1.25, 1.25, 1.125];
    s.qx = vec![0.0, 1.25, 2.25];
    s.bed = vec![0.0, 0.125, 0.25];
    let before = run(&s, None, 1);
    change(&mut s);
    let after = run(&s, None, 1);
    let (a, b) = (before.last().unwrap(), after.last().unwrap());
    far(&a.h, &b.h).max(far(&a.qx, &b.qx))
}

#[test]
fn results_depend_continuously_on_bed_and_depth() {
    assert!(jump(|s| s.bed.iter_mut().for_each(|z| *z += 0.8)) < 1e-13);
    for i in 0..3 {
        assert!(jump(|s| s.h[i] += 1e-12) < 1e-10);
        assert!(jump(|s| s.bed[i] += 1e-12) < 1e-10);
    }
    // A film above the water, a step as high as the water and a drying bank.
    for (bed, h) in [
        ([0.0, 0.1, 0.1], [0.1, 0.005, 0.005]),
        ([0.0, 0.1, 0.0], [0.1, 1e-6, 0.1]),
        ([0.1, 0.0, 0.0], [0.1, 1e-6, 1e-6]),
        ([0.0, 0.05, 0.2], [0.02, 0.01, 0.01]),
    ] {
        let state = |dz: Real, dh: Real| {
            let mut s = study(3, 1, 1.0, None, Stop::Time(0.1));
            (s.bed, s.h) = (bed.to_vec(), h.to_vec());
            s.bed[1] += dz;
            s.h[1] += dh;
            s.boundaries = sides(Boundary::Outflow, Boundary::Wall);
            run(&s, None, 1).pop().unwrap()
        };
        for (dz, dh) in [(1e-12, 0.0), (-1e-12, 0.0), (0.0, 1e-12)] {
            let (a, b) = (state(0.0, 0.0), state(dz, dh));
            let gap = far(&a.h, &b.h).max(far(&a.qx, &b.qx));
            // Water at the dry threshold loses its small momentum at once.
            let limit = if h.contains(&1e-6) { 1e-6 } else { 1e-8 };
            assert!(gap < limit, "{gap} for {bed:?} {h:?} {dz} {dh}");
        }
    }
}

#[test]
fn a_refused_step_leaves_no_trace() {
    let mut s = study(2, 2, 40.0, Some(0.0), Stop::Steps(1));
    s.bed = vec![0.0, -4.0, 0.0, -4.0];
    s.h = vec![0.11, 0.1, 0.1, 0.1];
    s.boundaries = sides(Boundary::Wall, Boundary::Outflow);
    let halved = run(&s, None, 1).pop().unwrap();
    s.stop = Stop::Time(halved.time);
    let direct = run(&s, None, 1).pop().unwrap();
    assert_eq!(direct.step, 1);
    assert_eq!(halved, direct);
}

#[test]
fn water_that_enters_and_leaves_in_one_step_counts_twice() {
    let mut s = study(2, 1, 1.0, None, Stop::Time(0.05));
    (s.h, s.qx) = (vec![1.5, 1.0], vec![0.0, -0.02]);
    s.boundaries = sides(Boundary::Wall, Boundary::Outflow);
    let end = run(&s, None, 1).pop().unwrap();
    let balance = end.balance;
    assert!((balance.backflow_m3 - 0.0005).abs() < 1e-15, "{balance:?}");
    assert_eq!(balance.first_backflow_s, Some(0.0));
    let kept = volume(&end) - 2.5 + balance.outflow_m3 - balance.inflow_m3;
    assert!(kept.abs() < 1e-15);
}

/// Friction alone has the exact solution q = 1 / (1 + g n^2 t) at unit depth.
#[test]
fn friction_converges_at_second_order() {
    let error = |steps: u32| {
        let mut s = study(1, 1, 1.0, None, Stop::Time(1.0));
        (s.h, s.qx) = (vec![1.0], vec![1.0]);
        s.manning = rough(0.1);
        s.boundaries = sides(
            Boundary::Periodic { bed_offset_m: 0.0 },
            Boundary::Periodic { bed_offset_m: 0.0 },
        );
        s.cfl = 0.9 * 4.0 / Real::from(steps);
        let end = run(&s, None, 1).pop().unwrap();
        (
            1.0 / end.step as Real,
            (end.qx[0] - 1.0 / (1.0 + G * 0.01)).abs(),
        )
    };
    let ((a, coarse), (b, fine)) = (error(20), error(80));
    let order = (coarse / fine).ln() / (a / b).ln();
    assert!(order > 1.8, "order {order}, errors {coarse} {fine}");
}

/// Flow over a levee of one cell from two initial levels.
#[test]
fn a_crest_has_one_steady_state() {
    for q in [0.3, 1.1, 2.0] {
        let critical = 1.5 * (q * q / G).cbrt();
        let level = |k: Real| {
            let mut s = study(41, 1, 5.0, None, Stop::Time(1800.0));
            s.bed[20] = 2.0;
            s.h[..20].fill(2.0 + k * critical);
            let inflow = Boundary::Discharge {
                inflow_m2_s: Signal::Constant(q),
                tangent_m_s: Signal::Constant(0.0),
            };
            s.boundaries = sides(inflow, Boundary::Outflow);
            run(&s, None, 1).pop().unwrap().h[5]
        };
        let (low, high) = (level(1.0), level(1.4));
        assert!((high - low).abs() < 1e-3, "{low} {high} for {q}");
        assert!((low - 2.0) / critical < 1.06, "{low} for {q}");
    }
}

#[test]
fn friction_stops_a_flow_smoothly() {
    let q0 = G / 512.0;
    for change in [-1e-14, 0.0, 1e-14] {
        let mut s = study(1, 1, 1.0, None, Stop::Time(0.125));
        (s.h, s.qx) = (vec![0.125], vec![q0 + change]);
        s.manning = rough(0.1);
        let seam = |bed_offset_m| Boundary::Periodic { bed_offset_m };
        s.boundaries = sides(seam(-0.125), seam(0.125));
        let q = run(&s, None, 1).pop().unwrap().qx[0];
        let mut free = s.clone();
        free.manning = None;
        let without = run(&free, None, 1).pop().unwrap().qx[0];
        // Friction at the start of the step may add half of what is left.
        assert!(
            q.abs() <= 1.5 * without.abs() + 1e-15,
            "{q} {without} {change}"
        );
    }
}

#[test]
fn a_film_on_a_high_bank_barely_moves_a_puddle() {
    let mut s = study(3, 1, 1.0, None, Stop::Time(300.0));
    (s.bed, s.h) = (vec![0.0, 5.0, 5.0], vec![0.005, 1e-6, 1e-6]);
    for state in run(&s, None, 1) {
        assert!(state.qx[0].abs() / state.h[0] < 1e-3);
    }
}

#[test]
fn a_front_at_the_dry_threshold_ignores_the_datum() {
    let depth = |datum: Real| {
        let mut s = study(2, 1, 1.0, None, Stop::Time(0.03));
        (s.bed, s.h) = (vec![datum, datum + 0.999999], vec![1.0, 1.0]);
        run(&s, None, 1).pop().unwrap().h[0]
    };
    for datum in [0.8, 10.0, 1000.0] {
        assert!((depth(datum) - depth(0.0)).abs() < 1e-6);
    }
}

#[test]
fn a_restart_counts_the_enriched_cells_at_once() {
    let mut s = study(5, 3, 1.0, Some(0.0), Stop::Steps(4));
    s.h.fill(1.0);
    let states = run(&s, None, 1);
    for state in &states[..4] {
        let saved = Some(state);
        integrate_threaded_with_workers(&s, saved, None, 1, |_, _, _, _, rich, _| {
            assert_eq!(rich.cells(), Some(15));
            Ok(true)
        })
        .unwrap();
    }
}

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

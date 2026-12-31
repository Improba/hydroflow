//! Thin water on steep ground gains no more speed than the relief gives (§§5.4 and 5.6).

use super::*;

/// A step of the bed between two cells of the same slope.
pub(super) const fn plain(dz: Real, db: Real) -> BedStep {
    BedStep {
        dz,
        db,
        beyond: [db, -db],
    }
}

fn states(study: &HydraulicStudy) -> Vec<(Real, [Vec<Real>; 3])> {
    let mut all = Vec::new();
    solve(study, |_, t, h, qx, qy| {
        all.push((t, [h.to_vec(), qx.to_vec(), qy.to_vec()]));
        Ok(())
    })
    .unwrap();
    all
}

/// Water of these depths on this bed, along x or y, in either direction.
fn along(bed: &[Real], h: &[Real], size: Real, way: usize) -> HydraulicStudy {
    let n = bed.len();
    let mut s = if way < 2 { basin(n, 1) } else { basin(1, n) };
    (s.dx, s.dy, s.gravity, s.cfl) = (size, size, 9.81, 0.9);
    (s.bed, s.h) = (bed.to_vec(), h.to_vec());
    if way % 2 == 1 {
        s.bed.reverse();
        s.h.reverse();
    }
    s.stop = Stop::Steps(400);
    s
}

fn fastest(study: &HydraulicStudy, all: &[(Real, [Vec<Real>; 3])]) -> Real {
    let speed = |[h, x, y]: &[Vec<Real>; 3]| {
        (0..h.len())
            .filter(|&i| h[i] > study.dry_depth)
            .map(|i| x[i].hypot(y[i]) / h[i])
            .fold(0.0, Real::max)
    };
    all.iter()
        .map(|(_, state)| speed(state))
        .fold(0.0, Real::max)
}

#[test]
fn a_film_on_a_ledge_falls_no_faster_than_free_fall() {
    for h in [[1e-4, 0.0], [1e-4, 1e-4]] {
        for way in 0..4 {
            let s = along(&[1.0, 0.0], &h, 10.0, way);
            let all = states(&s);
            let top = fastest(&s, &all);
            assert!(top < (2.0 * 9.81 * 1.0_f64).sqrt(), "{top} m/s");
            let volume: Real = all.last().unwrap().1[0].iter().sum();
            assert!((volume - h[0] - h[1]).abs() < 1e-16);
        }
    }
}

/// The slopes on both sides of a hollow end at its bottom. A film higher up must not
/// push the water that rests there.
#[test]
fn water_in_a_hollow_stays_at_rest() {
    for way in 0..4 {
        let s = along(&[1.0, 0.0, 2.8], &[0.0, 0.5, 0.0], 100.0, way);
        assert_eq!(fastest(&s, &states(&s)), 0.0);
        let s = along(&[1.0, 0.0, 2.8], &[0.0, 9.3e-6, 2.7e-6], 100.0, way);
        assert!(fastest(&s, &states(&s)) < 0.1);
    }
}

/// Speed of the water deeper than a film.
fn pool(study: &HydraulicStudy) -> Real {
    let mut all = states(study);
    for (_, [h, x, y]) in &mut all {
        for i in 0..h.len() {
            if h[i] < 0.01 {
                (x[i], y[i]) = (0.0, 0.0);
            }
        }
    }
    fastest(study, &all)
}

/// A bank with a film beside water at rest that its bed step confines.
#[test]
fn a_damp_bank_leaves_the_water_below_at_rest() {
    for way in 0..4 {
        let s = along(&[0.2, 0.2, 0.0, -0.2], &[0.0, 1e-4, 0.1, 0.3], 10.0, way);
        assert!(pool(&s) < 1e-3);
        let s = along(&[0.2, 0.2, 0.0], &[0.0, 1e-4, 0.1], 10.0, way);
        assert!(pool(&s) < 1e-3);
    }
}

/// Banks once sent waves back without loss, and a pool sloshed at 0.27 m/s for ever.
#[test]
fn a_pool_between_dry_banks_settles() {
    for way in 0..4 {
        let mut s = along(
            &[2.0, 0.2, 0.0, 0.1, 2.0],
            &[0.0, 0.6, 0.8, 0.7, 0.0],
            10.0,
            way,
        );
        let speed = if way % 2 == 0 { 0.01 } else { -0.01 };
        let q = if way < 2 { &mut s.qx } else { &mut s.qy };
        for (q, h) in q.iter_mut().zip(&s.h) {
            *q = if *h > 0.0 { speed } else { 0.0 };
        }
        s.stop = Stop::Time(3000.0);
        let all = states(&s);
        assert!(fastest(&s, &all[all.len() - 20..]) < 1e-3);
    }
}

#[test]
fn a_film_above_a_pool_hardly_adds_energy() {
    let mut s = along(&[1.0, 0.0], &[1e-4, 1e-2], 10.0, 0);
    s.stop = Stop::Steps(20_000);
    let energy = |[h, x, _]: &[Vec<Real>; 3]| -> Real {
        let of = |i: usize| s.gravity * h[i] * (s.bed[i] + 0.5 * h[i]) + 0.5 * x[i] * x[i] / h[i];
        (0..2).map(of).sum()
    };
    let all = states(&s);
    let most = all
        .iter()
        .map(|(_, state)| energy(state))
        .fold(0.0, Real::max);
    assert!(
        most < 1.5 * energy(&all[0].1),
        "{}",
        most / energy(&all[0].1)
    );
}

#[test]
fn no_step_takes_water_further_than_a_cell() {
    let s = along(&[2.0, 1.0, 0.0, 0.5], &[1e-3, 0.0, 1e-5, 0.2], 1.0, 0);
    for pair in states(&s).windows(2) {
        let ([before, after], h) = ([pair[0].0, pair[1].0], &pair[1].1[0]);
        for (h, q) in h.iter().zip(&pair[1].1[1]) {
            assert!((after - before) * q.abs() <= h * (1.0 + 1e-12));
        }
    }
}

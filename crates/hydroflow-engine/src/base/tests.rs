//! Short checks of the base scheme. The verification cases live elsewhere.

use super::{Base, Grid, Setup, Side, StepInfo};

const G: f64 = 9.81;
pub(super) const WALLS: [Side; 4] = [Side::Wall; 4];

/// Deterministic numbers in `[0, 1)`.
pub(super) struct Noise(pub u64);

impl Noise {
    pub fn list(&mut self, count: usize, low: f64, high: f64) -> Vec<f64> {
        (0..count)
            .map(|_| {
                self.0 ^= self.0 << 13;
                self.0 ^= self.0 >> 7;
                self.0 ^= self.0 << 17;
                low + (high - low) * ((self.0 >> 11) as f64 / (1_u64 << 53) as f64)
            })
            .collect()
    }
}

pub(super) fn setup(
    nx: usize,
    ny: usize,
    dx: f64,
    bed: Vec<f64>,
    n: f64,
    sides: [Side; 4],
) -> Setup {
    let grid = Grid { nx, ny, dx };
    Setup {
        grid,
        manning: vec![n; bed.len()],
        bed,
        sides: grid.whole(sides),
    }
}

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 1e-13 * (1.0 + b.abs()),
        "{a} instead of {b}"
    );
}

/// Every kind of side, so that each corner joins two different ones.
fn open_sides() -> [Side; 4] {
    [
        Side::Discharge {
            q: 0.8,
            speed: None,
            rate: 0.0,
        },
        Side::Level {
            eta: 1.6,
            speed: 0.4,
            rate: 0.0,
        },
        Side::Discharge {
            q: 0.3,
            speed: Some(1.1),
            rate: 0.0,
        },
        Side::Free,
    ]
}

/// A row of a few cells after one step short enough to be the one asked for.
fn row(bed: &[f64], h: &[f64], u: &[f64], n: f64, sides: [Side; 4], dt: f64) -> (Base, StepInfo) {
    let setup = setup(h.len(), 1, 1.0, bed.to_vec(), n, sides);
    let mut base = Base::new(setup, h.to_vec(), Some(u.to_vec()), None).unwrap();
    let info = base.step(dt).unwrap();
    assert_eq!((info.dt, info.redone), (dt, 0));
    (base, info)
}

#[test]
fn a_lake_with_dry_islands_stays_at_rest() {
    let bed = Noise(3).list(100, 0.0, 6.0);
    let h: Vec<f64> = bed.iter().map(|b| (3.0 - b).max(0.0)).collect();
    let mut sides = WALLS;
    sides[1] = Side::Level {
        eta: 3.0,
        speed: 0.0,
        rate: 0.0,
    };
    for n in [0.0, 0.03] {
        let mut base = Base::new(
            setup(10, 10, 2.0, bed.clone(), n, sides),
            h.clone(),
            None,
            None,
        )
        .unwrap();
        base.advance(100.0).unwrap();
        assert!(base.u().iter().chain(base.v()).all(|u| u.abs() < 1e-12));
        assert!(base.h().iter().zip(&h).all(|(a, b)| (a - b).abs() < 1e-12));
    }
}

/// The three averaged passes of a step, on two numbers `(water, momentum)`.
fn three_passes(start: [f64; 2], pass: impl Fn([f64; 2]) -> (f64, [f64; 2])) -> (f64, [f64; 2]) {
    let mean = |a: f64, x: [f64; 2]| [0, 1].map(|k| a * start[k] + (1.0 - a) * x[k]);
    let (f1, x) = pass(start);
    let (f2, x) = pass(x);
    let (f3, x) = pass(mean(0.75, x));
    ((f1 + f2 + 4.0 * f3) / 6.0, mean(1.0 / 3.0, x))
}

/// Dam break between two cells, the right one 0.2 m higher.
#[test]
fn two_cells_follow_the_hand_computation() {
    let (dt, n) = (0.05, 0.03);
    let (base, info) = row(&[0.0, 0.2], &[1.0, 0.4], &[0.0; 3], n, WALLS, dt);
    // The mean depth stays 0.7 m. The left cell gives, and the higher level pushes with 0.7 m.
    let (f, [a, m]) = three_passes([1.0, 0.0], |[a, m]| {
        let u = m / 0.7;
        let f = a * u;
        // Both dual edges carry half of the discharge, the left one without speed.
        let r = m - dt * 0.5 * f * u;
        let p = dt * G * ((1.4 - a + 0.2) - a);
        let friction = dt * G * n * n * u / 0.7_f64.powf(1.0 / 3.0);
        let u = (r - 0.7 * p) / (0.7 + friction);
        (f, [a - dt * f, 0.7 * u])
    });
    close(base.h()[0], a);
    close(base.h()[1], 1.4 - a);
    close(base.u()[1], m / 0.7);
    close(base.fluxes().0[1], f);
    assert_eq!((base.u()[0], base.u()[2], info.inflow), (0.0, 0.0, 0.0));
}

/// One cell between an imposed level and a wall.
#[test]
fn a_level_side_follows_the_hand_computation() {
    let level = Side::Level {
        eta: 1.5,
        speed: 0.5,
        rate: 0.0,
    };
    let dt = 0.02;
    let sides = [level, Side::Wall, Side::Wall, Side::Wall];
    let (base, info) = row(&[0.5], &[0.6], &[0.2, 0.0], 0.0, sides, dt);
    // The outside depth is 1. Entering water comes from it, and brings its own speed.
    let depth = |h: f64| 0.5 * (1.0 + h);
    let (f, [h, m]) = three_passes([0.6, depth(0.6) * 0.2], |[h, m]| {
        let f = m / depth(h);
        let r = m - dt * (0.5 * f * f - f * 0.5);
        (f, [h + dt * f, r - depth(h) * dt * G * (h - 1.0)])
    });
    close(base.h()[0], h);
    close(info.inflow, dt * f);
    close(base.u()[0], m / depth(h));
}

/// Water too thin to be computed is written as zero.
#[test]
fn vanishing_depths_are_written_as_zero() {
    let (base, _) = row(
        &[0.0; 3],
        &[1e-90, 1e-110, 0.0],
        &[0.0; 4],
        0.0,
        WALLS,
        1e-3,
    );
    assert!(base.h()[0] > 0.0);
    assert_eq!(base.h()[2], 0.0);
    assert!(base.h().iter().all(|h| *h == 0.0 || *h >= 1e-100));
}

/// Images of a problem open on its four sides: the corners join every kind of side.
#[test]
fn mirrors_and_transposition_give_the_same_bits() {
    let (nx, ny) = (9, 7);
    let mut noise = Noise(5);
    let bed = noise.list(nx * ny, 0.0, 1.5);
    let h: Vec<f64> = bed.iter().map(|b| (0.9 - b).max(0.0)).collect();
    let run = |nx, ny, bed, h, sides| {
        let mut base = Base::new(setup(nx, ny, 0.5, bed, 0.03, sides), h, None, None).unwrap();
        base.advance(3.0).unwrap();
        base
    };
    let sides = open_sides();
    let base = run(nx, ny, bed.clone(), h.clone(), sides);
    let mirror = |a: &[f64]| -> Vec<f64> {
        a.chunks(nx)
            .flat_map(|row| row.iter().rev().copied())
            .collect()
    };
    let turned = [sides[1], sides[0], sides[2], sides[3]];
    let image = run(nx, ny, mirror(&bed), mirror(&h), turned);
    assert_eq!(image.h(), mirror(base.h()));
    assert_eq!(image.v(), mirror(base.v()));
    let transpose = |a: &[f64], width: usize| -> Vec<f64> {
        (0..width)
            .flat_map(|i| a.iter().skip(i).step_by(width).copied())
            .collect()
    };
    let turned = [sides[2], sides[3], sides[0], sides[1]];
    let image = run(ny, nx, transpose(&bed, nx), transpose(&h, nx), turned);
    assert_eq!(image.h(), transpose(base.h(), nx));
    assert_eq!(image.v(), transpose(base.u(), nx + 1));
    assert_eq!(image.u(), transpose(base.v(), nx));
}

#[test]
fn water_is_counted_and_threads_change_nothing() {
    let mut noise = Noise(11);
    for case in 0..12 {
        let sides = if case % 2 == 0 { WALLS } else { open_sides() };
        let bed: Vec<f64> = noise
            .list(400, -4.0, 4.0)
            .iter()
            .map(|b| b.max(0.0))
            .collect();
        let h: Vec<f64> = noise
            .list(400, -1.0, 2.0)
            .iter()
            .map(|h| h.max(0.0))
            .collect();
        let water: f64 = h.iter().sum();
        let run = |threads| {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
            let setup = setup(20, 20, 1.0, bed.clone(), 0.03, sides);
            let mut base = Base::new(setup, h.clone(), None, None).unwrap();
            let steps = pool.unwrap().install(|| base.advance(5.0)).unwrap();
            (base, steps)
        };
        let (base, steps) = run(1);
        let inflow: f64 = steps.iter().map(|s| s.inflow).sum();
        let gap = base.h().iter().sum::<f64>() - water - inflow;
        assert!(gap.abs() < 1e-11 * water, "case {case}: {gap}");
        assert!(base.h().iter().all(|h| *h >= 0.0));
        let (other, same) = run(5);
        assert_eq!(steps, same);
        assert_eq!(
            (base.h(), base.u(), base.v()),
            (other.h(), other.u(), other.v())
        );
    }
}

#[test]
fn invalid_input_is_refused() {
    let mut sides = WALLS;
    sides[0] = Side::Discharge {
        q: -0.1,
        speed: None,
        rate: 0.0,
    };
    let flat = |sides| setup(2, 1, 1.0, vec![0.0; 2], 0.0, sides);
    assert!(Base::new(flat(sides), vec![1.0; 2], None, None).is_err());
    // The product of these two sizes wraps round to the two cells given.
    let mut absurd = flat(WALLS);
    (absurd.grid.nx, absurd.grid.ny) = ((1 << 63) + 1, 2);
    assert!(Base::new(absurd, vec![1.0; 2], None, None).is_err());
    let mut base = Base::new(flat(WALLS), vec![1.0, 0.5], None, None).unwrap();
    for dt in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(base.step(dt).is_err() && base.advance(dt).is_err());
    }
    assert_eq!(base.h(), [1.0, 0.5]);
}

/// A state that overflows is reported and left as it was.
#[test]
fn a_failed_step_leaves_the_state() {
    let h = vec![1e308, 1e308, 1.0];
    let mut base = Base::new(
        setup(3, 1, 1.0, vec![0.0; 3], 0.0, WALLS),
        h.clone(),
        None,
        None,
    )
    .unwrap();
    assert!(base.step(1.0).is_err());
    assert_eq!(base.h(), h);
}

/// Limited values at the faces of a row, where the ends have no slope.
#[test]
fn face_values_are_extended_from_both_neighbours() {
    let (h, u) = (vec![1.0, 0.9, 0.6, 0.5], vec![0.0, 1.0, 1.5, 1.0, 0.0]);
    let mut base = Base::new(setup(4, 1, 1.0, vec![0.0; 4], 0.0, WALLS), h, Some(u), None).unwrap();
    super::pass::duals(&base.frame, &base.states[0], &mut base.duals[0]);
    let row = |field: usize| {
        let first = super::slot(base.frame.w, super::DUALS, field, 2 * base.frame.w + 1);
        &base.duals[0].data[first..first + 5]
    };
    for (value, expected) in row(super::FLUX)
        .iter()
        .zip([0.0, 1.0, 0.85 * 1.5, 0.55, 0.0])
    {
        close(*value, expected);
    }
    for (value, expected) in row(super::frame::SLOPE)
        .iter()
        .zip([0.0, 0.25, 0.0, -0.25, 0.0])
    {
        close(*value, expected);
    }
}

/// A level that leaves its side dry also stops the speed that the caller reads and may save.
#[test]
fn a_dried_level_side_publishes_no_speed() {
    let sides = |eta| {
        let level = Side::Level {
            eta,
            speed: 0.0,
            rate: 0.0,
        };
        [level, Side::Wall, Side::Wall, Side::Wall]
    };
    let flat = || setup(2, 1, 1.0, vec![0.0; 2], 0.0, sides(1.0));
    let (low, high) = [0.0, 1.0].map(|eta| flat().grid.whole(sides(eta))).into();
    let u = Some(vec![-2.0, 0.0, 0.0]);
    let mut base = Base::new(flat(), vec![0.0; 2], u, None).unwrap();
    base.step(0.01).unwrap();
    assert!(base.u()[0] < -1.0);
    base.set_sides(&low).unwrap();
    assert_eq!(base.u(), [0.0; 3]);
    base.set_sides(&high).unwrap();
    let (h, u) = (base.h().to_vec(), base.u().to_vec());
    let mut again = Base::new(flat(), h, Some(u), None).unwrap();
    base.step(0.01).unwrap();
    again.step(0.01).unwrap();
    assert_eq!((base.h(), base.u()), (again.h(), again.u()));
}

/// A row between two levels: waves also cross it, and the step must follow them.
#[test]
fn a_lake_between_two_levels_stays_at_rest_in_a_row() {
    let bed: Vec<f64> = (0..16)
        .map(|i| if i == 0 { 1.2 } else { 0.01 * f64::from(i % 2) })
        .collect();
    let h: Vec<f64> = bed.iter().map(|b| 1.4 - b).collect();
    let level = Side::Level {
        eta: 1.4,
        speed: 0.0,
        rate: 0.0,
    };
    let (row, column) = (
        [WALLS[0], WALLS[1], level, level],
        [level, level, WALLS[2], WALLS[3]],
    );
    for (nx, ny, sides) in [(16, 1, row), (1, 16, column)] {
        let setup = setup(nx, ny, 1.0, bed.clone(), 0.0, sides);
        let mut base = Base::new(setup, h.clone(), None, None).unwrap();
        for _ in 0..500 {
            base.step(1e6).unwrap();
        }
        let speed = (base.u().iter().chain(base.v())).fold(0.0_f64, |m, u| m.max(u.abs()));
        let moved = (base.h().iter().zip(&h)).fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{nx} x {ny}: {speed:.1e} m/s, {moved:.1e} m, limit 1e-12");
        assert!(speed <= 1e-12 && moved <= 1e-12, "{speed:e} {moved:e}");
    }
}

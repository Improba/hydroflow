//! Short checks of the base scheme. The verification cases live elsewhere.

use super::{Base, Grid, Setup, Side, StepInfo};

const G: f64 = 9.81;
const WALLS: [Side; 4] = [Side::Wall; 4];

/// Deterministic numbers in `[0, 1)`.
struct Noise(u64);

impl Noise {
    fn list(&mut self, count: usize, low: f64, high: f64) -> Vec<f64> {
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

fn setup(nx: usize, ny: usize, dx: f64, bed: Vec<f64>, n: f64, sides: [Side; 4]) -> Setup {
    Setup {
        grid: Grid { nx, ny, dx },
        manning: vec![n; bed.len()],
        bed,
        sides,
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
        },
        Side::Level {
            eta: 1.6,
            speed: 0.4,
        },
        Side::Discharge {
            q: 0.3,
            speed: Some(1.1),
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

/// Dam break between two cells: the first pass starts from rest, the second one moves water.
#[test]
fn two_cells_follow_the_hand_computation() {
    let (dt, n) = (0.05, 0.03);
    let (base, info) = row(&[0.0, 0.2], &[1.0, 0.4], &[0.0; 3], n, WALLS, dt);
    // First pass: no discharge yet; the higher level on the left pushes with the mean depth.
    let p = dt * G * (0.6 - 1.0);
    let u1 = -0.7 * p / 0.7;
    // Second pass: the left cell gives, both dual edges carry half of its discharge.
    let f = u1;
    let (a, b) = (1.0 - dt * f, 0.4 + dt * f);
    let r = 0.7 * u1 - dt * (0.5 * f * u1 - 0.0);
    let p = dt * G * (b + 0.2 - a);
    let friction = dt * G * n * n * u1 / 0.7_f64.powf(1.0 / 3.0);
    let u2 = (r - 0.7 * p) / (0.7 + friction);
    close(base.h()[0], 0.5 * (1.0 + a));
    close(base.h()[1], 0.5 * (0.4 + b));
    close(base.u()[1], 0.5 * u2);
    close(base.fluxes().0[1], 0.5 * f);
    assert_eq!((base.u()[0], base.u()[2], info.inflow), (0.0, 0.0, 0.0));
}

/// One cell between an imposed level and a wall.
#[test]
fn a_level_side_follows_the_hand_computation() {
    let level = Side::Level {
        eta: 1.5,
        speed: 0.5,
    };
    let dt = 0.02;
    let (base, info) = row(
        &[0.5],
        &[0.6],
        &[0.2, 0.0],
        0.0,
        [level, Side::Wall, Side::Wall, Side::Wall],
        dt,
    );
    // The outside depth is 1. Entering water comes from it, and brings its own speed.
    let pass = |h: f64, u: f64| {
        let f = u;
        let new = h + dt * f;
        let r = 0.5 * (1.0 + h) * u - dt * (0.5 * f * u - f * 0.5);
        let p = dt * G * (new - 1.0);
        (f, new, (r - 0.5 * (1.0 + new) * p) / (0.5 * (1.0 + new)))
    };
    let (f1, h1, u1) = pass(0.6, 0.2);
    let (f2, h2, u2) = pass(h1, u1);
    let h = 0.5 * (0.6 + h2);
    close(base.h()[0], h);
    close(info.inflow, 0.5 * dt * (f1 + f2));
    let momentum = 0.5 * (0.8 * 0.2 + 0.5 * (1.0 + h2) * u2);
    close(base.u()[0], momentum / (0.5 * (1.0 + h)));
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
    };
    let flat = |sides| setup(2, 1, 1.0, vec![0.0; 2], 0.0, sides);
    assert!(Base::new(flat(sides), vec![1.0; 2], None, None).is_err());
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

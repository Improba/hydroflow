//! One step beside a side where water leaves, computed by hand, on the whole grid and on the
//! divided one.

use hydroflow_engine::base::{Base, Grid, Setup, Side, Sides};
use hydroflow_engine::divided::{self, Divided, Mesh};

const G: f64 = 9.81;

/// Depth, speed of the eastern face and its discharge, after one step `dt` of a cell of 1 m, whose
/// other sides are walls. The regular engine first, then the divided one.
fn step(h: f64, u: f64, n: f64, east: Side, dt: f64) -> [[f64; 3]; 2] {
    let grid = Grid {
        nx: 1,
        ny: 1,
        dx: 1.0,
    };
    let sides: Sides = grid.whole([Side::Wall, east, Side::Wall, Side::Wall]);
    let setup = Setup {
        grid,
        bed: vec![0.3],
        manning: vec![n],
        sides: sides.clone(),
    };
    let mut base = Base::new(setup, vec![h], Some(vec![0.0, u]), None).unwrap();
    assert_eq!(base.step(dt).unwrap().dt, dt);
    let mesh = Mesh::new(grid, &[0], [false; 2]).unwrap();
    let face = mesh.sides().iter().find(|at| at.side == 1).unwrap().face;
    let mut speeds = vec![0.0; mesh.faces().len()];
    speeds[face] = u;
    let setup = divided::Setup {
        mesh,
        bed: vec![0.3],
        manning: vec![n],
        sides,
    };
    let mut divided = Divided::new(setup, vec![h], Some(speeds)).unwrap();
    assert_eq!(divided.step(dt).unwrap().dt, dt);
    [
        [base.h()[0], base.u()[1], base.fluxes().0[1]],
        [
            divided.h()[0],
            divided.speeds()[face],
            divided.fluxes()[face],
        ],
    ]
}

/// The three averaged passes of a step on the depth and the momentum of the face, which moves half
/// of the water of its cell.
fn by_hand(h: f64, u: f64, pass: impl Fn(f64, f64) -> [f64; 2]) -> [f64; 3] {
    let start = [h, 0.5 * h * u];
    let flow = |[h, m]: [f64; 2]| {
        if h > 0.0 {
            h * (m / (0.5 * h)).max(0.0)
        } else {
            0.0
        }
    };
    let next = |[h, m]: [f64; 2]| {
        let [h, u] = pass(h, if h > 0.0 { m / (0.5 * h) } else { 0.0 });
        [h, 0.5 * h * u]
    };
    let mean = |a: f64, x: [f64; 2]| [0, 1].map(|k| a * start[k] + (1.0 - a) * x[k]);
    let one = next(start);
    let two = mean(0.75, next(one));
    let [h, m] = mean(1.0 / 3.0, next(two));
    [
        h,
        m / (0.5 * h),
        (flow(start) + flow(one) + 4.0 * flow(two)) / 6.0,
    ]
}

fn close(found: [[f64; 3]; 2], expected: [f64; 3]) {
    for values in found {
        for (a, b) in values.into_iter().zip(expected) {
            assert!((a - b).abs() < 1e-13, "{values:?} instead of {expected:?}");
        }
    }
}

/// The water that moves with the face is half of the cell, but it is as deep as the cell.
#[test]
fn a_free_outflow_is_braked_over_the_depth_of_its_cell() {
    let (dt, n) = (0.02, 0.08);
    for (h, u) in [(0.5, 3.0), (0.02, 0.4)] {
        let expected = by_hand(h, u, |h, u| {
            let end = h - dt * h * u;
            let friction = dt * G * n * n * u / (2.0 * end.cbrt());
            [end, (0.5 * h * u - dt * h * u * u) / (0.5 * end + friction)]
        });
        close(step(h, u, n, Side::Free, dt), expected);
    }
}

/// Nothing but the weight of the water on the slope given pushes it out, whatever its regime.
#[test]
fn a_normal_outflow_weighs_its_water_on_the_slope_given() {
    let (dt, n, slope) = (0.02, 0.08, 0.05);
    for (h, u) in [(0.5, 3.0), (0.5, 0.2), (0.02, 0.0)] {
        let expected = by_hand(h, u, |h, u| {
            let end = h - dt * h * u;
            let friction = dt * G * n * n * u / (2.0 * end.cbrt());
            let weight = dt * G * slope * 0.5 * h;
            [
                end,
                (0.5 * h * u - dt * h * u * u + weight) / (0.5 * end + friction),
            ]
        });
        close(step(h, u, n, Side::Normal { slope }, dt), expected);
    }
    // Water that comes back is pushed out and none enters.
    for [h, u, flux] in step(0.5, -1.0, n, Side::Normal { slope }, dt) {
        assert!(h == 0.5 && u > -1.0 && flux == 0.0, "{h} {u} {flux}");
    }
}

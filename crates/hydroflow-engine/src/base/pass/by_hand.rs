//! One pass beside a side with several conditions, computed by hand.

use super::{Flows, Mean, SPEEDS, Window, duals, face_rate, pass};
use crate::base::{Base, Grid, Setup, Side, slot};

const LIMIT: f64 = 1e-12;

/// A flat and smooth grid whose western faces have these conditions, the others being walls.
fn open(nx: usize, west: Vec<Side>, h: Vec<f64>, u: Vec<f64>, v: Vec<f64>) -> Base {
    rough(0.0, nx, west, h, u, v)
}

/// The same with this Manning coefficient.
fn rough(n: f64, nx: usize, west: Vec<Side>, h: Vec<f64>, u: Vec<f64>, v: Vec<f64>) -> Base {
    let ny = west.len();
    let grid = Grid { nx, ny, dx: 1.0 };
    let mut sides = grid.whole([Side::Wall; 4]);
    sides[0] = west;
    let setup = Setup {
        grid,
        bed: vec![0.0; nx * ny],
        manning: vec![n; nx * ny],
        sides,
    };
    Base::new(setup, h, Some(u), Some(v)).unwrap()
}

/// Water enters through the lower western face and leaves through the upper one. `v` is the speed
/// along the side on the face between their cells. All depths are 1 m.
fn beside(entry: f64, exit: f64, v: f64) -> Base {
    let level = Side::Level {
        eta: 1.0,
        speed: 0.0,
        rate: 0.0,
    };
    let discharge = Side::Discharge {
        q: entry,
        speed: None,
        rate: 0.0,
    };
    let mut speeds = vec![0.0; 9];
    speeds[3] = v;
    let u = vec![0.0, 0.0, 0.0, 0.0, -exit, 0.0, 0.0, 0.0];
    open(3, vec![discharge, level], vec![1.0; 6], u, speeds)
}

/// Equal discharges leave the speed along the side alone, as the theory states in its limits. An
/// exit twice as large takes away half of the difference at this speed.
#[test]
fn an_entry_beside_an_exit_exchanges_their_sum() {
    let (entry, v, lam) = (0.2, 0.3, 1.0 / 64.0);
    for (exit, across, asked) in [(0.2, 0.0, 0.225), (0.4, 0.1, 0.375)] {
        let mut base = beside(entry, exit, v);
        let Base {
            frame,
            states: [x, y, _],
            duals: [q, ..],
            ..
        } = &mut base;
        duals(frame, x, q);
        // The face lies between the first cells of two rows.
        let (w, row) = (frame.w, 2);
        let window = Window::new(&q.data, super::DUALS, w, row, &(2..3));
        let [_, _, from_side, _] = Flows::new(&window, 1).around(0);
        assert!((-from_side - across).abs() <= LIMIT, "{from_side}");
        // Half of 0.3 goes on northwards, and an extended speed weighs 3/2.
        let rate = face_rate(frame, x, q, row);
        assert!((rate - asked).abs() <= LIMIT, "{rate}");
        frame.set_entries(x, q);
        // The imposed discharge never shows as the speed of its face.
        assert_eq!(x.u[slot(w, SPEEDS, 0, frame.cell(0, 0) - 1)], 0.0);
        let start = Mean {
            share: 0.0,
            state: x,
            duals: q,
        };
        assert!(pass(frame, x, q, lam, start, y));
        let (south, north) = (1.0 - lam * (0.3 - entry), 1.0 - lam * (exit - 0.3));
        let speed = (v - lam * (0.15 * v + across * v)) / (0.5 * (south + north));
        let found = y.u[slot(w, SPEEDS, 1, frame.cell(0, 0))];
        assert!((found - speed).abs() <= LIMIT, "{found} instead of {speed}");
        // Half of the entry reaches the opposite face, at 0.2 m/s.
        let speed = lam * (0.5 * entry) * 0.2 / (0.5 * (south + 1.0));
        let found = y.u[slot(w, SPEEDS, 0, frame.cell(0, 0))];
        assert!((found - speed).abs() <= LIMIT, "{found} instead of {speed}");
    }
}

/// A wall between two levels has no slope of its own: speeds of -1 and 1 m/s around it would
/// extend its zero to 1/2, and the face above would receive it.
#[test]
fn a_wall_between_two_levels_keeps_its_zero() {
    let level = Side::Level {
        eta: 1.0,
        speed: 0.0,
        rate: 0.0,
    };
    let u = vec![-1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let west = vec![level, Side::Wall, level];
    let mut base = open(1, west, vec![1.0; 3], u, vec![0.0, 1.0, 1.0, 0.0]);
    let Base {
        frame,
        states: [x, y, _],
        duals: [q, ..],
        ..
    } = &mut base;
    duals(frame, x, q);
    let lam = 1.0 / 64.0;
    let start = Mean {
        share: 0.0,
        state: x,
        duals: q,
    };
    assert!(pass(frame, x, q, lam, start, y));
    // Upper face: 1 m2/s enters at no speed. In its cell, half of the unit discharge comes from
    // the wall below, which gives nothing, and half of the entry goes on to the east wall.
    let depth = 0.5 * (1.0 + (1.0 + lam * 2.0));
    let speed = (1.0 - lam * 0.5) / depth;
    let found = y.u[slot(frame.w, SPEEDS, 0, frame.cell(0, 2) - 1)];
    assert!((found - speed).abs() <= LIMIT, "{found} instead of {speed}");
}

/// Slopes reach across a dry crest of one cell: emptying the last cell changes what leaves the
/// second one. This is the reach of a slope, not a leak.
#[test]
fn a_slope_reaches_across_one_dry_cell() {
    for (last, expected) in [(1.0, 3.0_f64), (0.0, 2.25)] {
        let (h, v) = (vec![1.0, 1.0, 0.0, last], vec![0.0; 8]);
        let u = vec![0.0, -3.0, -1.0, 1.0, 0.0];
        let mut base = open(4, vec![Side::Wall], h, u, v);
        let Base {
            frame,
            states: [x, y, _],
            duals: [q, ..],
            ..
        } = &mut base;
        duals(frame, x, q);
        let lam = 1.0 / 64.0;
        let start = Mean {
            share: 0.0,
            state: x,
            duals: q,
        };
        assert!(pass(frame, x, q, lam, start, y));
        // The first two cells keep a mean depth of 1 m and have the same level. The first takes
        // away 1.5 m2/s at 3 m/s: what the second one brings is the rest.
        let speed = y.u[slot(frame.w, SPEEDS, 0, frame.cell(0, 0))];
        let brought = 4.5 - (speed + 3.0) / lam;
        assert!((brought - expected).abs() <= LIMIT, "{brought}");
    }
}

/// One cell 1 m deep beside a level of 0.8 m, whose face moves 0.9 m of water at 0.5 m/s. Half of
/// its discharge goes on to the wall opposite, where nothing moves, and the calm water outside gives
/// no speed. The bed brakes over the real half of the face only, for water that leaves or enters.
#[test]
fn a_level_brakes_its_face_over_half_a_cell() {
    let (n, lam) = (0.05, 1.0 / 64.0);
    for (u, flux, lost) in [(-0.5, -0.5, -0.25), (0.5, 0.4, 0.1)] {
        let level = Side::Level {
            eta: 0.8,
            speed: 0.0,
            rate: 0.0,
        };
        let mut base = rough(n, 1, vec![level], vec![1.0], vec![u, 0.0], vec![0.0; 2]);
        let Base {
            frame,
            states: [x, y, _],
            duals: [q, ..],
            ..
        } = &mut base;
        duals(frame, x, q);
        let start = Mean {
            share: 0.0,
            state: x,
            duals: q,
        };
        assert!(pass(frame, x, q, lam, start, y));
        let force = 0.9 * u - lam * lost - lam * 9.81 * 0.9 * (1.0 - 0.8);
        let depth = 0.5 * (0.8 + (1.0 + lam * flux));
        let brake = lam * 9.81 * n * n * 0.5 / depth.cbrt();
        let found = y.u[slot(frame.w, SPEEDS, 0, frame.cell(0, 0) - 1)];
        let gap = |share: f64| (found - force / (depth + share * brake)).abs();
        let gaps = [0.0, 0.5, 1.0].map(gap);
        println!("speed {found}, gap to no brake, half a brake and a whole one: {gaps:?}");
        assert!(gap(0.5) <= LIMIT);
        assert!(gap(0.0) > 1e-6 && gap(1.0) > 1e-6);
    }
}

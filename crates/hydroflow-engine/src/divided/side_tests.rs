//! One pass beside a side with several conditions, computed by hand, on whole and divided cells.

use super::pass::Mean;
use super::tests::exchanged;
use super::{Divided, Mesh, Setup};
use crate::base::{Grid, Side};

const LIMIT: f64 = 1e-12;
const LAM: f64 = 1.0 / 64.0;
const LEVEL: Side = Side::Level {
    eta: 1.0,
    speed: 0.0,
    rate: 0.0,
};

/// Flat and smooth cells of 1 m whose western faces have these conditions, the others being walls.
/// `speed` gives that of each face from its axis and centre.
fn open(
    nx: usize,
    levels: &[u32],
    west: Vec<Side>,
    h: &[f64],
    speed: impl Fn(usize, [f64; 2]) -> f64,
) -> Divided {
    rough(0.0, nx, levels, west, h, speed)
}

/// The same with this Manning coefficient.
fn rough(
    n: f64,
    nx: usize,
    levels: &[u32],
    west: Vec<Side>,
    h: &[f64],
    speed: impl Fn(usize, [f64; 2]) -> f64,
) -> Divided {
    let ny = west.len();
    let grid = Grid { nx, ny, dx: 1.0 };
    let mesh = Mesh::new(grid, levels, [false; 2]).unwrap();
    let mut sides = grid.whole([Side::Wall; 4]);
    sides[0] = west;
    let speeds = (0..mesh.faces().len()).map(|k| speed(mesh.faces()[k].axis, place(&mesh, k)));
    let speeds = speeds.collect();
    let cells = mesh.cells().len();
    let setup = Setup {
        mesh,
        bed: vec![0.0; cells],
        manning: vec![n; cells],
        sides,
    };
    Divided::new(setup, h.to_vec(), Some(speeds)).unwrap()
}

fn place(mesh: &Mesh, face: usize) -> [f64; 2] {
    let at = &mesh.faces()[face];
    // Centres count half divisions, and all starting cells measure 1 m.
    let deepest = mesh.cells().iter().map(|c| c.size[0]).max().unwrap();
    at.centre.map(|c| 0.5 * c as f64 / deepest as f64)
}

fn at(run: &Divided, axis: usize, centre: [f64; 2]) -> usize {
    let mesh = run.mesh();
    let here = |k: &usize| mesh.faces()[*k].axis == axis && place(mesh, *k) == centre;
    (0..mesh.faces().len()).find(here).unwrap()
}

/// Speeds after one pass.
fn pass(run: &mut Divided) -> Vec<f64> {
    let Divided {
        kernel,
        states: [x, y, _],
        duals: [q, ..],
        ..
    } = run;
    kernel.prepare(x, q).unwrap();
    let start = Mean {
        share: 0.0,
        state: x,
        duals: q,
    };
    kernel.pass(x, q, LAM, start, y).unwrap();
    y.u.clone()
}

/// Water that leaves through a side while moving with a face, m3/s.
fn across(run: &Divided, face: usize, side: usize) -> f64 {
    let mesh = run.mesh();
    let outside = mesh.faces().len() + mesh.sides().len() + side;
    let found = exchanged(&run.kernel).filter(|(faces, _)| *faces == [face, outside]);
    found.map(|(_, flow)| flow).sum()
}

fn entry(q: f64) -> Side {
    Side::Discharge {
        q,
        speed: None,
        rate: 0.0,
    }
}

/// The numbers of the same trial on the regular grid.
#[test]
fn an_entry_beside_an_exit_exchanges_their_sum() {
    let (q, v) = (0.2, 0.3);
    for (exit, leaving) in [(0.2, 0.0), (0.4, 0.1)] {
        let speed = |axis, [x, y]: [f64; 2]| match axis {
            0 if x == 0.0 && y > 1.0 => -exit,
            1 if x < 1.0 && y == 1.0 => v,
            _ => 0.0,
        };
        let mut run = open(3, &[0; 6], vec![entry(q), LEVEL], &[1.0; 6], speed);
        let after = pass(&mut run);
        let between = at(&run, 1, [0.5, 1.0]);
        let found = across(&run, between, 0);
        assert!((found - leaving).abs() <= LIMIT, "{found}");
        let (south, north) = (1.0 - LAM * (0.3 - q), 1.0 - LAM * (exit - 0.3));
        let speed = (v - LAM * (0.15 * v + leaving * v)) / (0.5 * (south + north));
        assert!((after[between] - speed).abs() <= LIMIT);
        let speed = LAM * (0.5 * q) * 0.2 / (0.5 * (south + 1.0));
        assert!((after[at(&run, 0, [1.0, 0.5])] - speed).abs() <= LIMIT);
        // What condition (C2) counts out of that face, whose area and depth are 1.
        let (x, q) = (&run.states[0], &mut run.duals[0]);
        run.kernel.prepare(x, q).unwrap();
        let out = run.kernel.left[between];
        assert!((out - (0.15 + leaving)).abs() <= LIMIT, "{out}");
    }
}

/// A whole cell receives 0.2 m3/s. The cell above, divided, loses 0.4 m2/s on its two small
/// western faces, 0.2 m3/s each. Two faces of 0.5 m join them. The western one holds a quarter of
/// the lower cell and half of the small one, the other only touches the side by the lower cell.
#[test]
fn exchanges_across_a_side_add_up_by_shares_on_divided_cells() {
    let speed = |axis, [x, y]: [f64; 2]| match axis {
        0 if x == 0.0 && y > 1.0 => -0.4,
        1 if y == 1.0 => 0.3,
        _ => 0.0,
    };
    let mut run = open(2, &[0, 0, 1, 0], vec![entry(0.2), LEVEL], &[1.0; 7], speed);
    pass(&mut run);
    let expected = [0.5 * 0.2 - 0.25 * 0.2, -0.25 * 0.2];
    for (x, expected) in [0.25, 0.75].into_iter().zip(expected) {
        let found = across(&run, at(&run, 1, [x, 1.0]), 0);
        assert!((found - expected).abs() <= LIMIT, "{found}");
    }
}

#[test]
fn a_wall_between_two_levels_keeps_its_zero() {
    let speed = |axis, [x, y]: [f64; 2]| match axis {
        0 if x == 0.0 => [-1.0, 0.0, 1.0][y as usize],
        1 if y > 0.0 && y < 3.0 => 1.0,
        _ => 0.0,
    };
    let west = vec![LEVEL, Side::Wall, LEVEL];
    let mut run = open(1, &[0; 3], west, &[1.0; 3], speed);
    let after = pass(&mut run);
    let speed = (1.0 - LAM * 0.5) / (0.5 * (1.0 + (1.0 + LAM * 2.0)));
    let found = after[at(&run, 0, [0.0, 2.5])];
    assert!((found - speed).abs() <= LIMIT, "{found} instead of {speed}");
}

/// Slopes reach across a dry cell, as on the regular grid. This is not a leak.
#[test]
fn a_slope_reaches_across_one_dry_cell() {
    for (last, expected) in [(1.0, 3.0), (0.0, 2.25_f64)] {
        let speed = |axis, [x, _]: [f64; 2]| match axis {
            0 => [0.0, -3.0, -1.0, 1.0, 0.0][x as usize],
            _ => 0.0,
        };
        let h = [1.0, 1.0, 0.0, last];
        let mut run = open(4, &[0; 4], vec![Side::Wall], &h, speed);
        let after = pass(&mut run);
        let brought = 4.5 - (after[at(&run, 0, [1.0, 0.5])] + 3.0) / LAM;
        assert!((brought - expected).abs() <= LIMIT, "{brought}");
    }
}

/// The numbers of the same trial on the regular grid.
#[test]
fn a_level_brakes_its_face_over_half_a_cell() {
    let n = 0.05;
    for (u, flux, lost) in [(-0.5, -0.5, -0.25), (0.5, 0.4, 0.1)] {
        let level = Side::Level {
            eta: 0.8,
            speed: 0.0,
            rate: 0.0,
        };
        let speed = |axis, [x, _]: [f64; 2]| if axis == 0 && x == 0.0 { u } else { 0.0 };
        let mut run = rough(n, 1, &[0], vec![level], &[1.0], speed);
        let after = pass(&mut run);
        let force = 0.9 * u - LAM * lost - LAM * 9.81 * 0.9 * (1.0 - 0.8);
        let depth = 0.5 * (0.8 + (1.0 + LAM * flux));
        let brake = LAM * 9.81 * n * n * 0.5 / depth.cbrt();
        let found = after[at(&run, 0, [0.0, 0.5])];
        let gap = |share: f64| (found - force / (depth + share * brake)).abs();
        let gaps = [0.0, 0.5, 1.0].map(gap);
        println!("speed {found}, gap to no brake, half a brake and a whole one: {gaps:?}");
        assert!(gap(0.5) <= LIMIT);
        assert!(gap(0.0) > 1e-6 && gap(1.0) > 1e-6);
    }
}

/// Nothing but the slope after the side moves this water.
#[test]
fn a_normal_depth_bounds_the_step_of_a_single_cell() {
    let grid = Grid {
        nx: 1,
        ny: 1,
        dx: 1.0,
    };
    let mut sides = grid.whole([Side::Wall; 4]);
    sides[1] = vec![Side::Normal { slope: 0.01 }];
    let setup = Setup {
        mesh: Mesh::new(grid, &[0], [false; 2]).unwrap(),
        bed: vec![0.0],
        manning: vec![0.03],
        sides,
    };
    let mut run = Divided::new(setup, vec![1.0], None).unwrap();
    let info = run.step(f64::MAX).unwrap();
    assert!(
        info.dt > 0.1 && info.dt < 1.0 && info.inflow < 0.0,
        "{info:?}"
    );
}

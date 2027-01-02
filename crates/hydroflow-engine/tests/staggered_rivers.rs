//! Rivers that enter by several faces of a side and leave at their normal depth.

use hydroflow_engine::base::{Base, Grid, Inlet, Setup, Side, Sides, share};
use hydroflow_engine::divided::{self, Divided, Mesh};

const G: f64 = 9.81;
const SLOPE: f64 = 0.002;
const N: f64 = 0.035;
const LEVEL: f64 = 1.1;

fn inlet(bed: f64, manning: f64, length: f64) -> Inlet {
    Inlet {
        bed,
        manning,
        length,
    }
}

fn close(a: f64, b: f64, limit: f64) {
    assert!((a - b).abs() <= limit * b.abs(), "{a} instead of {b}");
}

/// Discharge per metre carried at the level `LEVEL` above a bed.
fn carried(bed: f64, slope: Option<f64>, n: f64) -> f64 {
    let depth = (LEVEL - bed).max(0.0);
    slope.map_or(G.sqrt() * depth.powf(1.5), |slope| {
        slope.sqrt() / n * depth.powf(5.0 / 3.0)
    })
}

#[test]
fn one_level_carries_the_discharge_of_a_river() {
    let faces = [
        inlet(0.9, 0.05, 2.0),
        inlet(0.0, 0.03, 1.0),
        inlet(1.1, 0.04, 2.0),
        inlet(0.3, 0.04, 1.0),
        inlet(5.0, 0.01, 1.0),
    ];
    for slope in [None, Some(0.01)] {
        let expected = faces.map(|f| carried(f.bed, slope, f.manning));
        let total: f64 = (faces.iter().zip(expected))
            .map(|(f, q)| f.length * q)
            .sum();
        let shares = share(&faces, slope, total).unwrap();
        for (q, expected) in shares.iter().zip(expected) {
            assert!((q - expected).abs() < 1e-13, "{q} instead of {expected}");
        }
        assert_eq!((shares[2], shares[4]), (0.0, 0.0));
        // The order of the faces changes no bit, and no height of the ground matters.
        let mut turned = faces;
        turned.reverse();
        let mut back = share(&turned, slope, total).unwrap();
        back.reverse();
        assert_eq!(back, shares);
        // Small faces with the ground of a large one have its discharge.
        let mut cut = faces.to_vec();
        cut[0].length = 1.0;
        cut.insert(0, cut[0]);
        let cut = share(&cut, slope, total).unwrap();
        assert_eq!(cut[0], cut[1]);
        close(cut[1], shares[0], 1e-13);
    }
}

#[test]
fn shares_hold_for_any_discharge_and_none_shrinks_when_it_grows() {
    let faces: Vec<_> = (0..40)
        .map(|k| inlet(900.0 + 0.1 * f64::from(k * k % 37), 0.03, 5.0))
        .collect();
    for slope in [None, Some(0.001)] {
        let mut before = vec![0.0; faces.len()];
        for power in -300..8 {
            let total = 10.0_f64.powi(power);
            let shares = share(&faces, slope, total).unwrap();
            close(shares.iter().map(|q| 5.0 * q).sum(), total, 1e-14);
            assert!(shares.iter().zip(&before).all(|(new, old)| new >= old));
            before = shares;
        }
        assert_eq!(share(&faces, slope, 0.0).unwrap(), vec![0.0; faces.len()]);
    }
    assert!(share(&faces, None, -1.0).is_err());
    assert!(share(&faces, Some(0.0), 1.0).is_err());
    assert!(share(&[inlet(0.0, 0.0, 1.0)], Some(0.1), 1.0).is_err());
}

fn river(discharge: f64, rate: f64, slope: Option<f64>) -> Side {
    Side::River {
        river: 7,
        slope,
        discharge,
        rate,
    }
}

fn beds(grid: Grid) -> Vec<f64> {
    (0..grid.nx * grid.ny)
        .map(|k| {
            let (i, j) = (k % grid.nx, k / grid.nx);
            [0.4, 0.0, 0.7, 1.5][j] - SLOPE * grid.dx * i as f64
        })
        .collect()
}

fn valley(sides: [Side; 4]) -> (Grid, Setup) {
    let grid = Grid {
        nx: 6,
        ny: 4,
        dx: 10.0,
    };
    let bed = beds(grid);
    let setup = Setup {
        grid,
        manning: vec![N; bed.len()],
        bed,
        sides: grid.whole(sides),
    };
    (grid, setup)
}

/// The same with its two first columns divided.
fn divide(setup: &Setup) -> divided::Setup {
    let levels: Vec<u32> = (0..24).map(|k| u32::from(k % 6 < 2)).collect();
    let mesh = Mesh::new(setup.grid, &levels, [false; 2]).unwrap();
    // The ground falls along the river inside the large cells too.
    let bed = (mesh.cells().iter()).map(|cell| {
        let [i, j] = mesh.start(cell_index(&mesh, cell));
        let middle = (cell.corner[0] as f64 + 0.5 * cell.size[0] as f64) / 2.0;
        setup.bed[j * 6 + i] - SLOPE * 10.0 * (middle - 0.5 - i as f64)
    });
    divided::Setup {
        bed: bed.collect(),
        manning: vec![N; mesh.cells().len()],
        sides: setup.sides.clone(),
        mesh,
    }
}

fn cell_index(mesh: &Mesh, cell: &divided::Cell) -> usize {
    let place = |other: &divided::Cell| other.corner == cell.corner;
    mesh.cells().iter().position(place).unwrap()
}

/// Uniform flow in a channel with any cross section: no face needs to know the water present.
#[test]
fn a_uniform_river_keeps_its_depths() {
    let total: f64 = [0.4, 0.0, 0.7, 1.5]
        .iter()
        .map(|bed| 10.0 * carried(*bed, Some(SLOPE), N))
        .sum();
    let sides = [
        river(total, 0.0, Some(SLOPE)),
        Side::Normal { slope: SLOPE },
        Side::Wall,
        Side::Wall,
    ];
    let (grid, setup) = valley(sides);
    let depth = |k: usize| (LEVEL - [0.4, 0.0, 0.7, 1.5][k]).max(0.0);
    let speed = |k: usize| SLOPE.sqrt() / N * depth(k).powf(2.0 / 3.0);
    let h: Vec<f64> = (0..24).map(|k| depth(k / grid.nx)).collect();
    let u: Vec<f64> = (0..28).map(|k| speed(k / 7)).collect();
    let fine = divide(&setup);
    let mut base = Base::new(setup, h.clone(), Some(u), None).unwrap();
    for _ in 0..50 {
        base.step(1e6).unwrap();
    }
    for (found, h) in base.h().iter().zip(&h) {
        assert!((found - h).abs() < 1e-12, "{found} instead of {h}");
    }
    let rows: Vec<usize> = (0..fine.mesh.cells().len())
        .map(|k| fine.mesh.start(k)[1])
        .collect();
    let h: Vec<f64> = rows.iter().map(|row| depth(*row)).collect();
    let u: Vec<f64> = (fine.mesh.faces().iter())
        .map(|face| {
            let cell = face.cells.into_iter().find(|k| *k < rows.len()).unwrap();
            if face.axis == 0 {
                speed(rows[cell])
            } else {
                0.0
            }
        })
        .collect();
    let mut run = Divided::new(fine, h.clone(), Some(u)).unwrap();
    for _ in 0..50 {
        run.step(1e6).unwrap();
    }
    for (found, h) in run.h().iter().zip(&h) {
        assert!((found - h).abs() < 1e-12, "{found} instead of {h}");
    }
}

/// A river that starts from nothing on dry ground: only its own rise limits the first step.
#[test]
fn a_rising_river_shortens_its_step_and_brings_its_mean() {
    let sides = |q: f64| [river(q, 0.5, None), Side::Wall, Side::Wall, Side::Wall];
    let (grid, setup) = valley(sides(0.0));
    let fine = divide(&setup);
    let mut base = Base::new(setup, vec![0.0; 24], None, None).unwrap();
    let cells = fine.mesh.cells().len();
    let mut run = Divided::new(fine, vec![0.0; cells], None).unwrap();
    assert!(base.advance(1.0).is_err() && run.advance(1.0).is_err());
    // All enters by the lowest bed at critical depth: 5 m3/s over 10 m is what 20 s bring.
    let entered = |q: f64| 2.0 * (G * q).cbrt();
    let info = base.step(20.0).unwrap();
    assert_eq!(info.redone, 1);
    close(info.dt, 0.9 * 10.0 / entered(0.5), 1e-12);
    let (mut time, mut before) = (info.dt, info);
    for _ in 0..40 {
        close(
            100.0 * base.h().iter().sum::<f64>(),
            0.25 * time * time,
            1e-13,
        );
        let values: Sides = grid.whole(sides(0.5 * time));
        base.set_sides(&values).unwrap();
        before = base.step(20.0).unwrap();
        time += before.dt;
    }
    assert!(before.dt > 0.0);
    let info = run.step(20.0).unwrap();
    assert_eq!(info.redone, 1);
    close(info.dt, 0.9 * 5.0 / entered(0.5), 1e-12);
    let mut time = info.dt;
    for _ in 0..40 {
        close(run.volume(), 0.25 * time * time, 1e-13);
        run.set_sides(&grid.whole(sides(0.5 * time))).unwrap();
        time += run.step(20.0).unwrap().dt;
    }
}

#[test]
fn a_river_has_one_side_and_keeps_its_slope() {
    let (grid, mut setup) = valley([river(1.0, 0.0, Some(0.01)); 4]);
    let wrong = setup.clone();
    assert!(Base::new(wrong, vec![0.0; 24], None, None).is_err());
    let west = |side| grid.whole([side, Side::Normal { slope: 0.1 }, Side::Wall, Side::Wall]);
    setup.sides = west(river(1.0, 0.0, Some(0.01)));
    let mut base = Base::new(setup.clone(), vec![0.0; 24], None, None).unwrap();
    base.set_sides(&west(river(2.0, 0.1, Some(0.01)))).unwrap();
    assert!(base.set_sides(&west(river(1.0, 0.0, None))).is_err());
    let mut mixed = west(river(1.0, 0.0, Some(0.01)));
    mixed[0][2] = river(2.0, 0.0, Some(0.01));
    assert!(base.set_sides(&mixed).is_err());
    setup.manning.fill(0.0);
    assert!(Base::new(setup, vec![0.0; 24], None, None).is_err());
}

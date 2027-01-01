//! G3: without any division the scheme is that of the regular grid, whatever the sides.

use hydroflow_engine::base::{Base, Grid, Setup as BaseSetup, Side};
use hydroflow_engine::divided::{Divided, Setup};

use crate::tools::{FREE, Noise, WALLS, gap, mesh};

const LIMIT: f64 = 1e-12;
const DX: f64 = 0.5;

/// Largest gap in depths, speeds, discharges and volumes over 60 steps.
fn compare(nx: usize, ny: usize, seed: u64, n: f64, sides: [Side; 4]) -> f64 {
    gaps(nx, ny, seed, n, sides, false)
}

/// The same, each step starting from the state of the base scheme. A last film of water running
/// dry multiplies rounding at every step: two runs of the base scheme alone, whose first depths
/// differ by one unit of rounding, can part by 7e-11 m/s in a film of 4e-16 m.
fn compare_steps(nx: usize, ny: usize, seed: u64, n: f64, sides: [Side; 4]) -> f64 {
    gaps(nx, ny, seed, n, sides, true)
}

fn gaps(nx: usize, ny: usize, seed: u64, n: f64, sides: [Side; 4], restart: bool) -> f64 {
    let mut noise = Noise(seed);
    let cells = nx * ny;
    let bed = noise.some(cells, 0.5, 0.0, 2.0);
    let h = noise.some(cells, 0.7, 0.0, 2.0);
    let u = noise.some((nx + 1) * ny, 1.0, -2.0, 2.0);
    let v = noise.some(nx * (ny + 1), 1.0, -2.0, 2.0);
    let manning: Vec<f64> = noise.some(cells, 1.0, 0.5 * n, n);
    let grid = Grid { nx, ny, dx: DX };
    let setup = BaseSetup {
        grid,
        bed: bed.clone(),
        manning: manning.clone(),
        sides: grid.whole(sides),
    };
    let speeds = [&u[..], &v].concat();
    let mut base = Base::new(setup, h.clone(), Some(u), Some(v)).unwrap();
    let start = |h: &[f64], speeds: Vec<f64>| {
        let setup = Setup {
            mesh: mesh(nx, ny, DX, &vec![0; cells], false),
            bed: bed.clone(),
            manning: manning.clone(),
            sides: grid.whole(sides),
        };
        Divided::new(setup, h.to_vec(), Some(speeds)).unwrap()
    };
    let mut divided = start(&h, speeds);
    let mut worst = 0.0_f64;
    for _ in 0..60 {
        if restart {
            divided = start(base.h(), [base.u(), base.v()].concat());
        }
        let (a, b) = (base.step(FREE).unwrap(), divided.step(FREE).unwrap());
        assert_eq!(a.redone, b.redone);
        let fluxes = [base.fluxes().0, base.fluxes().1].concat();
        for gap in [
            (a.dt - b.dt).abs(),
            (a.inflow * DX * DX - b.inflow).abs(),
            gap(base.h(), divided.h()),
            gap(&[base.u(), base.v()].concat(), divided.speeds()),
            gap(&fluxes, divided.fluxes()),
        ] {
            worst = worst.max(gap);
        }
    }
    worst
}

fn discharge(speed: Option<f64>) -> Side {
    Side::Discharge {
        q: 0.6,
        speed,
        rate: 0.0,
    }
}

fn level(eta: f64, speed: f64) -> Side {
    Side::Level {
        eta,
        speed,
        rate: 0.0,
    }
}

fn kinds() -> [(&'static str, Side); 7] {
    [
        ("wall", Side::Wall),
        ("discharge", discharge(None)),
        ("discharge with speed", discharge(Some(1.3))),
        ("level", level(1.4, 0.0)),
        ("level with speed", level(1.1, 0.7)),
        ("dry level", level(-1.0, 0.0)),
        ("free", Side::Free),
    ]
}

/// Four different sides, turned `k` times.
fn turned(k: usize) -> [Side; 4] {
    let level = level(1.4, 0.3);
    let all = [discharge(None), level, discharge(Some(1.3)), Side::Free];
    [0, 1, 2, 3].map(|side| all[(side + k) % 4])
}

/// Each kind of side on each of the four sides, and all kinds together.
#[test]
fn g3_without_division_it_is_the_base_scheme() {
    let mut failed = false;
    let mut report = |name: &str, worst: f64| {
        println!("G3 {name}: {worst:.1e}, limit {LIMIT:.0e}");
        failed |= worst > LIMIT;
    };
    for (name, kind) in kinds() {
        let mut worst = 0.0_f64;
        for seed in 0..5 {
            for side in 0..4 {
                let mut sides = WALLS;
                sides[side] = kind;
                for n in [0.0, 0.03] {
                    worst = worst.max(compare(11, 9, seed, n, sides));
                }
            }
            let along = [kind, Side::Wall, Side::Wall, Side::Wall];
            worst = worst.max(compare(30, 1, seed, 0.03, along));
            let along = [Side::Wall, Side::Wall, kind, Side::Wall];
            worst = worst.max(compare(1, 30, seed, 0.03, along));
        }
        report(name, worst);
    }
    let runs = (0..20).map(|k| compare(11, 9, 100 + k as u64, 0.03, turned(k)));
    report("all kinds together", runs.fold(0.0, f64::max));
    assert!(!failed);
}

/// Rows and columns, each kind on each side, then on two sides that face each other, then all
/// kinds together, also around a single cell.
#[test]
fn g3_rows_and_columns_are_the_base_scheme() {
    let mut failed = false;
    let mut report = |name: &str, worst: f64| {
        println!("G3 lines, {name}: {worst:.1e}, limit {LIMIT:.0e}");
        failed |= worst > LIMIT;
    };
    for (name, kind) in kinds() {
        let mut worst = 0.0_f64;
        for seed in 0..5 {
            for side in 0..4 {
                let mut sides = WALLS;
                sides[side] = kind;
                let one = sides;
                sides[side ^ 1] = kind;
                for (nx, ny) in [(12, 1), (1, 12)] {
                    worst = worst.max(compare_steps(nx, ny, seed, 0.03, one));
                    worst = worst.max(compare_steps(nx, ny, seed, 0.0, sides));
                }
            }
        }
        report(name, worst);
    }
    let mut worst = 0.0_f64;
    for k in 0..20 {
        for (nx, ny) in [(9, 1), (1, 9), (1, 1)] {
            worst = worst.max(compare_steps(nx, ny, 200 + k as u64, 0.03, turned(k)));
        }
    }
    report("all kinds", worst);
    assert!(!failed);
}

/// Water crosses a row from one level to the other: the two outsides are distinct.
#[test]
fn g3_a_row_crossed_by_water_is_the_base_scheme() {
    let level = Side::Level {
        eta: 1.0,
        speed: 0.0,
        rate: 0.0,
    };
    let sides = [Side::Wall, Side::Wall, level, level];
    let grid = Grid {
        nx: 3,
        ny: 1,
        dx: 1.0,
    };
    let (ones, flat) = (vec![1.0; 3], vec![0.0; 3]);
    let (u, v) = (vec![0.0, 1.0, 1.0, 0.0], vec![1.0; 6]);
    let speeds = [&u[..], &v].concat();
    let setup = BaseSetup {
        grid,
        bed: flat.clone(),
        manning: flat.clone(),
        sides: grid.whole(sides),
    };
    let mut base = Base::new(setup, ones.clone(), Some(u), Some(v)).unwrap();
    let setup = Setup {
        mesh: mesh(3, 1, 1.0, &[0; 3], false),
        bed: flat.clone(),
        manning: flat,
        sides: grid.whole(sides),
    };
    let mut divided = Divided::new(setup, ones, Some(speeds)).unwrap();
    base.step(0.01).unwrap();
    divided.step(0.01).unwrap();
    let worst = gap(&[base.u(), base.v()].concat(), divided.speeds());
    let first = divided.speeds()[1];
    println!("G3 crossed row: {worst:.1e}, limit {LIMIT:.0e}, first speed {first:.6}");
    assert!(worst <= LIMIT && gap(base.h(), divided.h()) <= LIMIT);
}

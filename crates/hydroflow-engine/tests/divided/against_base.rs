//! G3: without any division the scheme is that of the regular grid, whatever the sides.

use hydroflow_engine::base::{Base, Grid, Setup as BaseSetup, Side};
use hydroflow_engine::divided::{Divided, Setup};

use crate::tools::{FREE, Noise, WALLS, gap, mesh};

const LIMIT: f64 = 1e-12;
const DX: f64 = 0.5;

/// Largest gap in depths, speeds, discharges and volumes over 60 steps.
fn compare(nx: usize, ny: usize, seed: u64, n: f64, sides: [Side; 4]) -> f64 {
    let mut noise = Noise(seed);
    let cells = nx * ny;
    let bed = noise.some(cells, 0.5, 0.0, 2.0);
    let h = noise.some(cells, 0.7, 0.0, 2.0);
    let u = noise.some((nx + 1) * ny, 1.0, -2.0, 2.0);
    let v = noise.some(nx * (ny + 1), 1.0, -2.0, 2.0);
    let manning: Vec<f64> = noise.some(cells, 1.0, 0.5 * n, n);
    let setup = BaseSetup {
        grid: Grid { nx, ny, dx: DX },
        bed: bed.clone(),
        manning: manning.clone(),
        sides,
    };
    let speeds = [&u[..], &v].concat();
    let mut base = Base::new(setup, h.clone(), Some(u), Some(v)).unwrap();
    let setup = Setup {
        mesh: mesh(nx, ny, DX, &vec![0; cells], false),
        bed,
        manning,
        sides,
    };
    let mut divided = Divided::new(setup, h, Some(speeds)).unwrap();
    let mut worst = 0.0_f64;
    for _ in 0..60 {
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

/// Each kind of side on each of the four sides, and all kinds together.
#[test]
fn g3_without_division_it_is_the_base_scheme() {
    let discharge = |speed| Side::Discharge { q: 0.6, speed };
    let level = |eta, speed| Side::Level { eta, speed };
    let kinds = [
        ("wall", Side::Wall),
        ("discharge", discharge(None)),
        ("discharge with speed", discharge(Some(1.3))),
        ("level", level(1.4, 0.0)),
        ("level with speed", level(1.1, 0.7)),
        ("dry level", level(-1.0, 0.0)),
        ("free", Side::Free),
    ];
    let mut failed = false;
    let mut report = |name: &str, worst: f64| {
        println!("G3 {name}: {worst:.1e}, limit {LIMIT:.0e}");
        failed |= worst > LIMIT;
    };
    for (name, kind) in kinds {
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
            worst = worst.max(compare(
                1,
                30,
                seed,
                0.03,
                [Side::Wall, Side::Wall, kind, Side::Wall],
            ));
        }
        report(name, worst);
    }
    let all = [
        discharge(None),
        level(1.4, 0.3),
        discharge(Some(1.3)),
        Side::Free,
    ];
    let turned = |k| [0_usize, 1, 2, 3].map(|side| all[(side + k) % 4]);
    let runs = (0..20).map(|k| compare(11, 9, 100 + k as u64, 0.03, turned(k)));
    report("all kinds together", runs.fold(0.0, f64::max));
    assert!(!failed);
}

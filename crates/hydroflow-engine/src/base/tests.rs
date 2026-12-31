//! Short checks of the base scheme. The verification cases live elsewhere.

use super::{
    Base, Grid, Setup, Side,
    flow::{State, Step},
    frame::{Active, Frame, open_cells},
    jacobian::System,
    rows::{Motion, Work},
};

const NORMAL: [f64; 2] = [0.64, 1.0];

/// Deterministic numbers in `[0, 1)`.
struct Noise(u64);

impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn list(&mut self, count: usize, low: f64, high: f64) -> Vec<f64> {
        (0..count)
            .map(|_| low + (high - low) * self.next())
            .collect()
    }
}

fn setup(nx: usize, ny: usize, dx: f64, bed: Vec<f64>, n: f64, sides: [Side; 4]) -> Setup {
    Setup {
        grid: Grid { nx, ny, dx },
        manning: vec![n; bed.len()],
        bed,
        sides,
        sigma: NORMAL,
    }
}

fn open_sides() -> [[Side; 4]; 3] {
    let level = |eta, speed| Side::Level { eta, speed };
    let entry = |q, speed| Side::Discharge { q, speed };
    [
        [Side::Wall; 4],
        [entry(0.8, None), Side::Free, level(1.6, 0.4), Side::Wall],
        [
            level(1.2, 0.0),
            entry(0.3, Some(1.1)),
            Side::Free,
            entry(0.5, None),
        ],
    ]
}

/// Every column of the matrix against centred differences of the residual.
#[test]
fn the_matrix_is_the_derivative_of_the_residual() {
    let mut noise = Noise(7);
    let (nx, ny, dt) = (5, 4, 0.3);
    for sides in open_sides() {
        for fast in [0.5, 4.0] {
            let bed = noise.list(nx * ny, 0.0, 0.4);
            let frame = Frame::new(setup(nx, ny, 1.0, bed, 0.05, sides)).unwrap();
            let state = |noise: &mut Noise| {
                let mut x = State {
                    h: vec![0.0; frame.len()],
                    u: vec![[0.0; 2]; frame.len()],
                };
                for p in 0..frame.len() {
                    if frame.inside(p) {
                        x.h[p] = 0.5 + noise.next();
                    }
                    for d in (0..2).filter(|&d| frame.kind[p][d].moves()) {
                        x.u[p][d] = fast * (noise.next() - 0.5);
                    }
                }
                for side in 0..4 {
                    for (ghost, inside) in frame.side_cells(side) {
                        x.h[ghost] = frame.outside_depth(side, inside);
                    }
                }
                x
            };
            let (old, x) = (state(&mut noise), state(&mut noise));
            let open = open_cells(&old.h);
            let active = Active::new(&frame, &open, &old.u);
            let step = Step {
                frame: &frame,
                active: &active,
                open: &open,
                old: &old,
                dt,
                lam: dt,
            };
            let mut work = Work::new(frame.len());
            work.evaluate(&step, &x);
            let mut system = System::default();
            system.build(&step, &work, &x, 1.0);
            let motions: Vec<_> = work.rows.iter().map(|r| r.face.map(|f| f.motion)).collect();
            let residual = |work: &Work, k: usize| {
                let row = &work.rows[active.cells[k] as usize];
                [row.mass, row.face[0].r, row.face[1].r]
            };
            let base: Vec<_> = (0..active.cells.len())
                .map(|k| residual(&work, k))
                .collect();
            let (mut checked, mut kinks) = (0, 0);
            for (c, &q) in active.cells.iter().enumerate() {
                let q = q as usize;
                for unknown in 0..3 {
                    let known = if unknown == 0 {
                        !frame.inside(q)
                    } else {
                        !frame.kind[q][unknown - 1].moves()
                    };
                    if known {
                        continue;
                    }
                    let mut moved = |e: f64| {
                        let mut y = x.clone();
                        if unknown == 0 {
                            y.h[q] += e;
                        } else {
                            y.u[q][unknown - 1] += e;
                        }
                        work.evaluate(&step, &y);
                        let same = |p: usize| motions[p] == work.rows[p].face.map(|f| f.motion);
                        (0..active.cells.len())
                            .map(|k| {
                                let p = active.cells[k] as usize;
                                (residual(&work, k), same(p))
                            })
                            .collect::<Vec<_>>()
                    };
                    let e = 1e-6;
                    let (up, down) = (moved(e), moved(-e));
                    for (k, near) in active.near.iter().enumerate() {
                        if !(up[k].1 && down[k].1) {
                            kinks += 3;
                            continue;
                        }
                        for (line, before) in base[k].iter().enumerate() {
                            // At rest the row is `rho u`, exact once `u` is zero.
                            let p = active.cells[k] as usize;
                            if line > 0 && work.rows[p].face[line - 1].motion == Motion::Stuck {
                                continue;
                            }
                            let slope = (up[k].0[line] - down[k].0[line]) / (2.0 * e);
                            // Skip the rare kinks: both one-sided slopes must agree.
                            let right = (up[k].0[line] - before) / e;
                            if (right - slope).abs() > 1e-3 {
                                kinks += 1;
                                continue;
                            }
                            let scale = system.rhs[k][line] / -before;
                            let entry: f64 = (0..10)
                                .filter(|&s| near[s] == c as u32)
                                .map(|s| system.blocks[k][s][3 * line + unknown])
                                .sum();
                            let entry = if *before == 0.0 {
                                continue;
                            } else {
                                entry / scale / system.col[c][unknown]
                            };
                            assert!(
                                (entry - slope).abs() < 1e-5 * (1.0 + slope.abs()),
                                "row {k} {line}, unknown {c} {unknown}: {entry} {slope}"
                            );
                            checked += 1;
                        }
                    }
                }
            }
            assert!(checked > 1000 && 20 * kinks < checked, "{checked} {kinks}");
        }
    }
}

#[test]
fn a_lake_with_islands_stays_at_rest() {
    let mut noise = Noise(3);
    let bed = noise.list(100, 0.0, 6.0);
    let h: Vec<f64> = bed.iter().map(|b| (3.0 - b).max(0.0)).collect();
    let sides = [
        Side::Wall,
        Side::Level {
            eta: 3.0,
            speed: 0.0,
        },
        Side::Wall,
        Side::Wall,
    ];
    let mut base = Base::new(setup(10, 10, 2.0, bed, 0.03, sides), h.clone(), None, None).unwrap();
    for dt in [0.1, 100.0] {
        base.advance(dt).unwrap();
    }
    assert!(base.u().iter().chain(base.v()).all(|u| u.abs() < 1e-12));
    assert!(base.h().iter().zip(&h).all(|(a, b)| (a - b).abs() < 1e-12));
}

/// Water, energy and signs over random ground, closed and open.
#[test]
fn water_and_energy_balance() {
    let mut noise = Noise(11);
    for (case, sides) in open_sides().into_iter().cycle().take(12).enumerate() {
        let bed = noise.list(64, -4.0, 4.0);
        let h = noise
            .list(64, -1.0, 2.0)
            .iter()
            .map(|h| h.max(0.0))
            .collect();
        let dt = [0.02, 0.3, 4.0, 1.0][case % 4];
        let deepest = 9.81 * 64.0 * 5.0;
        let bed = bed.iter().map(|b| b.max(0.0)).collect();
        let mut base = Base::new(setup(8, 8, 1.0, bed, 0.03, sides), h, None, None).unwrap();
        for _ in 0..5 {
            let (energy, water) = (base.energy(), base.h().iter().sum::<f64>());
            let steps = base.advance(dt).unwrap();
            let sum = |f: fn(&super::StepInfo) -> f64| steps.iter().map(f).sum::<f64>();
            let gap = base.energy() - energy + sum(|s| s.loss) - sum(|s| s.boundary_work);
            assert!(gap.abs() < 1e-12 * deepest, "case {case}: {gap}");
            let gap = base.h().iter().sum::<f64>() - water - sum(|s| s.inflow);
            assert!(gap.abs() < 1e-11 * (water + 1.0), "case {case}: {gap}");
            assert!(steps.iter().all(|s| s.loss > -1e-12 * deepest));
            assert!(base.h().iter().all(|h| *h >= 0.0));
        }
    }
}

/// Dam break over a dry sill with friction, against `proto/socle1d.py` on the same row.
#[test]
fn a_row_matches_the_one_dimensional_program() {
    let bed: Vec<f64> = (0..12).map(|i| if i == 7 { 0.1 } else { 0.0 }).collect();
    let h: Vec<f64> = (0..12).map(|i| if i < 5 { 1.0 } else { 0.0 }).collect();
    let sides = [Side::Wall, Side::Free, Side::Wall, Side::Wall];
    let mut base = Base::new(setup(12, 1, 0.5, bed, 0.03, sides), h, None, None).unwrap();
    for _ in 0..8 {
        base.advance(0.1).unwrap();
    }
    for (value, expected) in base.h().iter().zip(REFERENCE) {
        assert!((value - expected).abs() < 1e-12, "{value} {expected}");
    }
}

#[test]
fn invalid_input_is_refused() {
    let entry = Side::Discharge {
        q: -0.1,
        speed: None,
    };
    let sides = [entry, Side::Wall, Side::Wall, Side::Wall];
    assert!(
        Base::new(
            setup(2, 1, 1.0, vec![0.0; 2], 0.0, sides),
            vec![1.0; 2],
            None,
            None
        )
        .is_err()
    );
    let mut bad = setup(2, 1, 1.0, vec![0.0; 2], 0.0, [Side::Wall; 4]);
    bad.sigma = [1.0, 1.0];
    assert!(Base::new(bad, vec![1.0; 2], None, None).is_err());
}

const REFERENCE: [f64; 12] = [
    0.8434811717878625,
    0.8033759788944922,
    0.7187329708087523,
    0.5878273948319701,
    0.4991294559518151,
    0.42665496075057124,
    0.411176357826297,
    0.27501673603247107,
    0.20465360619360706,
    0.13246057020302637,
    0.06929243743520001,
    0.021223675256300797,
];

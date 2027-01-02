//! Open sides along cells of different sizes: water counted, and images of a problem.

use hydroflow_engine::base::Side;
use hydroflow_engine::divided::{Divided, Setup};

use crate::tools::{FREE, Noise, WALLS, gap, mesh};

const COUNT: usize = 7;

/// A problem whose bed and depths are given on the smallest divisions. A cell takes their mean.
struct Problem {
    levels: Vec<u32>,
    bed: Vec<f64>,
    depth: Vec<f64>,
    sides: [Side; 4],
}

/// Divisions of a starting cell.
const SPAN: usize = 4;

impl Problem {
    fn new(noise: &mut Noise, sides: [Side; 4]) -> Self {
        let mut levels = noise.levels(COUNT, COUNT);
        levels[COUNT * COUNT / 2] = 1;
        crate::tools::graded(&mut levels, COUNT);
        let places = (COUNT * SPAN).pow(2);
        Self {
            levels,
            bed: noise.some(places, 0.6, 0.0, 1.5),
            depth: noise.some(places, 0.7, 0.0, 1.5),
            sides,
        }
    }

    /// Image in which the place `(i, j)` shows what `from(size, i, j)` held.
    fn image(&self, from: fn(usize, usize, usize) -> (usize, usize), sides: [usize; 4]) -> Self {
        Self {
            levels: shown(&self.levels, COUNT, from),
            bed: shown(&self.bed, COUNT * SPAN, from),
            depth: shown(&self.depth, COUNT * SPAN, from),
            sides: sides.map(|k| self.sides[k]),
        }
    }

    /// Start from the depths given, or from a lake at this level.
    fn start(&self, lake: Option<f64>) -> Divided {
        let mesh = mesh(COUNT, COUNT, 1.0, &self.levels, false);
        let scale = SPAN >> self.levels.iter().max().unwrap();
        let mean = |values: &[f64]| -> Vec<f64> {
            (mesh.cells().iter())
                .map(|c| {
                    let ([x, y], [n, _]) = (c.corner, c.size);
                    let (x, y, n) = (x * scale, y * scale, n * scale);
                    let all = (0..n * n).map(|k| values[(y + k / n) * COUNT * SPAN + x + k % n]);
                    all.sum::<f64>() / (n * n) as f64
                })
                .collect()
        };
        let bed = mean(&self.bed);
        let h = match lake {
            Some(level) => bed.iter().map(|b| (level - b).max(0.0)).collect(),
            None => mean(&self.depth),
        };
        let setup = Setup {
            manning: vec![0.03; bed.len()],
            sides: mesh.grid().whole(self.sides),
            mesh,
            bed,
        };
        Divided::new(setup, h, None).unwrap()
    }
}

fn shown<T: Copy>(
    values: &[T],
    size: usize,
    from: fn(usize, usize, usize) -> (usize, usize),
) -> Vec<T> {
    (0..size * size)
        .map(|k| {
            let (i, j) = from(size, k % size, k / size);
            values[j * size + i]
        })
        .collect()
}

/// Depths on the smallest divisions.
fn spread(run: &Divided) -> Vec<f64> {
    let (mesh, size) = (run.mesh(), COUNT * SPAN);
    let mut depths = vec![0.0; size * size];
    for (cell, h) in mesh.cells().iter().zip(run.h()) {
        let ([x, y], [side, _]) = (mesh.centre(cell), mesh.size(cell));
        let place = |c: f64| ((c - 0.5 * side) * SPAN as f64).round() as usize;
        let n = (side * SPAN as f64).round() as usize;
        for k in 0..n * n {
            depths[(place(y) + k / n) * size + place(x) + k % n] = *h;
        }
    }
    depths
}

/// Limits of D3 for water and of D4 for images, in the trials of the base scheme.
#[test]
fn open_sides_count_their_water_and_have_images() {
    let all = [
        Side::Discharge {
            q: 0.6,
            speed: None,
            rate: 0.0,
        },
        Side::Level {
            eta: 1.4,
            speed: 0.3,
            rate: 0.0,
        },
        Side::Level {
            eta: 0.8,
            speed: 0.0,
            rate: 0.0,
        },
        Side::Free,
    ];
    let (mut water, mut images, mut lowest) = (0.0_f64, 0.0_f64, 0.0_f64);
    for case in 0..20 {
        let mut sides = all;
        sides.rotate_left(case % 4);
        let problem = Problem::new(&mut Noise(500 + case as u64), sides);
        let mirror = problem.image(|n, i, j| (n - 1 - i, j), [1, 0, 2, 3]);
        let turned = problem.image(|_, i, j| (j, i), [2, 3, 0, 1]);
        let mut runs = [&problem, &mirror, &turned].map(|p| p.start(None));
        let (start, mut entered, mut moved) = (runs[0].volume(), 0.0, 0.0);
        for _ in 0..100 {
            let info = runs[0].step(FREE).unwrap();
            lowest = lowest.min(info.lowest);
            entered += info.inflow;
            moved += info.inflow.abs();
            for run in &mut runs[1..] {
                run.step(FREE).unwrap();
            }
        }
        water = water.max((runs[0].volume() - start - entered).abs() / (start + moved));
        let depths = spread(&runs[0]);
        let size = COUNT * SPAN;
        let mirrored = shown(&spread(&runs[1]), size, |n, i, j| (n - 1 - i, j));
        let transposed = shown(&spread(&runs[2]), size, |_, i, j| (j, i));
        images = images
            .max(gap(&depths, &mirrored))
            .max(gap(&depths, &transposed));
    }
    println!("sides: water {water:.1e}, limit 1e-11; images {images:.1e} m, limit 1e-10");
    assert!(water <= 1e-11 && images <= 1e-10 && lowest >= 0.0);
}

/// A fast uniform current entering through a whole column of cells, then two sizes.
#[test]
fn an_imposed_discharge_carries_a_current_into_two_faces() {
    let speed = 2.0 * crate::tools::G.sqrt();
    let entry = Side::Discharge {
        q: speed,
        speed: Some(speed),
        rate: 0.0,
    };
    let mut worst = 0.0_f64;
    for (side, sides) in [
        (0, [entry, Side::Free, Side::Wall, Side::Wall]),
        (1, [Side::Free, entry, Side::Wall, Side::Wall]),
        (2, [Side::Wall, Side::Wall, entry, Side::Free]),
        (3, [Side::Wall, Side::Wall, Side::Free, entry]),
    ] {
        let mut levels = vec![0; 36];
        // Cells next to those of the side, on either of them.
        for k in [7, 10, 13, 16, 25, 28, 27, 26] {
            levels[k] = 1;
        }
        let mesh = mesh(6, 6, 1.0, &levels, false);
        let sign = if side % 2 == 0 { 1.0 } else { -1.0 };
        let speeds: Vec<f64> = (mesh.faces().iter())
            .map(|f| {
                if f.axis == side / 2 {
                    sign * speed
                } else {
                    0.0
                }
            })
            .collect();
        let cells = mesh.cells().len();
        let setup = Setup {
            sides: mesh.grid().whole(sides),
            mesh,
            bed: vec![0.0; cells],
            manning: vec![0.0; cells],
        };
        let mut run = Divided::new(setup, vec![1.0; cells], Some(speeds.clone())).unwrap();
        for _ in 0..200 {
            run.step(FREE).unwrap();
        }
        let moving: Vec<f64> = (run.mesh().sides().iter())
            .filter(|at| matches!(sides[at.side], Side::Discharge { .. }))
            .fold(run.speeds().to_vec(), |mut speeds, at| {
                // An imposed discharge has no speed of its own.
                speeds[at.face] = sign * speed;
                speeds
            });
        worst = worst.max(gap(&moving, &speeds));
        worst = worst.max(run.h().iter().fold(0.0, |m, h| m.max((h - 1.0).abs())));
    }
    println!("current through a discharge: {worst:.1e}, limit 1e-12");
    assert!(worst <= 1e-12);
}

/// A lake held by a level, along cells of two sizes.
#[test]
fn a_lake_beside_a_level_stays_at_rest() {
    let mut sides = WALLS;
    sides[1] = Side::Level {
        eta: 1.2,
        speed: 0.0,
        rate: 0.0,
    };
    let (mut speed, mut level) = (0.0_f64, 0.0_f64);
    for seed in 0..5 {
        let mut run = Problem::new(&mut Noise(seed), sides).start(Some(1.2));
        let h = run.h().to_vec();
        for _ in 0..100 {
            run.step(FREE).unwrap();
        }
        speed = run.speeds().iter().fold(speed, |m, u| m.max(u.abs()));
        level = level.max(gap(run.h(), &h));
    }
    println!("lake beside a level: {speed:.1e} m/s, {level:.1e} m, limit 1e-12");
    assert!(speed <= 1e-12 && level <= 1e-12);
}

/// A row between two levels, its first cell whole then divided (review of the first version).
#[test]
fn a_lake_between_two_levels_stays_at_rest_in_a_row() {
    let level = Side::Level {
        eta: 1.4,
        speed: 0.0,
        rate: 0.0,
    };
    let mut failed = false;
    for first in [0, 1] {
        for (nx, ny) in [(16, 1), (1, 16)] {
            let mut levels = vec![0; 16];
            levels[0] = first;
            let mesh = mesh(nx, ny, 1.0, &levels, false);
            let bed: Vec<f64> = (mesh.cells().iter())
                .map(|c| mesh.centre(c)[usize::from(nx == 1)] as usize)
                .map(|i| if i == 0 { 1.2 } else { 0.01 * (i % 2) as f64 })
                .collect();
            let h: Vec<f64> = bed.iter().map(|b| 1.4 - b).collect();
            let mut sides = WALLS;
            let across = 2 * usize::from(ny == 1);
            sides[across..across + 2].fill(level);
            let setup = Setup {
                manning: vec![0.0; h.len()],
                sides: mesh.grid().whole(sides),
                mesh,
                bed,
            };
            let mut run = Divided::new(setup, h.clone(), None).unwrap();
            for _ in 0..500 {
                run.step(FREE).unwrap();
            }
            let speed = run.speeds().iter().fold(0.0_f64, |m, u| m.max(u.abs()));
            let moved = gap(run.h(), &h);
            println!("lake in {nx} x {ny}, first level {first}: {speed:.1e} m/s, {moved:.1e} m");
            failed |= speed > 1e-12 || moved > 1e-12;
        }
    }
    assert!(!failed, "limit 1e-12");
}

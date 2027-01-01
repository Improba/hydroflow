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
        // The size cannot change beside an imposed discharge.
        for (k, level) in levels.iter_mut().enumerate() {
            let (i, j) = (k % COUNT, k / COUNT);
            let from = [i, COUNT - 1 - i, j, COUNT - 1 - j];
            for (side, from) in sides.iter().zip(from) {
                if matches!(side, Side::Discharge { .. }) {
                    *level = (*level).min(from.saturating_sub(1) as u32);
                }
            }
        }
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
            mesh,
            bed,
            sides: self.sides,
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
        },
        Side::Level {
            eta: 1.4,
            speed: 0.3,
        },
        Side::Level {
            eta: 0.8,
            speed: 0.0,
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

/// A lake held by a level, along cells of two sizes.
#[test]
fn a_lake_beside_a_level_stays_at_rest() {
    let mut sides = WALLS;
    sides[1] = Side::Level {
        eta: 1.2,
        speed: 0.0,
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

//! D2: water at rest stays at rest, over lakes, islands, cliffs and dry cells.

use crate::case::{Case, Edge, largest_gap, start};

/// A case from column profiles (bed, level) repeated with an even bed relief
/// below water, so that lakes stay connected and dry ridges stay dry.
fn columns(blocks: &[(usize, f64, f64)], ny: usize) -> Case {
    let nx = blocks.iter().map(|b| b.0).sum();
    let profile: Vec<(f64, f64)> = blocks
        .iter()
        .flat_map(|&(k, b, level)| std::iter::repeat_n((b, level), k))
        .collect();
    let (mut bed, mut h) = (Vec::new(), Vec::new());
    for j in 0..ny {
        for (i, &(b, level)) in profile.iter().enumerate() {
            let relief = if level - b > 0.5 {
                0.4 * ((3 * i + 5 * j) % 7) as f64 / 7.0
            } else {
                0.0
            };
            bed.push(b + relief);
            h.push((level - b - relief).max(0.0));
        }
    }
    Case::new(nx, ny, 1.0, bed, h)
}

fn lake(nx: usize, ny: usize, level: f64, bed: impl Fn(f64, f64) -> f64) -> Case {
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let x = ((k % nx) as f64 + 0.5) / nx as f64;
            let y = ((k / nx) as f64 + 0.5) / ny as f64;
            bed(x, y)
        })
        .collect();
    let h = bed.iter().map(|b| (level - b).max(0.0)).collect();
    Case::new(nx, ny, 1.0, bed, h)
}

fn cases() -> Vec<(&'static str, Case)> {
    let bumps = |x: f64, y: f64| {
        1.5 * ((3.0 * std::f64::consts::PI * x).sin() * (2.0 * std::f64::consts::PI * y).sin())
            .powi(2)
            + 0.3 * x
    };
    let ridge = |k: usize| columns(&[(5, 0.0, 1.0), (k, 2.0, 0.0), (5, 0.2, 1.7)], 6);
    let cliffs = columns(
        &[
            (4, 0.0, 3.0),
            (3, 10.0, 0.0),
            (2, 8.0, 9.0),
            (1, 12.0, 0.0),
            (4, 0.0, 0.01),
            (3, 10.0, 0.0),
        ],
        7,
    );
    let film_cliff = columns(
        &[
            (4, 10.0, 0.0),
            (4, 0.0, 5.0),
            (1, 8.0, 0.0),
            (4, 6.0, 6.001),
        ],
        5,
    );
    let mut open = lake(11, 8, 1.0, bumps);
    let level = Edge::Level {
        eta: 1.0,
        speed: 0.0,
    };
    open.sides = [level, level, level, level];
    vec![
        ("flat lake", lake(12, 9, 1.0, |_, _| 0.0)),
        ("islands", lake(20, 14, 1.0, bumps)),
        ("thin ridge", ridge(1)),
        ("wide ridge", ridge(3)),
        ("cliffs", cliffs),
        ("film at cliff edge", film_cliff),
        (
            "all dry",
            lake(8, 8, 0.0, |x, y| 10.0 * f64::from(x + y > 1.0)),
        ),
        (
            "pools",
            lake(13, 11, 1.0, |x, y| {
                2.0 * ((17.3 * x + 29.7 * y).sin()).abs()
            }),
        ),
        ("level sides", open),
    ]
}

fn rest(name: &str, case: &Case, steps: usize, dt: f64) {
    let mut watch = start(name, case);
    for _ in 0..steps {
        watch.must(name, dt);
        let still = vec![0.0; watch.state.u.len()];
        let calm = vec![0.0; watch.state.v.len()];
        let speed = largest_gap(&watch.state.u, &still).max(largest_gap(&watch.state.v, &calm));
        assert!(speed <= 1e-12, "{name} dt={dt}: velocity {speed:e}");
        let moved = largest_gap(&watch.state.h, &case.h);
        assert!(moved <= 1e-12, "{name} dt={dt}: level moved {moved:e}");
    }
}

#[test]
fn d2_rest() {
    for (name, case) in cases() {
        for dt in [0.1, 1.0, 10.0, 100.0] {
            for (manning, dx) in [(0.0, 1.0), (0.03, 0.05)] {
                let mut case = case.clone();
                case.dx = dx;
                case.manning.fill(manning);
                rest(&format!("D2 {name} n={manning}"), &case, 20, dt);
            }
        }
    }
}

/// Films below the start threshold are closed: nothing at all may move, even
/// down a steep slope or over a cliff.
#[test]
fn d2_films_below_threshold_stay() {
    let (nx, ny) = (9, 7);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            0.3 * i as f64 + 0.2 * j as f64 + if i > 4 { 10.0 } else { 0.0 }
        })
        .collect();
    for film in [9e-7, 1e-8] {
        for dt in [0.1, 100.0] {
            let h: Vec<f64> = (0..nx * ny)
                .map(|k| if k % 4 == 3 { 0.0 } else { film })
                .collect();
            let case = Case::new(nx, ny, 0.1, bed.clone(), h);
            let name = format!("D2 film {film:e} dt={dt}");
            let mut watch = start(&name, &case);
            for _ in 0..10 {
                watch.must(&name, dt);
                let flux = watch.fx.iter().chain(&watch.fy);
                let worst = flux.fold(0.0_f64, |m, f| m.max(f.abs()));
                assert!(
                    worst == 0.0,
                    "{name}: water leaves a closed cell, F={worst:e}"
                );
                let speed = watch.state.u.iter().chain(&watch.state.v);
                let speed = speed.fold(0.0_f64, |m, f| m.max(f.abs()));
                assert!(speed <= 1e-12, "{name}: velocity {speed:e}");
                assert!(watch.state.h == case.h, "{name}: depths changed");
            }
        }
    }
}

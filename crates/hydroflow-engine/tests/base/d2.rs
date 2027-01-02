//! D2: water at rest stays at rest, over lakes, islands, cliffs and dry cells.

use crate::case::{Case, Edge, FREE, largest_gap, start};

/// D2: speeds and level changes at most this.
const REST_LIMIT: f64 = 1e-12;
const STEPS: usize = 20;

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

/// Several caps on the step, up to none, with and without friction.
fn rest(wanted: &str) {
    let (_, base) = cases()
        .into_iter()
        .find(|c| c.0 == wanted)
        .expect("unknown D2 case");
    for dt_max in [0.1, 1.0, 10.0, 100.0, FREE] {
        for (manning, dx) in [(0.0, 1.0), (0.03, 0.05)] {
            let mut case = base.clone();
            case.dx = dx;
            case.manning.fill(manning);
            let name = format!("D2 {wanted} n={manning} dt_max={dt_max}");
            let mut watch = start(&name, &case);
            for _ in 0..STEPS {
                if let Err(e) = watch.step(dt_max) {
                    panic!("{name}: {e}");
                }
                let speed = watch.state.u.iter().chain(&watch.state.v);
                let speed = speed.fold(0.0_f64, |m, x| m.max(x.abs()));
                assert!(speed <= REST_LIMIT, "{name}: velocity {speed:e}");
                let moved = largest_gap(&watch.state.h, &case.h);
                assert!(moved <= REST_LIMIT, "{name}: level moved {moved:e}");
            }
        }
    }
}

#[test]
fn d2_flat_lake() {
    rest("flat lake");
}

#[test]
fn d2_islands() {
    rest("islands");
}

#[test]
fn d2_thin_ridge() {
    rest("thin ridge");
}

#[test]
fn d2_wide_ridge() {
    rest("wide ridge");
}

#[test]
fn d2_cliffs() {
    rest("cliffs");
}

#[test]
fn d2_film_at_cliff_edge() {
    rest("film at cliff edge");
}

#[test]
fn d2_all_dry() {
    rest("all dry");
}

#[test]
fn d2_pools() {
    rest("pools");
}

#[test]
fn d2_level_sides() {
    rest("level sides");
}

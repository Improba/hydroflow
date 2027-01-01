//! G11: a flood in a valley of 640 x 320 m, past an oblique dyke with a breach. The dyke alone is
//! divided, and the result is compared with cells of 2.5 m everywhere.

use std::time::Instant;

use hydroflow_engine::base::Grid;
use hydroflow_engine::divided::Mesh;

use crate::tools::{closed, graded};

const NX: usize = 64;
const NY: usize = 32;
const FINE: usize = 4;
/// A cell is reached above this depth, m.
const WET: f64 = 0.05;

/// Largest depths and arrival times of each starting cell.
struct Flood {
    highest: Vec<f64>,
    arrival: Vec<f64>,
}

/// Place of a fine cell across the dyke and along it, m.
fn from_dyke(i: usize, j: usize) -> (f64, f64) {
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    let (x, y) = (
        (i as f64 + 0.5) * 2.5 - 360.0,
        (j as f64 + 0.5) * 2.5 - 160.0,
    );
    (x * cos + y * sin, y * cos - x * sin)
}

fn around_the_dyke() -> Vec<u32> {
    let mut levels: Vec<u32> = (0..NX * NY)
        .map(|k| {
            let near = (0..FINE * FINE).any(|n| {
                let (i, j) = (k % NX * FINE + n % FINE, k / NX * FINE + n / FINE);
                from_dyke(i, j).0.abs() < 12.5
            });
            if near { 2 } else { 0 }
        })
        .collect();
    graded(&mut levels, NX);
    levels
}

fn run(name: &str, levels: &[u32]) -> Flood {
    let (nx, ny) = (NX, NY);
    let mesh = Mesh::new(Grid { nx, ny, dx: 10.0 }, levels, [false; 2]).unwrap();
    // Cells of 2.5 m inside each cell.
    let inside: Vec<Vec<[usize; 2]>> = (mesh.cells().iter())
        .map(|cell| {
            let ([x, y], [size, _]) = (mesh.centre(cell), mesh.size(cell));
            let first = [x, y].map(|c| ((c - 0.5 * size) / 2.5).round() as usize);
            let count = (size / 2.5).round() as usize;
            (0..count * count)
                .map(|k| [first[0] + k % count, first[1] + k / count])
                .collect()
        })
        .collect();
    let ground = |[i, j]: [usize; 2]| {
        let (across, along) = from_dyke(i, j);
        let dyke = across.abs() < 7.5 && along.abs() > 20.0;
        0.005 * (640.0 - (i as f64 + 0.5) * 2.5) + if dyke { 1.5 } else { 0.0 }
    };
    let bed: Vec<f64> = (inside.iter())
        .map(|all| all.iter().map(|at| ground(*at)).sum::<f64>() / all.len() as f64)
        .collect();
    let h: Vec<f64> = (mesh.cells().iter().zip(&bed))
        .map(|(cell, b)| {
            let held = mesh.centre(cell)[0] < 160.0;
            if held { (5.8 - b).max(0.0) } else { 0.0 }
        })
        .collect();
    let start = Instant::now();
    let arrived = |h: &f64| if *h > WET { 0.0 } else { f64::INFINITY };
    let (mut highest, mut arrival) = (h.clone(), h.iter().map(arrived).collect::<Vec<_>>());
    let mut flood = closed(mesh, bed, 0.03, h, None);
    let water = flood.volume();
    let (mut time, mut steps) = (0.0, 0);
    while time < 150.0 * (1.0 - 1e-13) {
        time += flood.step(150.0 - time).unwrap().dt;
        steps += 1;
        for (k, h) in flood.h().iter().enumerate() {
            highest[k] = highest[k].max(*h);
            if *h > WET && arrival[k].is_infinite() {
                arrival[k] = time;
            }
        }
    }
    let mass = flood.volume() / water - 1.0;
    println!(
        "G11 {name}: {} cells, {steps} steps, mass {mass:.1e}, {:.2} s",
        highest.len(),
        start.elapsed().as_secs_f64()
    );
    assert!(mass.abs() <= 1e-12);
    let coarse = |values: &[f64]| {
        let mut means = vec![0.0; NX * NY];
        for (value, all) in values.iter().zip(&inside) {
            for [i, j] in all {
                means[j / FINE * NX + i / FINE] += value / (FINE * FINE) as f64;
            }
        }
        means
    };
    Flood {
        highest: coarse(&highest),
        arrival: coarse(&arrival),
    }
}

#[test]
#[ignore = "long: run it with --release"]
fn g11_a_divided_dyke_serves_the_valley() {
    let zone = around_the_dyke();
    let fine = run("2.5 m everywhere", &[2; NX * NY]);
    let gaps = [
        ("10 m everywhere", vec![0; NX * NY]),
        ("divided dyke", zone.clone()),
    ]
    .map(|(name, levels)| {
        let flood = run(name, &levels);
        let outside = || (0..NX * NY).filter(|k| zone[*k] == 0);
        let depth = |k: usize| (flood.highest[k] - fine.highest[k]).abs();
        let mean = |cells: &mut dyn Iterator<Item = f64>| {
            let (sum, count) = cells.fold((0.0, 0), |(s, n), x| (s + x, n + 1));
            (sum / f64::from(count), count)
        };
        let (highest, _) = mean(&mut outside().map(depth));
        let worst = outside().map(depth).fold(0.0, f64::max);
        let late = |k: usize| (flood.arrival[k] - fine.arrival[k]).abs();
        let (arrival, reached) = mean(&mut outside().map(late).filter(|t| t.is_finite()));
        let wrong =
            outside().filter(|k| flood.arrival[*k].is_finite() != fine.arrival[*k].is_finite());
        println!(
            "G11 {name}, outside the divided zone: highest depth {:.2} mm (worst {:.0}), \
                 arrival {arrival:.2} s over {reached} cells, {} wrongly wet or dry",
            1000.0 * highest,
            1000.0 * worst,
            wrong.count()
        );
        (highest, arrival)
    });
    let (depth, arrival) = (gaps[0].0 / gaps[1].0, gaps[0].1 / gaps[1].1);
    println!("G11: depth gap divided by {depth:.2}, limit 1.5; arrival by {arrival:.2}, limit 1");
    assert!(depth >= 1.5 && arrival >= 1.0);
}

//! D4: the eight images of one terrain, and 1, 2 and 5 threads.

use crate::case::{Case, Edge, start};
use crate::d3::Random;
use crate::images::Image;

/// Rugged ground with no symmetry: a cliff, a sill, dry cells and a moving lump.
fn rugged(nx: usize, ny: usize, seed: u64) -> Case {
    let r = &mut Random(seed);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let cliff = if 3 * i > 2 * nx && 2 * j > ny {
                3.0
            } else {
                0.0
            };
            0.11 * i as f64 + 0.047 * j as f64 + cliff + r.between(0.0, 0.3)
        })
        .collect();
    let h: Vec<f64> = bed
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let lump = if k % nx < nx / 3 && k / nx < ny / 2 {
                1.0
            } else {
                0.0
            };
            lump + (0.6 - b).max(0.0)
        })
        .collect();
    let mut case = Case::new(nx, ny, 0.5, bed, h);
    case.manning
        .iter_mut()
        .for_each(|n| *n = r.between(0.0, 0.05));
    for j in 0..ny / 2 {
        for i in 1..nx / 3 {
            case.u[j * (nx + 1) + i] = r.between(-1.0, 2.0);
        }
    }
    case
}

fn images(name: &str, case: &Case, dt: f64) {
    let mut original = start(name, case);
    let mut others: Vec<_> = Image::all()
        .skip(1)
        .map(|image| (image, start(name, &image.case(case))))
        .collect();
    for step in 1..=10 {
        original.must(name, dt);
        for (image, watch) in &mut others {
            watch.must(&format!("{name} {image:?}"), dt);
            let gap = image.gap(case, &original.state, &watch.state);
            assert!(
                gap <= 1e-9,
                "{name} {image:?} step {step}: fields differ by {gap:e} (halved {} and {})",
                original.refused,
                watch.refused
            );
        }
    }
}

#[test]
fn d4_images_closed() {
    for dt in [0.05, 0.5] {
        images(&format!("D4 closed dt={dt}"), &rugged(11, 8, 7), dt);
    }
}

#[test]
fn d4_images_open() {
    let mut case = rugged(11, 8, 11);
    case.sides = [
        Edge::Discharge {
            q: 0.3,
            speed: Some(0.8),
        },
        Edge::Free,
        Edge::Level {
            eta: 1.1,
            speed: 0.2,
        },
        Edge::Wall,
    ];
    for dt in [0.05, 0.5] {
        images(&format!("D4 open dt={dt}"), &case, dt);
    }
}

fn threaded(threads: usize) -> Vec<u64> {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap();
    pool.install(|| {
        // Large enough for a parallel engine to split its work.
        let case = rugged(160, 120, 3);
        let name = format!("D4 {threads} threads");
        let mut watch = start(&name, &case);
        let mut bits = Vec::new();
        for _ in 0..5 {
            watch.must(&name, 0.1);
            bits.extend(watch.state.bits());
            bits.extend(watch.fx.iter().chain(&watch.fy).map(|f| f.to_bits()));
            bits.push(watch.base.energy().to_bits());
        }
        bits
    })
}

#[test]
fn d4_threads_bit_identical() {
    let one = threaded(1);
    for threads in [2, 5] {
        let many = threaded(threads);
        assert!(one == many, "D4: {threads} threads differ from 1 thread");
    }
}

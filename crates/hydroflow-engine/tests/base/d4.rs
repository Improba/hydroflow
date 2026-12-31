//! D4: the eight images of 100 terrains, and 1, 2 and 5 threads.

use rayon::prelude::*;

use crate::case::{Case, FREE, Watch, start};
use crate::d3::{Random, seeds, terrain};
use crate::images::Image;

/// D4: same fields under flips and transposition.
const IMAGE_LIMIT: f64 = 1e-10;
const STEPS: usize = 200;
const THREADS: [usize; 3] = [1, 2, 5];

/// Terrains of D4: even seeds closed, odd seeds with open sides.
fn case_of(seed: u64) -> Case {
    terrain(20_000 + seed, seed % 2 == 1)
}

fn images(seed: u64) -> Result<f64, String> {
    let case = case_of(seed);
    let mut original = Watch::new(&case)?;
    let mut others = Vec::new();
    for image in Image::all().skip(1) {
        others.push((image, Watch::new(&image.case(&case))?));
    }
    let mut worst = 0.0_f64;
    for step in 1..=STEPS {
        original.step(FREE)?;
        for (image, watch) in &mut others {
            watch.step(FREE).map_err(|e| format!("{image:?}: {e}"))?;
            let gap = image.gap(&case, &original.state, &watch.state);
            if gap > IMAGE_LIMIT {
                return Err(format!("{image:?} step {step}: fields differ by {gap:e}"));
            }
            worst = worst.max(gap);
        }
    }
    Ok(worst)
}

fn campaign(range: std::ops::Range<u64>) {
    let results: Vec<(u64, Result<f64, String>)> = seeds(range)
        .into_par_iter()
        .map(|seed| (seed, images(seed)))
        .collect();
    let worst = results
        .iter()
        .filter_map(|r| r.1.as_ref().ok())
        .fold(0.0_f64, |m, &g| m.max(g));
    let failed: Vec<u64> = results
        .iter()
        .filter(|r| r.1.is_err())
        .map(|r| r.0)
        .collect();
    println!(
        "D4: {} terrains, {} failed, largest gap {worst:e} in the others",
        results.len(),
        failed.len()
    );
    for (seed, result) in results.iter().filter(|r| r.1.is_err()).take(10) {
        println!("  seed {seed}: {}", result.as_ref().unwrap_err());
    }
    assert!(failed.is_empty(), "D4 failing seeds: {failed:?}");
}

#[test]
fn d4_images_0() {
    campaign(0..25);
}

#[test]
fn d4_images_1() {
    campaign(25..50);
}

#[test]
fn d4_images_2() {
    campaign(50..75);
}

#[test]
fn d4_images_3() {
    campaign(75..100);
}

/// Every bit of the fields, fluxes, energy and time steps over a run.
fn trace(case: &Case, name: &str) -> Vec<u64> {
    let mut watch = start(name, case);
    let mut bits = Vec::new();
    for step in 1..=STEPS {
        let info = watch.step(FREE).unwrap_or_else(|e| panic!("{name}: {e}"));
        bits.extend([info.dt.to_bits(), info.inflow.to_bits()]);
        bits.push(u64::from(info.redone));
        bits.push(watch.base.energy().to_bits());
        if step % 20 == 0 {
            bits.extend(watch.state.bits());
            bits.extend(watch.fx.iter().chain(&watch.fy).map(|f| f.to_bits()));
        }
    }
    bits
}

fn same_on_all_pools(run: impl Fn() -> Vec<u64> + Sync + Send) {
    let [one, two, five] = THREADS.map(|threads| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        pool.install(&run)
    });
    assert!(one == two, "D4: 2 threads differ from 1 thread");
    assert!(one == five, "D4: 5 threads differ from 1 thread");
}

#[test]
fn d4_threads_terrains() {
    same_on_all_pools(|| {
        (0..100)
            .into_par_iter()
            .map(|seed| trace(&case_of(seed), &format!("D4 threads seed {seed}")))
            .collect::<Vec<_>>()
            .concat()
    });
}

/// Rugged ground large enough for the engine to split its work: a cliff, a
/// sill, dry cells and a moving lump.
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

#[test]
fn d4_threads_large() {
    let case = rugged(160, 120, 3);
    same_on_all_pools(|| trace(&case, "D4 threads large"));
}

//! D5: circular dam break against the radial truth. The gap between axis and
//! diagonal is published; SOCLE-3 sets no limit on it.

use crate::case::{Case, start};
use crate::radial::{self, Profile};

const SIDE: f64 = 20.0;
/// D5: the mean error is divided by at least this from 0.1 m to 0.05 m cells.
/// The ratio from 0.2 m to 0.1 m is published only.
const REFINEMENT: f64 = 1.3;
/// D5: largest mean error with 0.05 m cells, in m, dry and wet outside.
const DRY_ERROR: f64 = 5.8e-3;
const WET_ERROR: f64 = 6.6e-3;

/// Depth gap between axis and diagonal, and mean depth error to the reference.
fn run(outside: f64, dx: f64, reference: &Profile) -> (f64, f64) {
    let n = (SIDE / dx).round() as usize;
    let radius = |i: usize, j: usize| {
        let at = |k: usize| (k as f64 + 0.5) * dx - SIDE / 2.0;
        at(i).hypot(at(j))
    };
    let h: Vec<f64> = (0..n * n)
        .map(|k| {
            if radius(k % n, k / n) < 2.5 {
                2.5
            } else {
                outside
            }
        })
        .collect();
    let case = Case::new(n, n, dx, vec![0.0; n * n], h);
    let name = format!("D5 outside={outside} dx={dx}");
    let mut watch = start(&name, &case);
    watch.run(&name, 0.7);
    let h = &watch.state.h;
    let half = n / 2;
    let axis: Vec<(f64, f64)> = (half..n)
        .map(|i| {
            let depth = (h[half * n + i] + h[(half - 1) * n + i]) / 2.0;
            (radius(i, half), depth)
        })
        .collect();
    let diagonal: Vec<(f64, f64)> = (half..n).map(|i| (radius(i, i), h[i * n + i])).collect();
    let at = |line: &[(f64, f64)], r: f64| {
        let k = line.partition_point(|p| p.0 < r).clamp(1, line.len() - 1);
        let ((a, ha), (b, hb)) = (line[k - 1], line[k]);
        ha + (hb - ha) * ((r - a) / (b - a)).clamp(0.0, 1.0)
    };
    let samples = 180;
    let gap = (0..samples)
        .map(|k| {
            let r = 0.3 + 0.05 * (k as f64 + 0.5);
            (at(&axis, r) - at(&diagonal, r)).abs()
        })
        .sum::<f64>()
        / f64::from(samples);
    let inner: Vec<f64> = (0..n * n)
        .filter(|k| radius(k % n, k / n) < SIDE / 2.0)
        .map(|k| (h[k] - reference.at(radius(k % n, k / n))).abs())
        .collect();
    let error = inner.iter().sum::<f64>() / inner.len() as f64;
    (gap, error)
}

fn circle(outside: f64) {
    let reference = radial::circle(outside, 0.7, 0.0025);
    let cells = [0.2, 0.1, 0.05];
    let (coarse, (middle, fine)) = rayon::join(
        || run(outside, cells[0], &reference),
        || {
            rayon::join(
                || run(outside, cells[1], &reference),
                || run(outside, cells[2], &reference),
            )
        },
    );
    for (dx, (gap, error)) in cells.iter().zip([coarse, middle, fine]) {
        println!(
            "D5 outside={outside} dx={dx}: axis-diagonal {gap:.5} m, error to radial {error:.5} m"
        );
    }
    let ratios = [coarse.1 / middle.1, middle.1 / fine.1];
    println!(
        "D5 outside={outside}: error divided by {:.3} then {:.3}",
        ratios[0], ratios[1]
    );
    assert!(
        ratios[1] >= REFINEMENT,
        "D5 outside={outside}: error divided by {} only",
        ratios[1]
    );
    let limit = if outside > 0.0 { WET_ERROR } else { DRY_ERROR };
    assert!(
        fine.1 <= limit,
        "D5 outside={outside}: error {} m above {limit} m",
        fine.1
    );
}

#[test]
fn d5_wet_circle() {
    circle(0.5);
}

#[test]
fn d5_dry_circle() {
    circle(0.0);
}

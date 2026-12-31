//! D1: the plate on a flat crest (a), a smooth bump (b) and dam breaks (c).

use crate::case::{Case, Edge, Watch, largest_gap, start};
use crate::exact::{front, hll, ritter, ritter_front, stoker};
use crate::images::TRANSPOSE;
use crate::physics::G;

/// D1a: level of the prototype over the crest, and its tolerance, in mm.
const PLATE_MM: f64 = 111.802;
const PLATE_TOLERANCE_MM: f64 = 0.01;
/// D1a: rows and axes identical.
const PLATE_SAME: f64 = 1e-9;
/// D1a "no transverse velocity"; the speed limit of D2.
const PLATE_ACROSS: f64 = 1e-12;
/// D1b: the upstream head error is divided by at least this at each refinement,
/// and is at most this many metres with 20 cells for 2 m.
const BUMP_RATIO: f64 = 3.0;
const BUMP_ERROR: f64 = 1.5e-3;
/// D1b: the steady discharge of every face against the inflow, relative.
const BUMP_DISCHARGE: f64 = 1e-5;
/// D1c: wet plateau and front to 0.5 %, dry front to 2 %; dry L1 error against HLL.
const WET_LIMIT: f64 = 0.005;
const DRY_FRONT_LIMIT: f64 = 0.02;
const HLL_RATIO: f64 = 0.3;

/// Weir sheet on a bare flat crest of ten 1 cm cells, three rows, along x and y.
#[test]
fn d1a_plate_both_axes() {
    const ROWS: usize = 3;
    let (upstream, crest, downstream) = (60, 10, 20);
    let n = upstream + crest + downstream;
    let column: Vec<f64> = (0..n)
        .map(|i| {
            if (upstream..upstream + crest).contains(&i) {
                0.2
            } else {
                0.0
            }
        })
        .collect();
    let depth: Vec<f64> = (0..n)
        .map(|i| {
            if i < upstream + crest {
                0.31 - column[i]
            } else {
                0.0
            }
        })
        .collect();
    let spread = |f: &[f64]| (0..ROWS).flat_map(|_| f.iter().copied()).collect();
    let mut case = Case::new(n, ROWS, 0.01, spread(&column), spread(&depth));
    case.sides[0] = Edge::Discharge {
        q: 0.058,
        speed: None,
    };
    case.sides[1] = Edge::Free;
    let turned = TRANSPOSE.case(&case);
    let (x, y) = rayon::join(
        || settle("D1a along x", &case),
        || settle("D1a along y", &turned),
    );
    let s = &x.state;
    for row in 1..ROWS {
        let gap = largest_gap(&s.h[..n], &s.h[row * n..(row + 1) * n]);
        let faces = n + 1;
        let gap = gap.max(largest_gap(
            &s.u[..faces],
            &s.u[row * faces..(row + 1) * faces],
        ));
        assert!(gap <= PLATE_SAME, "D1a: rows differ by {gap:e}");
    }
    let across = s.v.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    assert!(
        across <= PLATE_ACROSS,
        "D1a: transverse velocity {across:e}"
    );
    let gap = TRANSPOSE.gap(&case, s, &y.state);
    assert!(gap <= PLATE_SAME, "D1a: x and y differ by {gap:e}");
    let mm = 1000.0 * ((20..40).map(|i| s.h[i] - 0.2).sum::<f64>() / 20.0);
    println!(
        "D1a: level {mm:.4} mm (expected {PLATE_MM}), {} steps, {} redone",
        x.steps, x.redone
    );
    assert!(
        (mm - PLATE_MM).abs() <= PLATE_TOLERANCE_MM,
        "D1a: level {mm:.4} mm"
    );
}

fn settle(name: &str, case: &Case) -> Watch {
    let mut watch = start(name, case);
    watch.run(name, 20.0);
    watch
}

/// Upstream head error over the smooth bump, with `cells` cells for 2 m.
fn bump(cells: usize) -> f64 {
    let dx = 2.0 / cells as f64;
    let n = (12.0 / dx).round() as usize;
    let q: f64 = 0.5;
    let x: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * dx).collect();
    let bed: Vec<f64> = x
        .iter()
        .map(|&x| {
            if (x - 6.0).abs() < 1.0 {
                0.1 * (1.0 + (std::f64::consts::PI * (x - 6.0)).cos())
            } else {
                0.0
            }
        })
        .collect();
    let depth = x
        .iter()
        .zip(&bed)
        .map(|(&x, b)| if x < 6.0 { 0.65 - b } else { 0.0 })
        .collect();
    let mut case = Case::new(n, 1, dx, bed, depth);
    case.sides[0] = Edge::Discharge { q, speed: None };
    case.sides[1] = Edge::Free;
    let name = format!("D1b {cells} cells");
    let mut watch = start(&name, &case);
    watch.run(&name, 40.0);
    let unsteady = watch
        .fx
        .iter()
        .fold(0.0_f64, |m, f| m.max((f / q - 1.0).abs()));
    println!("{name}: discharge off by {unsteady:e}");
    assert!(
        unsteady <= BUMP_DISCHARGE,
        "{name}: discharge off by {unsteady:e}"
    );
    // Depth at x = 2.5 m, between cell centres, on the flat approach.
    let at = 2.5 / dx - 0.5;
    let (i, w) = (at.floor() as usize, at - at.floor());
    let h = (1.0 - w) * watch.state.h[i] + w * watch.state.h[i + 1];
    let critical = (q * q / G).cbrt();
    let error = h + (q / h).powi(2) / (2.0 * G) - (0.2 + 1.5 * critical);
    println!("{name}: upstream head error {:.4} mm", 1000.0 * error);
    if cells == 20 {
        assert!(error.abs() <= BUMP_ERROR, "{name}: head error {error} m");
    }
    error
}

fn bump_refines(cells: usize) {
    let (coarse, fine) = rayon::join(|| bump(cells), || bump(2 * cells));
    let ratio = coarse.abs() / fine.abs();
    println!("D1b {cells} to {}: error divided by {ratio:.3}", 2 * cells);
    assert!(ratio >= BUMP_RATIO, "D1b {cells} cells: ratio {ratio}");
}

#[test]
fn d1b_bump_10_to_20() {
    bump_refines(10);
}

#[test]
fn d1b_bump_20_to_40() {
    bump_refines(20);
}

#[test]
fn d1b_bump_40_to_80() {
    bump_refines(40);
}

/// One row, 40 m, 1 m of water left of the middle and `right` beyond.
fn dam(dx: f64, right: f64, time: f64) -> (Watch, Vec<f64>) {
    let n = (40.0 / dx).round() as usize;
    let x: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * dx - 20.0).collect();
    let depth = x
        .iter()
        .map(|&x| if x < 0.0 { 1.0 } else { right })
        .collect();
    let name = format!("D1c dam break right={right} dx={dx}");
    let case = Case::new(n, 1, dx, vec![0.0; n], depth);
    let mut watch = start(&name, &case);
    watch.run(&name, time);
    (watch, x)
}

/// Plateau within 1 m of the middle of the star region, and front at 4 s.
fn wet_dam(dx: f64) {
    let (watch, x) = dam(dx, 0.2, 4.0);
    let (h, u) = (&watch.state.h, &watch.state.u);
    let (hm, um, s) = stoker(1.0, 0.2);
    let middle = ((um - (G * hm).sqrt()) * 4.0 + s * 4.0) / 2.0;
    let (mut depth, mut speed) = (0.0_f64, 0.0_f64);
    for i in (0..x.len()).filter(|&i| (x[i] - middle).abs() < 1.0) {
        depth = depth.max((h[i] / hm - 1.0).abs());
        speed = speed.max((u[i] / um - 1.0).abs());
    }
    let found = front(&x, h, (hm + 0.2) / 2.0);
    println!(
        "D1c wet dx={dx}: plateau depth {:.3} %, velocity {:.3} %, front {found:.3}/{:.3} m",
        100.0 * depth,
        100.0 * speed,
        s * 4.0
    );
    assert!(depth <= WET_LIMIT, "D1c dx={dx}: plateau depth off {depth}");
    assert!(
        speed <= WET_LIMIT,
        "D1c dx={dx}: plateau velocity off {speed}"
    );
    assert!(
        (found / (s * 4.0) - 1.0).abs() <= WET_LIMIT,
        "D1c dx={dx}: wet front at {found}"
    );
}

#[test]
fn d1c_wet_10cm() {
    wet_dam(0.1);
}

#[test]
fn d1c_wet_5cm() {
    wet_dam(0.05);
}

#[test]
fn d1c_wet_2cm5() {
    wet_dam(0.025);
}

fn dry_dam(dx: f64) {
    let (watch, x) = dam(dx, 0.0, 3.0);
    let gap = |h: &[f64]| {
        x.iter()
            .zip(h)
            .map(|(&x, h)| (h - ritter(x, 3.0)).abs())
            .sum::<f64>()
            * dx
    };
    let (mine, witness) = (gap(&watch.state.h), gap(&hll(dx, 3.0)));
    let exact = ritter_front(3.0, 0.05);
    let found = front(&x, &watch.state.h, 0.05);
    println!(
        "D1c dry dx={dx}: L1 {mine:.4}, HLL {witness:.4}, ratio {:.4}; front at 5 cm {found:.3}/{exact:.3} m",
        mine / witness
    );
    assert!(
        mine <= HLL_RATIO * witness,
        "D1c dx={dx}: L1 {mine} above {HLL_RATIO} times HLL {witness}"
    );
    assert!(
        (found / exact - 1.0).abs() <= DRY_FRONT_LIMIT,
        "D1c dx={dx}: front at 5 cm at {found}"
    );
}

#[test]
fn d1c_dry_10cm() {
    dry_dam(0.1);
}

#[test]
fn d1c_dry_5cm() {
    dry_dam(0.05);
}

#[test]
fn d1c_dry_2cm5() {
    dry_dam(0.025);
}

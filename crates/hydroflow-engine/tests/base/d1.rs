//! D1: the 1D cases on three rows, along x then along y.

use crate::case::{Case, Edge, WALLS, Watch, largest_gap, start};
use crate::images::TRANSPOSE;
use crate::physics::G;

const ROWS: usize = 3;

/// The run along x and its transposed run along y, advanced together.
struct Pair {
    name: String,
    x: Watch,
    y: Watch,
}

impl Pair {
    fn new(name: String, column: &[f64], depth: &[f64], dx: f64, ends: [Edge; 2]) -> Pair {
        let nx = column.len();
        let spread = |f: &[f64]| (0..ROWS).flat_map(|_| f.iter().copied()).collect();
        let mut case = Case::new(nx, ROWS, dx, spread(column), spread(depth));
        case.sides = WALLS;
        case.sides[..2].copy_from_slice(&ends);
        let x = start(&name, &case);
        let y = start(&name, &TRANSPOSE.case(&case));
        Pair { name, x, y }
    }

    fn step(&mut self, dt: f64) {
        self.x.must(&format!("{} along x", self.name), dt);
        self.y.must(&format!("{} along y", self.name), dt);
        let name = &self.name;
        let (nx, s) = (self.x.case.nx, &self.x.state);
        for row in 1..ROWS {
            let gap = largest_gap(&s.h[..nx], &s.h[row * nx..(row + 1) * nx]);
            let n = nx + 1;
            let gap = gap.max(largest_gap(&s.u[..n], &s.u[row * n..(row + 1) * n]));
            assert!(gap <= 1e-12, "{name}: rows differ by {gap:e}");
        }
        let across = s.v.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        assert!(across <= 1e-12, "{name}: transverse velocity {across:e}");
        let gap = TRANSPOSE.gap(&self.x.case, s, &self.y.state);
        assert!(gap <= 1e-9, "{name}: x and y differ by {gap:e}");
    }
}

/// Weir sheet on a flat crest of ten 1 cm cells (E1 of the 1D tests).
fn plate(full: bool, dt: f64) {
    let name = format!("D1 plate full={full} dt={dt}");
    let (dx, before, crest, after) = (0.01, 100, 10, 30);
    let n = before + crest + after;
    let bed: Vec<f64> = (0..n)
        .map(|i| {
            if (before..before + crest).contains(&i) {
                0.2
            } else {
                0.0
            }
        })
        .collect();
    let depth: Vec<f64> = (0..n)
        .map(|i| {
            if full && i < before + crest {
                0.35 - bed[i]
            } else {
                0.0
            }
        })
        .collect();
    let inflow = Edge::Discharge {
        q: 0.058,
        speed: None,
    };
    let mut pair = Pair::new(name.clone(), &bed, &depth, dx, [inflow, Edge::Free]);
    let level =
        |w: &Watch| (20..60).map(|i| w.state.h[i] + w.case.bed[i]).sum::<f64>() / 40.0 - 0.2;
    let five = (5.0 / dt).round() as usize;
    let mut history = Vec::new();
    let mut end = (60.0 / dt).round() as usize;
    let variation = loop {
        pair.step(dt);
        history.push(level(&pair.x));
        if history.len() < end {
            continue;
        }
        let window = &history[history.len() - five - 1..];
        let top = window.iter().fold(f64::MIN, |m, &x| m.max(x));
        let bottom = window.iter().fold(f64::MAX, |m, &x| m.min(x));
        if top - bottom < 1e-5 || history.len() >= (150.0 / dt).round() as usize {
            break top - bottom;
        }
        end += (30.0 / dt).round() as usize;
    };
    let mm = 1000.0 * history[history.len() - 1];
    println!(
        "{name}: level {mm:.4} mm at t={} s, 5 s variation {:.2e} m",
        history.len() as f64 * dt,
        variation
    );
    assert!(variation < 1e-5, "{name}: not steady");
    assert!((mm - 103.07).abs() <= 0.05, "{name}: level {mm:.4} mm");
}

#[test]
fn d1_plate_empty_small_step() {
    plate(false, 0.005);
}

#[test]
fn d1_plate_full_small_step() {
    plate(true, 0.005);
}

#[test]
fn d1_plate_empty_large_step() {
    plate(false, 0.05);
}

#[test]
fn d1_plate_full_large_step() {
    plate(true, 0.05);
}

/// Exact wet dam break: middle depth, velocity and shock speed.
fn stoker(left: f64, right: f64) -> (f64, f64, f64) {
    let c = (G * left).sqrt();
    let shock = |h: f64| (h - right) * (G * (h + right) / (2.0 * h * right)).sqrt();
    let (mut lo, mut hi) = (right, left);
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if 2.0 * (c - (G * mid).sqrt()) > shock(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let h = (lo + hi) / 2.0;
    let u = shock(h);
    let s = h * u / (h - right);
    assert!((s * h * u - (h * u * u + G * (h * h - right * right) / 2.0)).abs() < 1e-9);
    (h, u, s)
}

/// Position of the last crossing of a depth.
fn front(x: &[f64], h: &[f64], level: f64) -> f64 {
    let i = h.iter().rposition(|&v| v > level).expect("no water");
    if i + 1 == h.len() {
        return x[i];
    }
    x[i] + (h[i] - level) / (h[i] - h[i + 1]) * (x[i + 1] - x[i])
}

fn dam(dx: f64, right: f64) -> (Pair, Vec<f64>) {
    let n = (40.0 / dx).round() as usize;
    let x: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * dx - 20.0).collect();
    let depth: Vec<f64> = x
        .iter()
        .map(|&x| if x < 0.0 { 1.0 } else { right })
        .collect();
    let name = format!("D1 dam break right={right} dx={dx}");
    let pair = Pair::new(name, &vec![0.0; n], &depth, dx, [Edge::Wall; 2]);
    (pair, x)
}

fn wet_dam(dx: f64) {
    let (mut pair, x) = dam(dx, 0.2);
    let n = x.len();
    let dt = dx / 8.0;
    let half = (2.0 / dt).round() as usize;
    for _ in 0..half {
        pair.step(dt);
    }
    let early = pair.x.state.h[..n].to_vec();
    for _ in 0..half {
        pair.step(dt);
    }
    let (h, u) = (&pair.x.state.h[..n], &pair.x.state.u[..n + 1]);
    let (hm, um, s) = stoker(1.0, 0.2);
    let tail = (um - (G * hm).sqrt()) * 4.0;
    let (lo, hi) = (
        tail + 0.25 * (s * 4.0 - tail),
        tail + 0.75 * (s * 4.0 - tail),
    );
    let window: Vec<usize> = (0..n).filter(|&i| x[i] > lo && x[i] < hi).collect();
    let worst = window
        .iter()
        .fold(0.0_f64, |m, &i| m.max((h[i] - hm).abs() / hm));
    let centre = (x[window[0]] + x[window[window.len() - 1]]) / 2.0;
    let mid = (0..n)
        .min_by(|&a, &b| (x[a] - centre).abs().total_cmp(&(x[b] - centre).abs()))
        .unwrap();
    let level = (hm + 0.2) / 2.0;
    let speed = (front(&x, h, level) - front(&x, &early, level)) / 2.0;
    let name = &pair.name;
    println!(
        "{name}: plateau gap {:.3} %, u {:.4}/{um:.4}, front {speed:.4}/{s:.4} m/s",
        100.0 * worst,
        u[mid]
    );
    assert!(worst <= 0.02, "{name}: plateau depth off by {worst}");
    assert!(
        (u[mid] / um - 1.0).abs() <= 0.02,
        "{name}: plateau velocity"
    );
    assert!((speed / s - 1.0).abs() <= 0.02, "{name}: wet front speed");
}

#[test]
fn d1_wet_dam_coarse() {
    wet_dam(0.1);
}

#[test]
fn d1_wet_dam_fine() {
    wet_dam(0.05);
}

/// Dry dam break: the table fixes no accuracy figure, only balances and
/// symmetry apply. The front at 5 cm of water is published.
#[test]
fn d1_dry_dam() {
    let (mut pair, x) = dam(0.1, 0.0);
    let dt = 0.1_f64 / 8.0;
    for _ in 0..(3.0 / dt).round() as usize {
        pair.step(dt);
    }
    let exact = 3.0 * (2.0 * G.sqrt() - 3.0 * (G * 0.05).sqrt());
    let found = front(&x, &pair.x.state.h[..x.len()], 0.05);
    println!("D1 dry dam: front at 5 cm {found:.3} m, Ritter {exact:.3} m");
}

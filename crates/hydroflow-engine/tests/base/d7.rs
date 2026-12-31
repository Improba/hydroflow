//! D7: a circular reservoir emptying over a thick annular crest, the discharge
//! per metre of crest on the grid axis against the diagonal, and both against a
//! fine radial solution.
//!
//! Dimensions, chosen and written before any result. Radii from the centre:
//! reservoir floor at z = 0 up to 2.25 m; ramp up to 2.50 m; flat crest at
//! z = 0.20 m from 2.50 to 3.00 m (width 0.50 m); ramp down to 3.40 m; apron at
//! z = -0.20 m, initially dry. Water at rest at level 0.35 m inside r < 2.50 m
//! (head 0.15 m over the crest), frictionless, compared at t = 1.5 s. Cells of
//! 0.05 and 0.025 m (10 and 20 per crest width), dt = dx / 5.
//!
//! A quarter of the circle is computed in a 4 m square: walls west and south
//! are its symmetry lines, free outflow east and north.

use crate::case::{Case, Edge, Watch, start};
use crate::physics::G;
use crate::radial::{self, Profile};

const CREST: f64 = 0.20;
const LEVEL: f64 = 0.35;
const TIME: f64 = 1.5;
const SQUARE: f64 = 4.0;
/// Radius at which discharges are compared, the middle of the crest.
const MIDDLE: f64 = 2.75;
/// Angle of each measured arc. The axis arc is the half [0, SECTOR / 2], whose
/// mirror image across the symmetry wall completes it.
const SECTOR: f64 = std::f64::consts::PI / 12.0;

fn bed(r: f64) -> f64 {
    if r < 2.25 {
        0.0
    } else if r < 2.5 {
        CREST * (r - 2.25) / 0.25
    } else if r < 3.0 {
        CREST
    } else if r < 3.4 {
        CREST - 0.4 * (r - 3.0) / 0.4
    } else {
        -0.2
    }
}

fn depth(r: f64) -> f64 {
    if r < 2.5 {
        (LEVEL - bed(r)).max(0.0)
    } else {
        0.0
    }
}

fn reference(time: f64, dr: f64) -> Profile {
    radial::solve(bed, depth, 6.0, time, dr)
}

/// Bilinear value of a face field at (x, y); face (0, 0) sits at `origin`.
fn sample(field: &[f64], columns: usize, origin: (f64, f64), dx: f64, at: (f64, f64)) -> f64 {
    let rows = field.len() / columns;
    let locate = |x: f64, x0: f64, n: usize| {
        let s = ((x - x0) / dx).clamp(0.0, (n - 1) as f64);
        let i = (s as usize).min(n - 2);
        (i, s - i as f64)
    };
    let (i, a) = locate(at.0, origin.0, columns);
    let (j, b) = locate(at.1, origin.1, rows);
    let f = |i: usize, j: usize| field[j * columns + i];
    (1.0 - b) * ((1.0 - a) * f(i, j) + a * f(i + 1, j))
        + b * ((1.0 - a) * f(i, j + 1) + a * f(i + 1, j + 1))
}

/// Mean radial discharge over an arc of the middle circle. Both face flux
/// fields are interpolated at points of the arc and projected on the radius,
/// q = Fx cos + Fy sin, so the diagonal uses both velocity components.
fn arc(watch: &Watch, from: f64, to: f64) -> f64 {
    let (nx, dx) = (watch.case.nx, watch.case.dx);
    let points = 400;
    (0..points)
        .map(|k| {
            let angle = from + (to - from) * (f64::from(k) + 0.5) / f64::from(points);
            let (sin, cos) = angle.sin_cos();
            let at = (MIDDLE * cos, MIDDLE * sin);
            let fx = sample(&watch.fx, nx + 1, (0.0, dx / 2.0), dx, at);
            let fy = sample(&watch.fy, nx, (dx / 2.0, 0.0), dx, at);
            fx * cos + fy * sin
        })
        .sum::<f64>()
        / f64::from(points)
}

/// Discharges per metre of crest on the axis and on the diagonal.
fn run(dx: f64, sigma: [f64; 2]) -> (f64, f64) {
    let n = (SQUARE / dx).round() as usize;
    let radius = |k: usize| {
        let at = |i: usize| (i as f64 + 0.5) * dx;
        at(k % n).hypot(at(k / n))
    };
    let z: Vec<f64> = (0..n * n).map(|k| bed(radius(k))).collect();
    let h: Vec<f64> = (0..n * n).map(|k| depth(radius(k))).collect();
    let mut case = Case::new(n, n, dx, z, h);
    case.sides = [Edge::Wall, Edge::Free, Edge::Wall, Edge::Free];
    case.sigma = sigma;
    let name = format!("D7 dx={dx} sigma={sigma:?}");
    let mut watch = start(&name, &case);
    let dt = dx / 5.0;
    for _ in 0..(TIME / dt).round() as usize {
        watch.must(&name, dt);
    }
    let diagonal = std::f64::consts::FRAC_PI_4;
    (
        arc(&watch, 0.0, SECTOR / 2.0),
        arc(&watch, diagonal - SECTOR / 2.0, diagonal + SECTOR / 2.0),
    )
}

/// Relative gap between axis and diagonal on the two meshes, published with the
/// errors of each against the radial solution.
fn gaps(sigma: [f64; 2], truth: f64) -> [f64; 2] {
    let (coarse, fine) = rayon::join(|| run(0.05, sigma), || run(0.025, sigma));
    [(0.05, coarse), (0.025, fine)].map(|(dx, (axis, diagonal))| {
        let gap = (axis - diagonal).abs() / axis.min(diagonal);
        println!(
            "D7 sigma={sigma:?} dx={dx}: q axis {axis:.6} ({:+.2} %), diagonal {diagonal:.6} ({:+.2} %), radial {truth:.6} m2/s, gap {:.2} %",
            100.0 * (axis / truth - 1.0),
            100.0 * (diagonal / truth - 1.0),
            100.0 * gap
        );
        assert!(axis > 0.0 && diagonal > 0.0, "D7: no flow over the crest");
        gap
    })
}

fn judge(sigma: [f64; 2]) {
    let truth = reference(TIME, 0.00125).discharge(MIDDLE);
    let [coarse, fine] = gaps(sigma, truth);
    assert!(
        fine <= 0.022,
        "D7 sigma={sigma:?}: fine gap {:.2} % above 2.2 %",
        100.0 * fine
    );
    assert!(
        fine < coarse,
        "D7 sigma={sigma:?}: gap does not decrease ({coarse} then {fine})"
    );
}

#[test]
fn d7_annular_crest() {
    judge([0.64, 1.0]);
}

/// sigma = 1 everywhere separates the effect of sigma from the staircase: the
/// same figures are published and held to the same thresholds.
#[test]
fn d7_annular_crest_sigma_one() {
    judge([-2.0, -1.0]);
}

/// The reference alone: water at rest stays at rest, it converges, and the
/// crest runs at the critical discharge of its upstream head.
#[test]
fn d7_reference_holds() {
    let rest = radial::solve(bed, |r| LEVEL - bed(r), 6.0, 0.5, 0.005);
    let moving = rest.q.iter().fold(0.0_f64, |m, q| m.max(q.abs()));
    assert!(moving < 1e-10, "reference moves water at rest: {moving:e}");

    let [a, b] = [0.0025, 0.00125].map(|dr| reference(TIME, dr).discharge(MIDDLE));
    assert!(
        (a / b - 1.0).abs() < 2e-3,
        "reference not converged: {a} {b}"
    );

    let p = reference(TIME, 0.00125);
    let froude = |r: f64| {
        let h = p.at(r);
        p.discharge(r) / h / (G * h).sqrt()
    };
    let control = (0..600)
        .map(|k| 2.5 + 0.001 * f64::from(k))
        .find(|&r| froude(r) >= 1.0);
    let Some(control) = control else {
        panic!("reference never turns critical on the crest");
    };
    let up = 2.25;
    let h = p.at(up);
    let head = h + bed(up) - CREST + (p.discharge(up) / h).powi(2) / (2.0 * G);
    let critical = (2.0_f64 / 3.0).powf(1.5) * G.sqrt() * head.powf(1.5);
    let ratio = p.discharge(control) / critical;
    println!(
        "D7 reference: radial q={b:.6} m2/s, critical at r={control:.3} m, upstream head {head:.4} m, q/q_critical={ratio:.4}"
    );
    assert!(
        (ratio - 1.0).abs() < 0.1,
        "discharge away from critical: {ratio}"
    );
}

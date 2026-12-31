//! Exact dam break solutions of Stoker and Ritter, and the first-order HLL
//! witness of the 1D prototype on the same grid.

use crate::physics::G;

/// Exact wet dam break: middle depth, velocity and shock speed.
pub fn stoker(left: f64, right: f64) -> (f64, f64, f64) {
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

/// Exact depth of the dry dam break of 1 m of water released at x = 0.
pub fn ritter(x: f64, t: f64) -> f64 {
    let c0 = G.sqrt();
    let speed = (x / t).clamp(-c0, 2.0 * c0);
    (2.0 * c0 - speed).powi(2) / (9.0 * G)
}

/// Exact position of a given depth in the Ritter fan.
pub fn ritter_front(t: f64, depth: f64) -> f64 {
    t * (2.0 * G.sqrt() - 3.0 * (G * depth).sqrt())
}

/// Position of the last crossing of a depth.
pub fn front(x: &[f64], h: &[f64], level: f64) -> f64 {
    let i = h.iter().rposition(|&v| v > level).expect("no water");
    if i + 1 == h.len() {
        return x[i];
    }
    x[i] + (h[i] - level) / (h[i] - h[i + 1]) * (x[i + 1] - x[i])
}

/// First-order HLL, CFL 0.45, 1 m of water left of the middle of 40 m and dry
/// ground right of it. The two end cells keep their state.
pub fn hll(dx: f64, time: f64) -> Vec<f64> {
    let n = (40.0 / dx).round() as usize;
    let mut h: Vec<f64> = (0..n)
        .map(|i| f64::from((i as f64 + 0.5) * dx < 20.0))
        .collect();
    let mut q = vec![0.0; n];
    let mut t = 0.0;
    while t < time - 1e-12 {
        let u: Vec<f64> = (0..n)
            .map(|i| if h[i] > 1e-12 { q[i] / h[i] } else { 0.0 })
            .collect();
        let fastest = (0..n).fold(0.0_f64, |m, i| m.max(u[i].abs() + (G * h[i]).sqrt()));
        let dt = (0.45 * dx / fastest).min(time - t);
        let flux: Vec<(f64, f64)> = (0..n - 1)
            .map(|i| {
                let (hl, hr, ul, ur) = (h[i], h[i + 1], u[i], u[i + 1]);
                let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
                let sl = if hl > 0.0 {
                    (ul - cl).min(ur - cr)
                } else {
                    ur - 2.0 * cr
                };
                let sr = if hr > 0.0 {
                    (ul + cl).max(ur + cr)
                } else {
                    ul + 2.0 * cl
                };
                let (sl, sr) = (sl.min(0.0), sr.max(0.0));
                let d = if sr - sl > 0.0 { sr - sl } else { 1.0 };
                let (a, b) = (hl * ul, hr * ur);
                let mass = (sr * a - sl * b + sl * sr * (hr - hl)) / d;
                let (pl, pr) = (a * ul + G * hl * hl / 2.0, b * ur + G * hr * hr / 2.0);
                (mass, (sr * pl - sl * pr + sl * sr * (b - a)) / d)
            })
            .collect();
        for i in 1..n - 1 {
            h[i] = (h[i] - dt / dx * (flux[i].0 - flux[i - 1].0)).max(0.0);
            q[i] -= dt / dx * (flux[i].1 - flux[i - 1].1);
        }
        t += dt;
    }
    h
}

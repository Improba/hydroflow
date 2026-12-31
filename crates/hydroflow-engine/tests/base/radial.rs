//! Fine radial reference: MUSCL, HLL and two-stage Runge-Kutta finite volumes
//! with the geometric source terms -hu/r and -hu^2/r. Independent of the engine.

use crate::physics::G;

pub struct Profile {
    pub dr: f64,
    pub h: Vec<f64>,
}

impl Profile {
    pub fn at(&self, r: f64) -> f64 {
        let s = (r / self.dr - 0.5).max(0.0);
        let i = (s as usize).min(self.h.len() - 2);
        let w = (s - i as f64).min(1.0);
        (1.0 - w) * self.h[i] + w * self.h[i + 1]
    }

    pub fn volume(&self) -> f64 {
        let ring = |(i, h): (usize, &f64)| h * (i as f64 + 0.5) * self.dr;
        std::f64::consts::TAU * self.dr * self.h.iter().enumerate().map(ring).sum::<f64>()
    }
}

fn velocity(h: f64, q: f64) -> f64 {
    if h > 1e-8 { q / h } else { 0.0 }
}

fn minmod(a: f64, b: f64) -> f64 {
    if a * b <= 0.0 {
        0.0
    } else if a.abs() < b.abs() {
        a
    } else {
        b
    }
}

fn hll((hl, ul): (f64, f64), (hr, ur): (f64, f64)) -> (f64, f64) {
    if hl <= 0.0 && hr <= 0.0 {
        return (0.0, 0.0);
    }
    let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
    let (sl, sr) = if hl <= 0.0 {
        (ur - 2.0 * cr, ur + cr)
    } else if hr <= 0.0 {
        (ul - cl, ul + 2.0 * cl)
    } else {
        ((ul - cl).min(ur - cr), (ul + cl).max(ur + cr))
    };
    let flux = |h: f64, u: f64| (h * u, h * u * u + G * h * h / 2.0);
    let (fl, fr) = (flux(hl, ul), flux(hr, ur));
    if sl >= 0.0 {
        return fl;
    }
    if sr <= 0.0 {
        return fr;
    }
    let mix = |a: f64, b: f64, x: f64, y: f64| (sr * a - sl * b + sl * sr * (y - x)) / (sr - sl);
    (mix(fl.0, fr.0, hl, hr), mix(fl.1, fr.1, hl * ul, hr * ur))
}

fn rate(h: &[f64], q: &[f64], dr: f64) -> (Vec<f64>, Vec<f64>) {
    let n = h.len();
    // Two ghosts each side: mirror at the centre, extrapolation outside.
    let state = |i: isize| {
        let k = if i < 0 {
            (-i - 1) as usize
        } else {
            (i as usize).min(n - 1)
        };
        let u = velocity(h[k], q[k]);
        (h[k], if i < 0 { -u } else { u })
    };
    let side = |i: isize, towards: f64| {
        let (a, b, c) = (state(i - 1), state(i), state(i + 1));
        let dh = minmod(b.0 - a.0, c.0 - b.0);
        let du = minmod(b.1 - a.1, c.1 - b.1);
        (
            (b.0 + towards * dh / 2.0).max(0.0),
            b.1 + towards * du / 2.0,
        )
    };
    let flux: Vec<(f64, f64)> = (0..=n as isize)
        .map(|f| hll(side(f - 1, 1.0), side(f, -1.0)))
        .collect();
    let mut out = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let r = (i as f64 + 0.5) * dr;
        let u = velocity(h[i], q[i]);
        out.0[i] = -(flux[i + 1].0 - flux[i].0) / dr - q[i] / r;
        out.1[i] = -(flux[i + 1].1 - flux[i].1) / dr - q[i] * u / r;
    }
    out
}

/// Circular dam break: depth inside below the radius, outside beyond.
pub fn solve(inside: f64, outside: f64, radius: f64, time: f64, dr: f64) -> Profile {
    let n = (12.0 / dr).round() as usize;
    let mut h: Vec<f64> = (0..n)
        .map(|i| {
            if (i as f64 + 0.5) * dr < radius {
                inside
            } else {
                outside
            }
        })
        .collect();
    let mut q = vec![0.0; n];
    let mut t = 0.0;
    while t < time - 1e-12 {
        let fastest = h.iter().zip(&q).fold(1.0_f64, |m, (&h, &q)| {
            m.max(velocity(h, q).abs() + (G * h).sqrt())
        });
        let dt = (0.3 * dr / fastest).min(time - t);
        let (dh, dq) = rate(&h, &q, dr);
        let h1: Vec<f64> = h
            .iter()
            .zip(&dh)
            .map(|(h, d)| (h + dt * d).max(0.0))
            .collect();
        let q1: Vec<f64> = q.iter().zip(&dq).map(|(q, d)| q + dt * d).collect();
        let (dh, dq) = rate(&h1, &q1, dr);
        for i in 0..n {
            h[i] = ((h[i] + h1[i] + dt * dh[i]) / 2.0).max(0.0);
            q[i] = if h[i] > 1e-8 {
                (q[i] + q1[i] + dt * dq[i]) / 2.0
            } else {
                0.0
            };
        }
        t += dt;
    }
    Profile { dr, h }
}

/// The reference must converge and keep its volume before it judges anyone.
#[test]
fn d5_reference_converges() {
    for outside in [0.5, 0.0] {
        let [a, b, c] = [0.01, 0.005, 0.0025].map(|dr| solve(2.5, outside, 2.5, 0.7, dr));
        let gap = |x: &Profile, y: &Profile| {
            (0..1000)
                .map(|k| (x.at(k as f64 * 0.01) - y.at(k as f64 * 0.01)).abs() * 0.01)
                .sum::<f64>()
        };
        let (coarse, fine) = (gap(&a, &b), gap(&b, &c));
        let initial = solve(2.5, outside, 2.5, 0.0, 0.0025).volume();
        let drift = c.volume() / initial - 1.0;
        println!(
            "D5 reference outside={outside}: L1 {coarse:.2e} then {fine:.2e} m2, volume {drift:.1e}"
        );
        assert!(fine < coarse && fine < 5e-3, "reference not converged");
        assert!(drift.abs() < 2e-3, "reference loses volume");
    }
}

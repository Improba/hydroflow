//! Runs of the layered model, one horizontal dimension.
//!
//! unified CASE layers:<map> OUT
//!   map   level, then level@x from distance x on: `2`, `1,2@11`, `1,2@11,1@36`
//!   CASE  disp:<kH>          standing wave between walls, amplitude 1e-3 in 10 m
//!         bar                pulse over the bar of main.rs, closed ends
//!         rest               still water over the flume bar, closed ends
//!         flume:<H>          Dingemans case A
//!         soliton:<H/h>      solitary wave in 10 m, to check its nonlinear speed
//!         flat:<H>:<T>       periodic waves in the same flume without a bar
//! In the flume, x is measured from the paddle side frame of flume.rs.
//! BOUND=1 adds the second-order bound harmonic of Stokes waves to the forcing.
//! Without it the incident wave is linear, as in flume.rs. BOUND=2 also adds the
//! mean return flow of a closed flume, -g a^2 / (2 c h). It is a diagnostic only.
//! INERTIA=<g> multiplies the vertical inertia, 1 by default. 1.018 keeps two layers within
//! 0.43 % of the Airy frequency up to k h = 4.
//! LIMITER=off replaces limited slopes by centred ones, as a diagnostic.
//! Limits are listed in check_layers.py.
use crate::flume::{Flume, dingemans};
use crate::layers::{Col, Layers, MAX};
use crate::{G, smooth};
use std::f64::consts::{PI, TAU};
use std::{env, fs, io::Write, time::Instant};

/// Square of the frequency times h/g, for L layers at x = k h. The pressure
/// recurrence of the box scheme has ratio (1 + x/2L)/(1 - x/2L) per layer, hence
/// x tanh(2 L atanh(x / 2L)). This form also holds beyond x = 2L.
pub fn dispersion(layers: usize, x: f64, inertia: f64) -> f64 {
    if layers == 0 {
        return x * x;
    }
    let s = 0.5 * x * inertia.sqrt() / layers as f64;
    let (a, b) = (
        (1.0 + s).powi(2 * layers as i32),
        (1.0 - s).powi(2 * layers as i32),
    );
    x * (a - b) / (a + b) / inertia.sqrt()
}

/// Incident wave as the L-layer model itself propagates it on a flat bed.
struct Wave {
    k: f64,
    omega: f64,
    amp: f64,
    /// Layer velocities per unit amplitude, in phase (u) and quadrature (w).
    u: Col,
    w: Col,
    /// Second harmonic: level, layer u, layer w. Zero when not requested.
    second: (f64, Col, Col),
    back: f64,
}

impl Wave {
    fn new(f: &Flume, level: usize, bound: usize, inertia: f64) -> Self {
        // Level 0 keeps the one-layer wave, as the runs of flume.rs do.
        let (m, h, omega) = (level.max(1), f.depth, TAU / f.period);
        let goal = omega * omega * h / G;
        let (mut lo, mut hi) = (0.0, 2.0 * m as f64);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if dispersion(m, mid, inertia) < goal {
                lo = mid
            } else {
                hi = mid
            }
        }
        let (k, d) = (lo / h, h / m as f64);
        let s = 0.5 * k * d * inertia.sqrt();
        let ratio = (1.0 + s) / (1.0 - s);
        // Total pressure at the interfaces is proportional to cosh, g at the top.
        let c = |j: usize| 0.5 * (ratio.powi(j as i32) + ratio.powi(-(j as i32)));
        let (mut u, mut w, mut last) = ([0.0; MAX], [0.0; MAX], [0.0; 2]);
        for l in 0..m {
            u[l] = G * k / omega * 0.5 * (c(l) + c(l + 1)) / c(m);
            w[l] = last[1] + 0.5 * d * k * (u[l] + last[0]);
            last = [u[l], w[l]];
        }
        let amp = 0.5 * f.height;
        let mut second = (0.0, [0.0; MAX], [0.0; MAX]);
        if bound > 0 {
            second = stokes(k, omega, h, m, amp);
        }
        let back = if bound > 1 {
            -G * amp * amp * k / (2.0 * omega * h)
        } else {
            0.0
        };
        Wave {
            k,
            omega,
            amp,
            u,
            w,
            second,
            back,
        }
    }
    fn at(&self, x: f64, t: f64) -> (f64, Col, Col) {
        let r = (t * self.omega / (3.0 * TAU)).min(1.0);
        let r = r * r * (3.0 - 2.0 * r);
        let phase = self.k * x - self.omega * t;
        let (a, (s, c)) = (self.amp * r, phase.sin_cos());
        let (r2, (s2, c2)) = (r * r, (2.0 * phase).sin_cos());
        let (e2, u2, w2) = &self.second;
        (
            a * c + r2 * e2 * c2,
            std::array::from_fn(|l| a * self.u[l] * c + r2 * (u2[l] * c2 + self.back)),
            std::array::from_fn(|l| a * self.w[l] * s + r2 * w2[l] * s2),
        )
    }
}

/// Bound second harmonic of a Stokes wave, averaged over moving sigma layers.
fn stokes(k: f64, omega: f64, h: f64, m: usize, a: f64) -> (f64, Col, Col) {
    let (q, d) = (k * h, h / m as f64);
    let (sh, ch) = (q.sinh(), q.cosh());
    let eta = a * a * k * ch * (2.0 + (2.0 * q).cosh()) / (4.0 * sh.powi(3));
    let big = 0.75 * a * a * omega * k / sh.powi(4);
    let one = a * omega / sh;
    let (mut u, mut w) = ([0.0; MAX], [0.0; MAX]);
    for l in 0..m {
        let (z0, z1) = (l as f64 * d, (l + 1) as f64 * d);
        let mean = |f: &dyn Fn(f64) -> f64| (f(z1) - f(z0)) / d;
        // Layers move with the surface: add (a z / h) d/dz of the first order.
        let drift = 0.5 * a / h * one;
        u[l] = big * mean(&|z| (2.0 * k * z).sinh() / (2.0 * k))
            + drift * mean(&|z| z * (k * z).cosh() - (k * z).sinh() / k);
        w[l] = big * mean(&|z| (2.0 * k * z).cosh() / (2.0 * k))
            + drift * mean(&|z| z * (k * z).sinh() - (k * z).cosh() / k);
    }
    (eta, u, w)
}

fn force(f: &Flume, wave: &Wave, s: &mut Layers, t: f64, dt: f64) {
    let zone = TAU / wave.k;
    for c in 0..s.n {
        let x = (c as f64 + 0.5) * s.dx;
        let left = f.ends.1 - f.ends.0 - x;
        let (d, target) = if x < zone {
            (1.0 - x / zone, wave.at(x, t))
        } else if left < 1.5 * zone {
            (1.0 - left / (1.5 * zone), (0.0, [0.0; MAX], [0.0; MAX]))
        } else {
            continue;
        };
        let keep = (-8.0 * d.powi(3) * dt / f.period * 4.0).exp();
        s.relax(c, keep, target.0, &target.1, &target.2);
    }
}

pub fn run(case: &str, map: &str, out: &str) {
    let steps_of: Vec<(usize, f64)> = map
        .split(',')
        .map(|p| {
            let (l, x) = p.split_once('@').unwrap_or((p, "-1e9"));
            (l.parse().unwrap(), x.parse().unwrap())
        })
        .collect();
    let level = |x: f64| steps_of.iter().rev().find(|s| x >= s.1).unwrap().0;
    let grid = |d: f64| env::var("DX").ok().map_or(d, |v| v.parse().unwrap());
    let part: Vec<&str> = case.split(':').collect();
    let num = |i: usize| part[i].parse::<f64>().unwrap();
    let inertia = env::var("INERTIA").ok().map_or(1.0, |v| v.parse().unwrap());
    let mut flume = None;
    let (mut s, end, cfl, probes): (Layers, f64, f64, Vec<f64>) = match part[0] {
        "disp" => {
            let (k, n) = (num(1) / 10.0, (128.0 / grid(1.0)) as usize);
            let s = Layers::new(
                n,
                PI / k / n as f64,
                level,
                |_| -10.0,
                |x| (1e-3 * (k * x).cos(), 0.0),
            );
            (s, 6.0 * TAU / (k * (G * 10.0).sqrt()), 0.0, vec![0.01])
        }
        "soliton" => {
            let (e, dx) = (num(1), grid(1.0));
            let c = (G * 10.0 * (1.0 + e)).sqrt();
            let k = (0.75 * e / (1.0 + e)).sqrt() / 10.0;
            let wave = |x: f64| {
                let eta = 10.0 * e / (k * (x - 300.0)).cosh().powi(2);
                (eta, c * eta / (10.0 + eta))
            };
            let s = Layers::new((3000.0 / dx) as usize, dx, level, |_| -10.0, wave);
            (s, 240.0, 0.0, vec![1000.0, 1400.0, 1800.0, 2200.0, 2600.0])
        }
        "bar" => {
            let bed = |x| -10.0 + 7.5 * (smooth(x, 1400.0, 1500.0) - smooth(x, 1600.0, 1700.0));
            let wave = |x: f64| {
                let e = 0.8 * (-((x - 500.0) / 120.0).powi(2) / 2.0).exp();
                (e, 2.0 * ((G * (10.0 + e)).sqrt() - (G * 10.0).sqrt()))
            };
            let dx = grid(1.0);
            let s = Layers::new((3000.0 / dx) as usize, dx, level, bed, wave);
            (s, 210.0, 0.0, vec![1100.0, 1550.0, 1750.0, 1900.0, 2400.0])
        }
        kind => {
            let mut f = dingemans(if kind == "rest" { 0.0 } else { num(1) });
            if kind == "flat" {
                f.period = num(2);
                f.bed = &[(0.0, 0.0), (1.0, 0.0)];
            }
            let dx = grid(0.05);
            let n = ((f.ends.1 - f.ends.0) / dx).round() as usize;
            let x0 = f.ends.0;
            let s = Layers::new(
                n,
                dx,
                |x| level(x + x0),
                |x| f.bed_at(x + x0) - f.depth,
                |_| (0.0, 0.0),
            );
            let probes = f.gauges.iter().map(|x| x - x0).collect();
            if kind != "rest" {
                let wave = Wave::new(
                    &f,
                    level(x0),
                    env::var("BOUND").ok().map_or(0, |v| v.parse().unwrap()),
                    inertia,
                );
                flume = Some((f, wave));
            }
            (s, 100.0, 0.3 * dx / (G * 0.8f64).sqrt(), probes)
        }
    };
    s.inertia = inertia;
    s.limit = env::var("LIMITER").as_deref() != Ok("off");
    let dt = if cfl > 0.0 {
        cfl
    } else {
        0.35 * s.dx / ((G * 11.0).sqrt() + 1.0)
    };
    let steps = (end / dt).ceil() as usize;
    let dt = end / steps as f64;
    let (v0, t0) = (s.volume(), Instant::now());
    let mut o = std::io::BufWriter::new(fs::File::create(format!("{out}.csv")).unwrap());
    for n in 0..=steps {
        write!(o, "{}", n as f64 * dt).unwrap();
        for &x in &probes {
            write!(o, ",{:.9e}", s.eta_at(x)).unwrap();
        }
        writeln!(o).unwrap();
        if n < steps {
            s.step(dt);
            if let Some((f, wave)) = &flume {
                force(f, wave, &mut s, (n + 1) as f64 * dt, dt);
            }
        }
    }
    let share = |l: usize| s.level.iter().filter(|&&v| v == l).count() as f64 / s.n as f64;
    println!(
        "{case} layers:{map} cells={} steps={steps} time_s={:.3} level0={:.3} level1={:.3} volume_drift={:.2e} max_speed={:.3e}",
        s.n,
        t0.elapsed().as_secs_f64(),
        share(0),
        share(1),
        (s.volume() - v0) / v0,
        s.max_speed()
    );
}

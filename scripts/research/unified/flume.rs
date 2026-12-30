//! Regular waves over a submerged bar in a laboratory flume.
//! Waves enter through a relaxation zone and leave through another one.
use crate::G;
use crate::water::{Level, Opt, Sim};
use std::f64::consts::TAU;

/// Bed profile as (x, elevation) points, in metres from the toe of the bar.
pub struct Flume {
    pub depth: f64,
    pub height: f64,
    pub period: f64,
    pub bed: &'static [(f64, f64)],
    pub gauges: &'static [f64],
    pub ends: (f64, f64),
}

/// Dingemans (1994), case A, as measured at Delft. Non-breaking.
/// The height is the first harmonic measured at the first gauge, see check_flume.py.
pub fn dingemans(height: f64) -> Flume {
    Flume {
        depth: 0.8,
        height,
        period: 2.857,
        bed: &[(11.01, 0.0), (23.04, 0.6), (27.04, 0.6), (33.07, 0.0)],
        gauges: &[3.04, 9.44, 20.04, 26.04, 30.44, 37.04],
        ends: (-10.0, 60.0),
    }
}

impl Flume {
    pub fn bed_at(&self, x: f64) -> f64 {
        let p = self.bed;
        if x <= p[0].0 {
            return p[0].1;
        }
        for w in p.windows(2) {
            if x <= w[1].0 {
                return w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0);
            }
        }
        p[p.len() - 1].1
    }
    /// Wavenumber that the enriched model gives to the forcing period.
    pub fn wavenumber(&self) -> f64 {
        let (w, h) = (TAU / self.period, self.depth);
        (w * w / (G * h - w * w * h * h / 4.0)).sqrt()
    }
    pub fn sim(&self, dx: f64, level: Level, opt: Opt) -> Sim {
        let n = ((self.ends.1 - self.ends.0) / dx).round() as usize;
        let mut s = Sim::new(n, 1, dx, level, opt);
        s.margin = 3.0 * self.depth;
        s.fill(
            |x, _| self.bed_at(x + self.ends.0) - self.depth,
            |_, _| (0.0, 0.0),
        );
        s
    }
    /// Target level, horizontal and mean vertical velocity of the incident wave.
    fn incident(&self, x: f64, t: f64) -> [f64; 3] {
        let (w, k) = (TAU / self.period, self.wavenumber());
        let ramp = (t / (3.0 * self.period)).min(1.0);
        let a = 0.5 * self.height * ramp * ramp * (3.0 - 2.0 * ramp);
        let phase = k * (x - self.ends.0) - w * t;
        let u = a * w / (k * self.depth);
        [
            a * phase.cos(),
            u * phase.cos(),
            0.5 * self.depth * k * u * phase.sin(),
        ]
    }
    /// Blend towards the incident wave upstream and still water downstream.
    pub fn force(&self, s: &mut Sim, t: f64, dt: f64) {
        let zone = TAU / self.wavenumber();
        for c in 0..s.nx {
            let x = self.ends.0 + (c as f64 + 0.5) * s.dx;
            let (d, target) = if x - self.ends.0 < zone {
                (1.0 - (x - self.ends.0) / zone, self.incident(x, t))
            } else if self.ends.1 - x < 1.5 * zone {
                (1.0 - (self.ends.1 - x) / (1.5 * zone), [0.0; 3])
            } else {
                continue;
            };
            let keep = (-8.0 * d.powi(3) * dt / self.period * 4.0).exp();
            s.relax(c, keep, target);
        }
    }
}

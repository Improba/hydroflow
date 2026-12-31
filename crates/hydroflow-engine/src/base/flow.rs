//! Fluxes, momentum transport and pressure slopes of the reference equations.

use super::{
    Side,
    frame::{Active, Frame, G, Kind},
};

/// Unknowns on the padded grid.
#[derive(Clone)]
pub(super) struct State {
    pub h: Vec<f64>,
    pub u: Vec<[f64; 2]>,
}

/// Everything that stays fixed while one step is solved.
pub(super) struct Step<'a> {
    pub frame: &'a Frame,
    pub active: &'a Active,
    pub open: &'a [bool],
    pub old: &'a State,
    pub dt: f64,
    pub lam: f64,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Flux {
    pub f: f64,
    /// Passage thickness `a`.
    pub a: f64,
}

/// Momentum transport `T` through a cell and its derivatives with respect to the fluxes and
/// velocities of its low (`m`) and high (`p`) faces and to three aligned depths.
#[derive(Clone, Copy, Default)]
pub(super) struct Transport {
    pub t: f64,
    pub g: f64,
    pub fm: f64,
    pub fp: f64,
    pub um: f64,
    pub up: f64,
    pub hl: f64,
    pub hk: f64,
    pub hr: f64,
}

impl Transport {
    /// Derivative with respect to the mean flux of the two faces.
    fn by_mean_flux(&mut self, slope: f64) {
        (self.fm, self.fp) = (0.5 * slope, 0.5 * slope);
    }
}

/// `a = min(theta, upstream depth)` and its derivatives with respect to both depths.
pub(super) fn passage(kind: Kind, forward: bool, hl: f64, hr: f64) -> (f64, f64, f64) {
    if let Kind::Free(high) = kind {
        return if forward == high {
            (hl + hr, 1.0, 1.0)
        } else {
            (0.0, 0.0, 0.0)
        };
    }
    match forward {
        true if hr > hl => (hl, 1.0, 0.0),
        false if hl > hr => (hr, 0.0, 1.0),
        _ => (0.5 * (hl + hr), 0.5, 0.5),
    }
}

/// Speed of the water entering through an imposed discharge, and its depth derivative.
pub(super) fn entry_speed(q: f64, speed: Option<f64>, h: f64) -> (f64, f64) {
    let critical = (G * q).cbrt();
    match speed {
        Some(speed) => (speed, 0.0),
        None if h > 0.0 && q / h < critical => (q / h, -q / (h * h)),
        None => (critical, 0.0),
    }
}

/// Upwind transverse transport between two aligned velocities, with its flux derivative.
pub(super) fn upwind(g: f64, low: f64, high: f64) -> (f64, f64) {
    if g > 0.0 {
        (g * low, low)
    } else if g < 0.0 {
        (g * high, high)
    } else {
        (0.0, 0.5 * (low + high))
    }
}

impl Step<'_> {
    /// Side reached by the low or high face of cell `p` in direction `d`, if any.
    fn side_of(&self, p: usize, d: usize, high: bool) -> Option<&Side> {
        let (at, last) = if d == 0 {
            (p % self.frame.w, self.frame.nx)
        } else {
            (p / self.frame.w, self.frame.ny)
        };
        (at == if high { last } else { 1 }).then(|| &self.frame.sides[2 * d + usize::from(high)])
    }

    /// A face may move when it carries (B) and touches an open cell.
    pub fn awake(&self, p: usize, d: usize) -> bool {
        self.frame.kind[p][d].moves() && (self.open[p] || self.open[p + self.frame.stride(d)])
    }

    pub fn flux(&self, x: &State, p: usize, d: usize) -> Flux {
        let s = self.frame.stride(d);
        let kind = self.frame.kind[p][d];
        if !kind.moves() {
            let f = match (kind, &self.frame.sides[2 * d + usize::from(kind.high())]) {
                (Kind::Inlet(high), Side::Discharge { q, .. }) => {
                    if high {
                        -*q
                    } else {
                        *q
                    }
                }
                _ => 0.0,
            };
            return Flux { f, a: 0.0 };
        }
        let u = x.u[p][d];
        let a = passage(kind, u > 0.0, x.h[p], x.h[p + s]).0;
        Flux { f: a * u, a }
    }

    pub fn transport(&self, x: &State, flux: &[[Flux; 2]], p: usize, d: usize) -> Transport {
        let s = self.frame.stride(d);
        if !self.frame.inside(p) {
            return self.outside_transport(x, flux, p, d);
        }
        let (um, up) = (x.u[p - s][d], x.u[p][d]);
        let g = 0.5 * (flux[p - s][d].f + flux[p][d].f);
        let mut out = Transport {
            g,
            ..Default::default()
        };
        let discharge = |high| match self.side_of(p, d, high) {
            Some(&Side::Discharge { q, speed }) => Some((q, speed)),
            _ => None,
        };
        let (low, high) = (discharge(false), discharge(true));
        if let Some((q, speed)) = if g > 0.0 { low } else { high }.filter(|_| g != 0.0) {
            // Entering water: T = |G| u_in sqrt(min(1, q / |G|)).
            let (speed, slope) = entry_speed(q, speed, x.h[p]);
            let (size, sign) = (g.abs(), g.signum());
            let (mass, dmass) = if size <= q {
                (size, 1.0)
            } else {
                ((q * size).sqrt(), 0.5 * (q / size).sqrt())
            };
            out.by_mean_flux(sign * speed * dmass);
            (out.t, out.hk) = (mass * speed, mass * slope);
            return out;
        }
        if low.is_some() || high.is_some() {
            // Water running back towards the discharge keeps the velocity it arrives with.
            if low.is_some() {
                (out.t, out.up) = (g * up, g);
                out.by_mean_flux(up);
            } else {
                (out.t, out.um) = (g * um, g);
                out.by_mean_flux(um);
            }
            return out;
        }
        let (tm, tp) = (0.5 * (x.h[p - s] + x.h[p]), 0.5 * (x.h[p] + x.h[p + s]));
        let (theta, rise) = (tm.min(tp), (up - um).max(0.0));
        let froude = if theta > 0.0 {
            (um * um).max(up * up) / (G * theta)
        } else {
            f64::INFINITY
        };
        // `sigma` ramps from 0 to 1 between two squared Froude numbers.
        let [from, to] = self.frame.sigma;
        let width = to - from;
        let sigma = ((froude - from) / width).clamp(0.0, 1.0);
        let carried = if g > 0.0 {
            um + 0.5 * (1.0 - sigma) * rise
        } else {
            up - 0.5 * (1.0 - sigma) * rise
        };
        out.t = g * carried;
        out.by_mean_flux(if g == 0.0 { 0.5 * (um + up) } else { carried });
        let half = 0.5 * g.abs();
        let share = if up < um { 1.0 } else { sigma };
        (out.um, out.up) = (0.5 * g + half * share, 0.5 * g - half * share);
        if sigma > 0.0 && sigma < 1.0 {
            let slope = -half * rise / (width * G * theta);
            if up.abs() >= um.abs() {
                out.up += slope * 2.0 * up;
            } else {
                out.um += slope * 2.0 * um;
            }
            let depth = -0.5 * G * slope * froude;
            out.hk = depth;
            if tm <= tp {
                out.hl = depth;
            } else {
                out.hr = depth;
            }
        }
        out
    }

    /// Transport of a ghost cell: `F_b u_b` when water leaves, `F_b u_ext` when it enters.
    fn outside_transport(&self, x: &State, flux: &[[Flux; 2]], p: usize, d: usize) -> Transport {
        let s = self.frame.stride(d);
        let mut out = Transport::default();
        let (face, high) = if matches!(
            self.frame.kind[p][d],
            Kind::Level(false) | Kind::Free(false)
        ) {
            (p, false)
        } else if p >= s
            && matches!(
                self.frame.kind[p - s][d],
                Kind::Level(true) | Kind::Free(true)
            )
        {
            (p - s, true)
        } else {
            return out;
        };
        let (f, u) = (flux[face][d].f, x.u[face][d]);
        let (carried, by_u) = match self.frame.sides[2 * d + usize::from(high)] {
            // At rest only the slope matters: halfway between leaving and entering.
            Side::Level { speed, .. } if u == 0.0 || (u > 0.0) != high => {
                let part = if u == 0.0 { 0.5 } else { 1.0 };
                (if high { -part * speed } else { part * speed }, 0.0)
            }
            _ => (u, f),
        };
        (out.g, out.t) = (f, f * carried);
        if high {
            (out.fm, out.um) = (carried, by_u);
        } else {
            (out.fp, out.up) = (carried, by_u);
        }
        out
    }

    /// Pressure difference `phi_R - phi_L`; a free outflow has none.
    pub fn slope(&self, x: &State, p: usize, d: usize) -> f64 {
        let q = p + self.frame.stride(d);
        match self.frame.kind[p][d] {
            Kind::Free(_) => 0.0,
            _ => G * ((x.h[q] - x.h[p]) + (self.frame.bed[q] - self.frame.bed[p])),
        }
    }
}

/// Mean transverse fluxes above and below the control volume of face `p`.
pub(super) fn cross_fluxes(
    flux: &[[Flux; 2]],
    p: usize,
    s: usize,
    t: usize,
    e: usize,
) -> (f64, f64) {
    (
        0.5 * (flux[p][e].f + flux[p + s][e].f),
        0.5 * (flux[p - t][e].f + flux[p + s - t][e].f),
    )
}

/// Transverse velocity seen by a face: mean over the four neighbouring transverse faces,
/// weighted by their mass, so that a thin film does not slow deep water down.
pub(super) struct Cross {
    pub mean: f64,
    /// Sum of the weights.
    pub total: f64,
    /// Velocity, weight, and velocity derivative with respect to the inside depth (discharge
    /// sides only), for the faces above and below the low cell, then the high cell.
    pub faces: [(f64, f64, f64); 4],
}

impl Step<'_> {
    pub fn cross(&self, x: &State, p: usize, d: usize) -> Cross {
        let (s, e, t) = (self.frame.stride(d), 1 - d, self.frame.stride(1 - d));
        let faces = [p, p - t, p + s, p + s - t].map(|q| {
            if !self.frame.inside(q) && !self.frame.inside(q + t) {
                return (0.0, 0.0, 0.0);
            }
            // A wall weighs half the inside cell: the depth behind it is zero.
            let weight = 0.5 * (x.h[q] + x.h[q + t]);
            let kind = self.frame.kind[q][e];
            match (kind, &self.frame.sides[2 * e + usize::from(kind.high())]) {
                (Kind::Inlet(high), &Side::Discharge { q: rate, speed }) => {
                    let depth = x.h[if high { q } else { q + t }];
                    let (speed, slope) = entry_speed(rate, speed, depth);
                    let sign = if high { -1.0 } else { 1.0 };
                    (sign * speed, weight, sign * slope)
                }
                _ => (x.u[q][e], weight, 0.0),
            }
        });
        let [a, b, c, d] = faces;
        let total = (a.1 + b.1) + (c.1 + d.1);
        let sum = (a.0 * a.1 + b.0 * b.1) + (c.0 * c.1 + d.0 * d.1);
        let mean = if total > 0.0 { sum / total } else { 0.0 };
        Cross { mean, total, faces }
    }
}

//! Residual of the reference equations: fluxes, momentum transport, then one row per unknown.
//!
//! A face at rest solves an inclusion, `low <= 0 <= low + jump`. With `v = rho u - low` it reads
//! `v < 0: low = 0`, `0 <= v <= jump: u = 0`, `v > jump: low + jump = 0`: a square, continuous,
//! piecewise smooth system, solved by a semismooth Newton method.

use rayon::prelude::*;

use super::{
    Side,
    frame::{Active, Frame, G, Kind, ROWS},
};

/// `sigma` ramps from 0 to 1 between these squared Froude numbers.
const RAMP: (f64, f64) = (0.64, 1.0);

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

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Motion {
    /// No equation (B): wall, dry face, or two closed cells.
    #[default]
    Off,
    Stuck,
    Forward,
    Backward,
}

#[derive(Clone, Copy, Default)]
pub(super) struct FaceRow {
    pub r: f64,
    pub scale: f64,
    pub motion: Motion,
    pub rho: f64,
    /// Friction coefficient `dt g n^2 theta^(-1/3)`, speed `|V|` and transverse mean velocity.
    pub kf: f64,
    pub speed: f64,
    pub cross: f64,
    /// Derivatives of the flux with respect to the low depth, high depth and velocity.
    pub df: [f64; 3],
}

#[derive(Clone, Copy, Default)]
pub(super) struct Rows {
    pub mass: f64,
    pub mass_scale: f64,
    pub face: [FaceRow; 2],
}

pub(super) struct Work {
    pub flux: Vec<[Flux; 2]>,
    pub transport: Vec<[Transport; 2]>,
    pub rows: Vec<Rows>,
}

/// Residual measures: own terms, own terms softened by the largest row, and line-search merit.
#[derive(Clone, Copy)]
pub(super) struct Measure {
    pub local: f64,
    pub global: f64,
    pub merit: f64,
}

/// `a = min(theta, upstream depth)` and its derivatives with respect to both depths.
fn passage(kind: Kind, forward: bool, hl: f64, hr: f64) -> (f64, f64, f64) {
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

impl Work {
    pub fn new(len: usize) -> Self {
        Self {
            flux: vec![Default::default(); len],
            transport: vec![Default::default(); len],
            rows: vec![Rows::default(); len],
        }
    }

    /// Forget the blocks of an earlier active set.
    pub fn clear(&mut self, active: &Active) {
        for &p in &active.cells {
            self.flux[p as usize] = Default::default();
            self.transport[p as usize] = Default::default();
            self.rows[p as usize] = Rows::default();
        }
    }

    pub fn evaluate(&mut self, step: &Step, x: &State) -> Measure {
        fill(step, &mut self.flux, |p| {
            [step.flux(x, p, 0), step.flux(x, p, 1)]
        });
        let flux = &self.flux;
        fill(step, &mut self.transport, |p| {
            [step.transport(x, flux, p, 0), step.transport(x, flux, p, 1)]
        });
        let transport = &self.transport;
        fill(step, &mut self.rows, |p| step.rows(x, flux, transport, p));
        self.measure(step)
    }

    fn measure(&self, step: &Step) -> Measure {
        let rows = &self.rows;
        let blocks = |range: &[usize]| &step.active.cells[range[0]..range[1]];
        let (mass, face) = step
            .active
            .rows
            .par_windows(2)
            .with_min_len(ROWS)
            .map(|range| {
                blocks(range).iter().fold((0.0_f64, 0.0_f64), |top, &p| {
                    let row = &rows[p as usize];
                    let faces = row.face.iter().filter(|f| f.motion != Motion::Off);
                    (
                        top.0.max(row.mass_scale),
                        faces.fold(top.1, |top, f| top.max(f.scale)),
                    )
                })
            })
            .reduce(|| (0.0, 0.0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        // Partial results per grid row, added in row order: independent of the thread count.
        let parts: Vec<_> = step
            .active
            .rows
            .par_windows(2)
            .with_min_len(ROWS)
            .map(|range| {
                let mut part = Measure::ZERO;
                for &p in blocks(range) {
                    let row = &rows[p as usize];
                    part.add(row.mass, row.mass_scale, mass);
                    for f in &row.face {
                        part.add(f.r, f.scale, face);
                    }
                }
                part
            })
            .collect();
        let mut total = Measure::ZERO;
        for part in parts {
            total.local = total.local.max(part.local);
            total.global = total.global.max(part.global);
            total.merit += part.merit;
        }
        total.merit = total.merit.sqrt();
        total
    }
}

impl Measure {
    const ZERO: Self = Self {
        local: 0.0,
        global: 0.0,
        merit: 0.0,
    };

    fn add(&mut self, r: f64, scale: f64, top: f64) {
        // A NaN residual must never look converged.
        let size = if r.is_nan() || scale.is_nan() {
            f64::INFINITY
        } else {
            r.abs()
        };
        self.local = self.local.max(size / scale);
        self.global = self.global.max(size / (scale + 1e-9 * top));
        self.merit += (size / (scale + 1e-3 * top)).powi(2);
    }
}

/// Compute one value per active block, one grid row per task.
fn fill<T: Send>(step: &Step, out: &mut [T], value: impl Fn(usize) -> T + Sync) {
    out.par_chunks_mut(step.frame.w)
        .zip(step.active.rows.par_windows(2))
        .enumerate()
        .with_min_len(ROWS)
        .for_each(|(j, (out, range))| {
            for &p in &step.active.cells[range[0]..range[1]] {
                out[p as usize - j * step.frame.w] = value(p as usize);
            }
        });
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

    fn flux(&self, x: &State, p: usize, d: usize) -> Flux {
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

    fn transport(&self, x: &State, flux: &[[Flux; 2]], p: usize, d: usize) -> Transport {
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
        let width = RAMP.1 - RAMP.0;
        let sigma = ((froude - RAMP.0) / width).clamp(0.0, 1.0);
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

    fn rows(&self, x: &State, flux: &[[Flux; 2]], transport: &[[Transport; 2]], p: usize) -> Rows {
        let mut out = Rows {
            mass_scale: 1.0,
            ..Default::default()
        };
        if self.frame.inside(p) {
            let (e, n) = (flux[p][0].f, flux[p][1].f);
            let (w, s) = (flux[p - 1][0].f, flux[p - self.frame.w][1].f);
            out.mass = x.h[p] - self.old.h[p] + self.lam * ((e - w) + (n - s));
            out.mass_scale = x.h[p]
                + self.old.h[p]
                + self.lam * (e.abs() + w.abs() + n.abs() + s.abs())
                + 1e-270;
        }
        for d in 0..2 {
            out.face[d] = self.face_row(x, flux, transport, p, d);
        }
        out
    }

    fn face_row(
        &self,
        x: &State,
        flux: &[[Flux; 2]],
        transport: &[[Transport; 2]],
        p: usize,
        d: usize,
    ) -> FaceRow {
        let (s, u, kind) = (self.frame.stride(d), x.u[p][d], self.frame.kind[p][d]);
        let mut out = FaceRow {
            r: u,
            scale: 1.0,
            rho: 1.0,
            ..Default::default()
        };
        if !self.awake(p, d) {
            return out;
        }
        let (e, t, lam) = (1 - d, self.frame.stride(1 - d), self.lam);
        let (hl, hr) = (x.h[p], x.h[p + s]);
        let theta = 0.5 * (hl + hr);
        if theta <= 0.0 {
            return out;
        }
        let slope = self.slope(x, p, d);
        let forward_push = slope < 0.0;
        let lack = (0.5 * if forward_push { hr - hl } else { hl - hr }).max(0.0);
        let jump = lam * slope.abs() * lack;
        out.cross = 0.25 * (x.u[p][e] + x.u[p + s][e] + x.u[p - t][e] + x.u[p + s - t][e]);
        out.speed = (u * u + out.cross * out.cross).sqrt();
        out.kf = if self.frame.rough[p][d] > 0.0 {
            self.dt * self.frame.rough[p][d] / theta.cbrt()
        } else {
            0.0
        };
        let friction = out.kf * out.speed * u;
        let (tl, tr) = (&transport[p][d], &transport[p + s][d]);
        let (above, below) = cross_fluxes(flux, p, s, t, e);
        let (ta, tb) = (
            upwind(above, u, x.u[p + t][d]).0,
            upwind(below, x.u[p - t][d], u).0,
        );
        let before = 0.5 * (self.old.h[p] + self.old.h[p + s]);
        let inertia = before * self.old.u[p][d];
        let low = theta * u - inertia
            + lam * ((tr.t - tl.t) + (ta - tb))
            + lam * theta * slope
            + friction
            - if forward_push { 0.0 } else { jump };
        out.rho = theta
            + before
            + 2.0 * out.kf * out.speed
            + lam * (tl.g.abs() + tr.g.abs() + above.abs() + below.abs());
        let v = out.rho * u - low;
        // A closed cell gives no water: that direction of motion does not exist.
        let (from_low, from_high) = (self.open[p], self.open[p + s]);
        (out.r, out.motion) = if from_low && (v > jump || (jump == 0.0 && from_high)) {
            (low + jump, Motion::Forward)
        } else if from_high && v < 0.0 {
            (low, Motion::Backward)
        } else {
            (out.rho * u, Motion::Stuck)
        };
        let weight = match kind {
            Kind::Free(_) => 0.0,
            _ => hl + hr + (self.frame.bed[p + s] - self.frame.bed[p]).abs(),
        };
        out.scale = theta * u.abs()
            + inertia.abs()
            + lam * (tl.t.abs() + tr.t.abs() + ta.abs() + tb.abs())
            + friction.abs()
            + lam * theta * G * weight
            + 1e-270;
        out.df = if u != 0.0 {
            let (a, dl, dr) = passage(kind, u > 0.0, hl, hr);
            [dl * u, dr * u, a]
        } else {
            // At rest, the direction the face leans to; both alike when it leans to neither.
            let thickness = |forward| passage(kind, forward, hl, hr).0;
            let lean = v - 0.5 * jump;
            let a = if lean == 0.0 {
                0.5 * (thickness(true) + thickness(false))
            } else {
                thickness(lean > 0.0)
            };
            [0.0, 0.0, a]
        };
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

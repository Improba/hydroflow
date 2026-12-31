//! Residual of the reference equations, one row per unknown.
//!
//! A face at rest solves an inclusion, `low <= 0 <= low + jump`. With `v = rho u - low` it reads
//! `v < 0: low = 0`, `0 <= v <= jump: u = 0`, `v > jump: low + jump = 0`: a square, continuous,
//! piecewise smooth system, solved by a semismooth Newton method.

use rayon::prelude::*;

use super::{
    flow::{Flux, State, Step, Transport, cross_fluxes, passage, upwind},
    frame::{Active, G, Kind, ROWS},
};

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
        if self.frame.rough[p][d] > 0.0 {
            out.cross = self.cross(x, p, d).mean;
            out.speed = (u * u + out.cross * out.cross).sqrt();
            out.kf = self.dt * self.frame.rough[p][d] / theta.cbrt();
        }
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
}

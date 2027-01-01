//! Explicit base scheme for the two-dimensional shallow water equations.
//!
//! Depths in cells, normal speeds on the faces of a square grid. A step makes three passes of the
//! same length, averaged with its start as Shu and Osher do. Depths stay positive without clipping,
//! water is conserved and a lake stays at rest beside dry ground, whatever the relief.

mod frame;
mod jets;
mod openings;
#[cfg(test)]
mod openings_tests;
mod pass;
mod rivers;
mod sides;
#[cfg(test)]
mod tests;

use rayon::prelude::*;

use frame::{DUALS, Duals, FLUX, Frame, G, SPEEDS, State, slot};
pub use openings::Opening;
use openings::Openings;
use pass::{Mean, pass};
pub use rivers::{Inlet, share};
// The divided grid applies the same laws.
pub(crate) use frame::G as GRAVITY;
pub(crate) use pass::{kept, larger, minmod, pos, pushed, smaller};
pub(crate) use rivers::{Entering, River};
pub(crate) use sides::{braked, check, check_change, half_mass, inward, wave};

/// Share of the largest admissible step, unless the caller asks for less.
pub const SHARE: f64 = 0.9;

pub(crate) fn finite(condition: bool) -> Result<(), String> {
    condition
        .then_some(())
        .ok_or_else(|| "the state is no longer finite".into())
}

/// Mean discharge of a step, from those of its three passes.
#[inline(always)]
pub(crate) fn mean_flux(first: f64, second: f64, third: f64) -> f64 {
    (first + second + 4.0 * third) / 6.0
}

/// Conditions along the west, east, south and north sides: one per cell of the grid beside the
/// side, from south to north or from west to east.
pub type Sides = [Vec<Side>; 4];

/// Regular square grid. Cell `(i, j)` has index `j * nx + i`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    /// Cell size, m.
    pub dx: f64,
}

/// Condition of one face of a side of the domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Wall,
    /// Unit discharge `q >= 0` entering, m2/s. Without a speed, the water enters at `min(q / h, (g q)^(1/3))`, at most critical.
    Discharge {
        q: f64,
        speed: Option<f64>,
    },
    /// Imposed water level, m; `speed > 0` enters and serves only entering water.
    Level {
        eta: f64,
        speed: f64,
    },
    /// Outflow without pressure. Water leaves by its own speed and none enters.
    Free,
    /// As [`Self::Free`], with the weight of the water on the slope of the river after the side.
    /// Needs friction in the cell.
    Normal {
        slope: f64,
    },
    /// River of this number, one on a side: its faces share its discharge at each step as
    /// [`share`] does.
    River {
        river: u32,
        /// Slope of the river before the side. Without it, the level is the critical one.
        slope: Option<f64>,
        /// At the start of the step, m3/s.
        discharge: f64,
        /// How fast it changes during the step, in a straight line, m3/s2.
        rate: f64,
    },
}

impl Grid {
    /// The same condition all along each side.
    pub fn whole(&self, sides: [Side; 4]) -> Sides {
        let [west, east, south, north] = sides;
        let along = |side: Side, count: usize| vec![side; count];
        [
            along(west, self.ny),
            along(east, self.ny),
            along(south, self.nx),
            along(north, self.nx),
        ]
    }
}

#[derive(Clone, Debug)]
pub struct Setup {
    pub grid: Grid,
    /// Bed elevation per cell, m.
    pub bed: Vec<f64>,
    /// Manning coefficient per cell, s m^(-1/3).
    pub manning: Vec<f64>,
    pub sides: Sides,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepInfo {
    pub dt: f64,
    /// Times the step started again because a later pass, or the water that a rising river
    /// brings during the step, asked for a shorter one.
    pub redone: u32,
    /// `sum(h) - sum(h^n)` expected from the sides, m.
    pub inflow: f64,
}

/// Simulation state and solver.
pub struct Base {
    frame: Frame,
    /// Start of the step, then the starts of the two other passes.
    states: [State; 3],
    /// Duals at the start of each pass.
    duals: [Duals; 3],
    h: Vec<f64>,
    u: Vec<f64>,
    v: Vec<f64>,
    fluxes: (Vec<f64>, Vec<f64>),
    speeds: Vec<f64>,
    flows: Vec<f64>,
    share: f64,
}

impl Base {
    /// Start from depths `h` and, when given, face speeds laid out as in [`Self::u`] and
    /// [`Self::v`]. Speeds are set to zero on walls, imposed discharges and dry faces.
    pub fn new(
        setup: Setup,
        h: Vec<f64>,
        u: Option<Vec<f64>>,
        v: Option<Vec<f64>>,
    ) -> Result<Self, String> {
        Self::with_openings(setup, h, u, v, Vec::new(), None)
    }

    /// As [`Self::new`], with structures on some faces between cells. `speeds` gives the starting
    /// speed of each opening, laid out as in [`Self::opening_speeds`], zero by default.
    pub fn with_openings(
        setup: Setup,
        h: Vec<f64>,
        u: Option<Vec<f64>>,
        v: Option<Vec<f64>>,
        openings: Vec<Opening>,
        speeds: Option<Vec<f64>>,
    ) -> Result<Self, String> {
        let mut frame = Frame::new(setup)?;
        frame.openings = Openings::new(&frame, &openings)?;
        let mut speeds = speeds.unwrap_or_else(|| vec![0.0; openings.len()]);
        if speeds.len() != openings.len() || speeds.iter().any(|u| !u.is_finite()) {
            return Err("each opening needs one finite speed".into());
        }
        for (gap, speed) in frame.openings.gaps.iter().zip(&mut speeds) {
            if gap.height <= 0.0 {
                *speed = 0.0;
            }
        }
        let (nx, ny) = (frame.nx, frame.ny);
        if h.len() != nx * ny || h.iter().any(|h| !(*h >= 0.0 && h.is_finite())) {
            return Err("h needs one finite value >= 0 per cell".into());
        }
        let u = u.unwrap_or_else(|| vec![0.0; (nx + 1) * ny]);
        let v = v.unwrap_or_else(|| vec![0.0; nx * (ny + 1)]);
        if u.len() != (nx + 1) * ny || v.len() != nx * (ny + 1) {
            return Err("u needs (nx + 1) * ny values and v needs nx * (ny + 1)".into());
        }
        if u.iter().chain(&v).any(|u| !u.is_finite()) {
            return Err("speeds must be finite".into());
        }
        let mut base = Self {
            states: [frame.state(), frame.state(), frame.state()],
            duals: [frame.duals(), frame.duals(), frame.duals()],
            fluxes: (vec![0.0; u.len()], vec![0.0; v.len()]),
            flows: vec![0.0; speeds.len()],
            speeds,
            frame,
            h,
            u,
            v,
            share: SHARE,
        };
        base.load();
        base.publish();
        Ok(base)
    }

    /// Take steps of this share of the largest admissible one, at most [`SHARE`].
    pub fn set_share(&mut self, share: f64) -> Result<(), String> {
        if !(share > 0.0 && share <= SHARE) {
            return Err(format!(
                "the share of the step must be in (0, {SHARE}], not {share}"
            ));
        }
        self.share = share;
        Ok(())
    }

    /// Change the values imposed on the sides for the next steps, not the kind of any face.
    pub fn set_sides(&mut self, sides: &Sides) -> Result<(), String> {
        if !self.frame.replace_sides(sides)? {
            return Ok(());
        }
        self.frame.set_outside(&mut self.states[0]);
        self.frame.stop_dry_levels(&mut self.states[0]);
        // The public speeds are the saved state: they follow the faces just stopped.
        let w = self.frame.w;
        for bound in &self.frame.bounds {
            if matches!(bound.condition, Side::Level { .. }) {
                let (d, face) = (bound.axis(), bound.edge.face);
                let out = if d == 0 { &mut self.u } else { &mut self.v };
                let (i, j) = (face % w - 1 - d, face / w + d - 2);
                let speed = self.states[0].u[slot(w, SPEEDS, d, face)];
                out[j * (self.frame.nx + 1 - d) + i] = speed;
            }
        }
        Ok(())
    }

    /// One step of at most `dt_max`. On error the state is untouched.
    pub fn step(&mut self, dt_max: f64) -> Result<StepInfo, String> {
        self.run(|base| base.next(dt_max))
    }

    /// Steps until `duration` is reached exactly. On error the state is that of the call.
    /// The sides keep their values, so no river may vary.
    pub fn advance(&mut self, duration: f64) -> Result<Vec<StepInfo>, String> {
        if self.frame.varies() {
            return Err("a river that varies needs its discharge at each step".into());
        }
        self.run(|base| {
            let (mut left, mut steps) = (duration, Vec::new());
            loop {
                let info = base.next(left)?;
                steps.push(info);
                if info.dt == left {
                    return Ok(steps);
                }
                left -= info.dt;
            }
        })
    }

    /// Run inside the thread pool, then publish the new state or go back to the published one.
    fn run<T: Send>(
        &mut self,
        work: impl FnOnce(&mut Self) -> Result<T, String> + Send,
    ) -> Result<T, String> {
        // Entering the pool once spares a hand-over at each of the many short parallel loops.
        let result = rayon::scope(|_| {
            let done = work(self)?;
            finite(self.fluxes_are_finite()).map(|()| done)
        });
        match result {
            Ok(_) => {
                self.publish();
                self.publish_fluxes();
            }
            Err(_) => self.load(),
        }
        result
    }

    fn next(&mut self, dt_max: f64) -> Result<StepInfo, String> {
        if !(dt_max > 0.0 && dt_max.is_finite()) {
            return Err(format!(
                "the step must be positive and finite, not {dt_max}"
            ));
        }
        let Self {
            frame,
            states: [start, one, two],
            duals: [first, second, third],
            share,
            ..
        } = self;
        // Prepare a state for its pass and give the largest step that it admits.
        let limit = |frame: &Frame, x: &mut State, q: &mut Duals| {
            pass::duals(frame, x, q);
            frame.openings.open(frame, x, q);
            let limit = frame.dx / pass::rate(frame, x, q);
            frame.openings.carry(x, q);
            frame.set_entries(x, q);
            finite(limit > 0.0).map(|()| limit)
        };
        let fits = |dt: f64, limit: f64| dt <= (1.0 - 1e-12) * limit;
        let varies = frame.varies();
        if varies {
            frame.set_rivers(0.0)?;
        }
        let mut dt = dt_max.min(*share * limit(frame, start, first)?);
        let mut redone = 0;
        loop {
            if varies {
                frame.set_rivers(dt)?;
                let most = *share * limit(frame, start, first)?;
                if dt > (1.0 + 1e-12) * most {
                    dt = most;
                    redone += 1;
                    continue;
                }
            }
            let with_start = |share| Mean {
                share,
                state: start,
                duals: first,
            };
            finite(pass(frame, start, first, dt, with_start(0.0), one))?;
            let mut largest = limit(frame, one, second)?;
            if fits(dt, largest) {
                finite(pass(frame, one, second, dt, with_start(0.75), two))?;
                largest = limit(frame, two, third)?;
                if fits(dt, largest) {
                    break;
                }
            }
            dt = *share * largest;
            redone += 1;
        }
        let with_start = Mean {
            share: 1.0 / 3.0,
            state: start,
            duals: first,
        };
        finite(pass(frame, two, third, dt, with_start, one))?;
        std::mem::swap(start, one);
        let entering =
            (frame.entering(first) + frame.entering(second) + 4.0 * frame.entering(third)) / 6.0;
        Ok(StepInfo {
            dt,
            redone,
            inflow: dt / frame.dx * entering,
        })
    }

    /// Depths, index `j * nx + i`.
    pub fn h(&self) -> &[f64] {
        &self.h
    }

    /// Speeds on the `(nx + 1) * ny` vertical faces, index `j * (nx + 1) + i`. Zero on openings.
    pub fn u(&self) -> &[f64] {
        &self.u
    }

    /// Speeds on the `nx * (ny + 1)` horizontal faces, index `j * nx + i`. Zero on openings.
    pub fn v(&self) -> &[f64] {
        &self.v
    }

    /// Unit discharges of the last step on the vertical and horizontal faces, m2/s.
    pub fn fluxes(&self) -> (&[f64], &[f64]) {
        (&self.fluxes.0, &self.fluxes.1)
    }

    /// Speeds of the openings in the cell that their water leaves, in the order given, positive
    /// towards the increasing index, m/s.
    pub fn opening_speeds(&self) -> &[f64] {
        &self.speeds
    }

    /// Mean discharges of the last step through the openings, per unit width of face, m2/s.
    pub fn opening_flows(&self) -> &[f64] {
        &self.flows
    }

    /// Kinetic energy on faces and in openings plus potential energy in cells, without the `dx` factor.
    pub fn energy(&self) -> f64 {
        let (frame, x) = (&self.frame, &self.states[0]);
        let mut total = 0.0;
        for j in 0..frame.rows {
            for i in frame::common(frame.cells(j), (0, frame.w)) {
                let p = j * frame.w + i;
                total += G * x.h[p] * (0.5 * x.h[p] + frame.bed[p]);
            }
            for d in 0..2 {
                for i in frame.moving(d, j).iter().flat_map(|run| run.0..run.1) {
                    let p = j * frame.w + i;
                    let u = x.u[slot(frame.w, SPEEDS, d, p)];
                    total += 0.25 * (x.h[p] + x.h[p + frame.stride(d)]) * u * u;
                }
            }
        }
        total + frame.openings.energy(x)
    }

    /// Set the start state from the public fields.
    fn load(&mut self) {
        let (frame, x) = (&self.frame, &mut self.states[0]);
        let (nx, w) = (frame.nx, frame.w);
        *x = frame.state();
        for (j, row) in self.h.chunks_exact(nx).enumerate() {
            let p = frame.cell(0, j);
            x.h[p..p + nx].copy_from_slice(row);
            x.span[j + 2] = (2, nx + 2);
        }
        frame.set_outside(x);
        for (d, values) in [(0, &self.u), (1, &self.v)] {
            let width = nx + 1 - d;
            for (k, value) in values.iter().enumerate() {
                let (i, j) = (k % width + 1 + d, k / width + 2 - d);
                let p = j * w + i;
                let moves = (frame.moving(d, j).iter()).any(|run| (run.0..run.1).contains(&i));
                let wet = 0.5 * (x.h[p] + x.h[p + frame.stride(d)]) > 0.0;
                if wet && moves {
                    x.u[slot(w, SPEEDS, d, p)] = *value;
                }
            }
        }
        for face in &frame.openings.faces {
            x.u[face.speed] = 0.0;
        }
        x.openings.copy_from_slice(&self.speeds);
        frame.spread(x);
    }

    /// Copy the start state to the public fields.
    fn publish(&mut self) {
        let (frame, x) = (&self.frame, &self.states[0]);
        let (nx, w) = (frame.nx, frame.w);
        self.speeds.copy_from_slice(&x.openings);
        self.h
            .par_chunks_exact_mut(nx)
            .enumerate()
            .for_each(|(j, row)| row.copy_from_slice(&x.h[frame.cell(0, j)..][..nx]));
        for (d, out) in [(0, &mut self.u), (1, &mut self.v)] {
            out.par_chunks_exact_mut(nx + 1 - d)
                .enumerate()
                .for_each(|(j, row)| {
                    let from = slot(w, SPEEDS, d, (j + 2 - d) * w + 1 + d);
                    row.copy_from_slice(&x.u[from..][..row.len()]);
                });
        }
    }

    /// Mean discharge of an opening. Projecting and weighting first: the discharge along a jet
    /// almost parallel to its face can overflow alone.
    fn opening_flow(&self, k: usize) -> f64 {
        let along = self.frame.openings.gaps[k].along;
        let [a, b, c] = (self.duals.each_ref()).map(|q| along * q.jets.flows[k] / 6.0);
        a + b + 4.0 * c
    }

    /// Whether every discharge that the last step would publish is finite.
    fn fluxes_are_finite(&self) -> bool {
        let w = self.frame.w;
        let [a, b, c] = (self.duals.each_ref()).map(|q| q.data.par_chunks_exact(DUALS * w));
        let faces = a.zip(b).zip(c).all(|((a, b), c)| {
            let mean = |k: usize| mean_flux(a[k], b[k], c[k]);
            (FLUX * w..(FLUX + 2) * w).fold(true, |all, k| all & mean(k).is_finite())
        });
        faces && (0..self.flows.len()).all(|k| self.opening_flow(k).is_finite())
    }

    /// Mean discharges of the three passes of the last step.
    fn publish_fluxes(&mut self) {
        for k in 0..self.flows.len() {
            self.flows[k] = self.opening_flow(k);
        }
        let (w, [a, b, c]) = (self.frame.w, &self.duals);
        for (d, out) in [(0, &mut self.fluxes.0), (1, &mut self.fluxes.1)] {
            out.par_chunks_exact_mut(self.frame.nx + 1 - d)
                .enumerate()
                .for_each(|(j, row)| {
                    let from = slot(w, DUALS, FLUX + d, (j + 2 - d) * w + 1 + d);
                    let (a, b, c) = (&a.data[from..], &b.data[from..], &c.data[from..]);
                    for (k, value) in row.iter_mut().enumerate() {
                        *value = mean_flux(a[k], b[k], c[k]);
                    }
                });
        }
    }
}

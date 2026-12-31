//! Implicit base scheme for the two-dimensional shallow water equations.
//!
//! One backward Euler step on a staggered square grid: depths in cells, normal velocities on
//! faces. The depth stays positive without clipping, water is conserved, a lake stays at rest
//! and the mechanical energy never grows by itself, for any step length.
//!
//! A step is solved by a damped Newton method. When it fails, [`Base::advance`] replaces the
//! step by two halves; there is no other fallback. A cell gives water during a step only if it
//! held 1e-6 m at the start or ends above that depth, which keeps every speed computable.
//!
//! At an open side, leaving water takes its tangential velocity with it and entering water
//! brings none.

mod balance;
mod flow;
mod frame;
mod jacobian;
mod linear;
mod newton;
mod rows;
#[cfg(test)]
mod tests;

use std::fmt;

use flow::State;
use frame::Frame;
use newton::Newton;

/// Start threshold, m: a numerical convention, not a property of the ground.
const EPS: f64 = 1e-6;
/// Largest number of successive halvings of a step.
const HALVINGS: usize = 30;

/// Regular square grid. Cell `(i, j)` has index `j * nx + i`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    /// Cell size, m.
    pub dx: f64,
}

/// Condition along one side of the domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Wall,
    /// Unit discharge `q >= 0` entering, m2/s, uniform along the side. Without a speed, the
    /// water enters at `min(q / h, (g q)^(1/3))`, at most critical.
    Discharge {
        q: f64,
        speed: Option<f64>,
    },
    /// Imposed water level, m; `speed > 0` enters and serves only entering water.
    Level {
        eta: f64,
        speed: f64,
    },
    /// Free supercritical outflow.
    Free,
}

#[derive(Clone, Debug)]
pub struct Setup {
    pub grid: Grid,
    /// Bed elevation per cell, m.
    pub bed: Vec<f64>,
    /// Manning coefficient per cell, s m^(-1/3).
    pub manning: Vec<f64>,
    /// West, east, south and north sides.
    pub sides: [Side; 4],
    /// Squared Froude numbers between which `sigma` goes from 0 to 1. The convention of the
    /// scheme is `[0.64, 1.0]` and is not a setting; `[-2.0, -1.0]` forces `sigma = 1` in one
    /// verification case.
    pub sigma: [f64; 2],
}

/// Report of one converged step. Energies and volumes are per unit of cell area, summed over
/// cells: `E - E^n + loss = boundary_work` and `sum(h) - sum(h^n) = inflow`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepInfo {
    pub dt: f64,
    /// Newton iterations.
    pub newton: usize,
    /// Iterations of the linear solver.
    pub linear: usize,
    /// Largest residual relative to the terms of its own equation.
    pub residual: f64,
    pub loss: f64,
    pub boundary_work: f64,
    pub inflow: f64,
}

/// The step has no computed solution. The state is that of the start of the call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotConverged {
    pub time: f64,
    pub dt: f64,
    pub residual: f64,
}

impl fmt::Display for NotConverged {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "step of {} s at {} s did not converge (residual {:e})",
            self.dt, self.time, self.residual
        )
    }
}

impl std::error::Error for NotConverged {}

/// Simulation state and solver.
pub struct Base {
    frame: Frame,
    state: State,
    time: f64,
    newton: Newton,
    h: Vec<f64>,
    u: Vec<f64>,
    v: Vec<f64>,
    fluxes: (Vec<f64>, Vec<f64>),
}

impl Base {
    /// Start from depths `h` and, when given, face velocities laid out as in [`Self::u`] and
    /// [`Self::v`]. Velocities are set to zero on walls, imposed discharges and faces whose
    /// upstream cell holds less than the start threshold.
    pub fn new(
        setup: Setup,
        h: Vec<f64>,
        u: Option<Vec<f64>>,
        v: Option<Vec<f64>>,
    ) -> Result<Self, String> {
        let frame = Frame::new(setup)?;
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
            return Err("velocities must be finite".into());
        }
        let mut state = State {
            h: vec![0.0; frame.len()],
            u: vec![[0.0; 2]; frame.len()],
        };
        for j in 0..ny {
            for i in 0..nx {
                state.h[frame.cell(i, j)] = h[j * nx + i];
            }
        }
        for side in 0..4 {
            for (ghost, inside) in frame.side_cells(side) {
                state.h[ghost] = frame.outside_depth(side, inside);
            }
        }
        for (d, values) in [(0, &u), (1, &v)] {
            for (p, value) in faces(&frame, d).zip(values) {
                // Water leaves a cell only above the start threshold; this covers dry faces.
                let giver = if *value > 0.0 { p } else { p + frame.stride(d) };
                if frame.kind[p][d].moves() && state.h[giver] >= EPS {
                    state.u[p][d] = *value;
                }
            }
        }
        let mut base = Self {
            state,
            time: 0.0,
            newton: Newton::default(),
            h,
            fluxes: (vec![0.0; u.len()], vec![0.0; v.len()]),
            u,
            v,
            frame,
        };
        base.publish();
        Ok(base)
    }

    /// One implicit step. The state is untouched on error.
    pub fn step(&mut self, dt: f64) -> Result<StepInfo, NotConverged> {
        let failure = |residual| NotConverged {
            time: self.time,
            dt,
            residual,
        };
        if !(dt > 0.0 && dt.is_finite()) {
            return Err(failure(f64::NAN));
        }
        let frame = &self.frame;
        let (state, newton) = (&self.state, &mut self.newton);
        // Entering the pool once spares a hand-over at each of the many short parallel loops.
        let (outcome, result) = rayon::scope(|_| {
            newton.solve(frame, state, dt, |step, work, x| {
                let flux = |d: usize| faces(frame, d).map(|p| work.flux[p][d].f).collect();
                (balance::balance(step, work, x), (flux(0), flux(1)))
            })
        });
        let Some((balance, fluxes)) = result else {
            return Err(failure(outcome.measure.local));
        };
        self.state = outcome.state;
        self.fluxes = fluxes;
        self.time += dt;
        self.publish();
        Ok(StepInfo {
            dt,
            newton: outcome.newton,
            linear: outcome.linear,
            residual: outcome.measure.global,
            loss: balance.loss,
            boundary_work: balance.work,
            inflow: balance.inflow,
        })
    }

    /// Advance by `dt`, halving the step while it does not converge. Returns the substeps in
    /// order. The state is untouched on error.
    pub fn advance(&mut self, dt: f64) -> Result<Vec<StepInfo>, NotConverged> {
        let before = (self.state.clone(), self.fluxes.clone(), self.time);
        let mut done = Vec::new();
        let result = self.halve(dt, 0, &mut done);
        if let Err(error) = result {
            (self.state, self.fluxes, self.time) = before;
            self.publish();
            return Err(error);
        }
        Ok(done)
    }

    fn halve(
        &mut self,
        dt: f64,
        depth: usize,
        done: &mut Vec<StepInfo>,
    ) -> Result<(), NotConverged> {
        match self.step(dt) {
            Ok(info) => {
                done.push(info);
                Ok(())
            }
            Err(error) if depth >= HALVINGS || !(dt > 0.0 && dt.is_finite()) => Err(error),
            Err(_) => {
                self.halve(0.5 * dt, depth + 1, done)?;
                self.halve(0.5 * dt, depth + 1, done)
            }
        }
    }

    /// Depths, index `j * nx + i`.
    pub fn h(&self) -> &[f64] {
        &self.h
    }

    /// Velocities on the `(nx + 1) * ny` vertical faces, index `j * (nx + 1) + i`.
    pub fn u(&self) -> &[f64] {
        &self.u
    }

    /// Velocities on the `nx * (ny + 1)` horizontal faces, index `j * nx + i`.
    pub fn v(&self) -> &[f64] {
        &self.v
    }

    /// Unit discharges of the last step on the vertical and horizontal faces, m2/s.
    pub fn fluxes(&self) -> (&[f64], &[f64]) {
        (&self.fluxes.0, &self.fluxes.1)
    }

    /// Kinetic energy on faces plus potential energy in cells, without the `dx` factor.
    pub fn energy(&self) -> f64 {
        newton::energy(&self.frame, &self.state)
    }

    /// Copy the padded state to the public fields.
    fn publish(&mut self) {
        let (nx, frame) = (self.frame.nx, &self.frame);
        for (j, row) in self.h.chunks_mut(nx).enumerate() {
            let p = frame.cell(0, j);
            row.copy_from_slice(&self.state.h[p..p + nx]);
        }
        for (d, out) in [(0, &mut self.u), (1, &mut self.v)] {
            for (value, p) in out.iter_mut().zip(faces(frame, d)) {
                *value = self.state.u[p][d];
            }
        }
    }
}

/// Blocks owning the faces of direction `d`, in the public order.
fn faces(frame: &Frame, d: usize) -> impl Iterator<Item = usize> + use<> {
    let (w, nx, ny) = (frame.w, frame.nx, frame.ny);
    let (rows, columns) = if d == 0 {
        (1..=ny, 0..=nx)
    } else {
        (0..=ny, 1..=nx)
    };
    rows.flat_map(move |j| columns.clone().map(move |i| j * w + i))
}

//! The explicit base scheme on a grid divided in places.
//!
//! One scheme, one step and one discharge per face, whatever the sizes of the cells. Without any
//! division it is the scheme of [`crate::base`]. It loses an order of accuracy where the size
//! changes, and runs on one thread.

mod exchanges;
mod mesh;
mod pass;
#[cfg(test)]
mod side_tests;
#[cfg(test)]
mod tests;

use crate::base::{GRAVITY, SHARE, Side, Sides, check, finite, mean_flux};
pub use mesh::{Cell, Face, Mesh, SideFace};
use pass::{Duals, Kernel, Mean, State};

pub struct Setup {
    pub mesh: Mesh,
    /// Bed elevation per cell, m.
    pub bed: Vec<f64>,
    /// Manning coefficient per cell, s m^(-1/3).
    pub manning: Vec<f64>,
    /// Small faces take the condition of their starting cell. Those of a periodic axis serve
    /// nothing.
    pub sides: Sides,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepInfo {
    pub dt: f64,
    /// Times the step started again because a later pass, or the water that a rising river
    /// brings during the step, asked for a shorter one.
    pub redone: u32,
    /// Change of the volume of water expected from the sides, m3.
    pub inflow: f64,
    /// Lowest depth computed during the step, before any is written as zero, m.
    pub lowest: f64,
}

/// Simulation state and solver.
pub struct Divided {
    kernel: Kernel,
    /// Start of the step, then the starts of the two other passes.
    states: [State; 3],
    duals: [Duals; 3],
    fluxes: Vec<f64>,
    share: f64,
}

impl Divided {
    /// Start from depths `h` per cell and, when given, speeds per face. Speeds are set to zero on
    /// walls, imposed discharges and dry faces.
    pub fn new(setup: Setup, h: Vec<f64>, speeds: Option<Vec<f64>>) -> Result<Self, String> {
        let Setup {
            mesh,
            bed,
            manning,
            sides,
        } = setup;
        let cells = mesh.cells().len();
        if bed.len() != cells || bed.iter().any(|b| !b.is_finite()) {
            return Err("bed needs one finite value per cell".into());
        }
        if manning.len() != cells || manning.iter().any(|n| !(*n >= 0.0 && n.is_finite())) {
            return Err("manning needs one finite value >= 0 per cell".into());
        }
        let grid = mesh.grid();
        check([grid.nx, grid.ny], &sides)?;
        if h.len() != cells || h.iter().any(|h| !(*h >= 0.0 && h.is_finite())) {
            return Err("h needs one finite value >= 0 per cell".into());
        }
        let faces = mesh.faces().len();
        let speeds = speeds.unwrap_or_else(|| vec![0.0; faces]);
        if speeds.len() != faces || speeds.iter().any(|u| !u.is_finite()) {
            return Err("speeds needs one finite value per face".into());
        }
        let kernel = Kernel::new(mesh, bed, &manning, &sides)?;
        let start = kernel.state(&h, &speeds);
        Ok(Self {
            states: [start.clone(), start.clone(), start],
            duals: [kernel.duals(), kernel.duals(), kernel.duals()],
            fluxes: vec![0.0; faces],
            kernel,
            share: SHARE,
        })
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
        if !self.kernel.replace_sides(sides)? {
            return Ok(());
        }
        // Every state keeps what the sides impose beyond the cells.
        let start = self.kernel.state(self.h(), self.speeds());
        self.states = [start.clone(), start.clone(), start];
        Ok(())
    }

    /// One step of at most `dt_max`. On error the state is untouched.
    pub fn step(&mut self, dt_max: f64) -> Result<StepInfo, String> {
        if !(dt_max > 0.0 && dt_max.is_finite()) {
            return Err(format!(
                "the step must be positive and finite, not {dt_max}"
            ));
        }
        let Self {
            kernel,
            states: [start, one, two],
            duals: [first, second, third],
            fluxes,
            share: most,
            ..
        } = self;
        let most = *most;
        let fits = |dt: f64, limit: f64| dt <= (1.0 - 1e-12) * limit;
        kernel.drowned(start)?;
        let varies = kernel.varies();
        if varies {
            kernel.set_rivers(0.0)?;
        }
        let mut dt = dt_max.min(most * kernel.prepare(start, first)?);
        let mut redone = 0;
        let mut lowest = f64::INFINITY;
        loop {
            if varies {
                kernel.set_rivers(dt)?;
                let most = most * kernel.prepare(start, first)?;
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
            lowest = lowest.min(kernel.pass(start, first, dt, with_start(0.0), one)?);
            let mut largest = kernel.prepare(one, second)?;
            if fits(dt, largest) {
                lowest = lowest.min(kernel.pass(one, second, dt, with_start(0.75), two)?);
                largest = kernel.prepare(two, third)?;
                if fits(dt, largest) {
                    lowest = lowest.min(kernel.pass(two, third, dt, with_start(1.0 / 3.0), one)?);
                    break;
                }
            }
            dt = most * largest;
            redone += 1;
        }
        let mean = |k: usize| mean_flux(first.flux[k], second.flux[k], third.flux[k]);
        finite((0..fluxes.len()).all(|k| mean(k).is_finite()))?;
        for (k, flux) in fluxes.iter_mut().enumerate() {
            *flux = mean(k);
        }
        std::mem::swap(start, one);
        Ok(StepInfo {
            dt,
            redone,
            inflow: dt * kernel.entering(fluxes),
            lowest,
        })
    }

    /// Steps until `duration` is reached exactly. On error the state is that of the call.
    /// The sides keep their values, so no river may vary.
    pub fn advance(&mut self, duration: f64) -> Result<Vec<StepInfo>, String> {
        if self.kernel.varies() {
            return Err("a river that varies needs its discharge at each step".into());
        }
        let saved = (self.states[0].clone(), self.fluxes.clone());
        let (mut left, mut steps) = (duration, Vec::new());
        loop {
            match self.step(left) {
                Ok(info) => {
                    steps.push(info);
                    if info.dt == left {
                        return Ok(steps);
                    }
                    left -= info.dt;
                }
                Err(error) => {
                    (self.states[0], self.fluxes) = saved;
                    return Err(error);
                }
            }
        }
    }

    pub fn mesh(&self) -> &Mesh {
        &self.kernel.mesh
    }

    /// Depth of each cell, m.
    pub fn h(&self) -> &[f64] {
        &self.states[0].h[..self.mesh().cells().len()]
    }

    /// Speed of each face, positive towards the increasing coordinate, m/s.
    pub fn speeds(&self) -> &[f64] {
        &self.states[0].u[..self.mesh().faces().len()]
    }

    /// Mean unit discharge of each face over the last step, m2/s.
    pub fn fluxes(&self) -> &[f64] {
        &self.fluxes
    }

    /// Volume of water, m3.
    pub fn volume(&self) -> f64 {
        let cells = self.h().iter().zip(self.mesh().areas());
        cells.map(|(h, area)| h * area).sum()
    }
}

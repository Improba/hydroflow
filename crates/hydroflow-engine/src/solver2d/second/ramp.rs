//! Rates of the first stage beside levels that change during the step (§6.3).

use hydroflow_model::hydraulic::HydraulicStudy;

use super::{
    super::{
        boundary::OpenFaces,
        flux::Flux,
        state::{Axis, Grid},
    },
    Row,
    face::Face,
    flow::Flow,
};
use crate::Real;

/// Both stages use the mean flux over the step. The rates already hold the flux of
/// its start, so only the difference counts.
pub(super) struct Ramps {
    faces: Vec<Ramp>,
}

struct Ramp {
    slot: usize,
    cell: usize,
    axis: Axis,
    high: bool,
    /// Flux at the start of the step, and vertical velocity of the cell.
    start: Face,
    lift: Real,
    /// Rates of the cell before any difference.
    rates: Row,
    /// As in [`OpenFaces::fluxes`].
    outward: [Real; 2],
}

impl Ramps {
    pub fn new(
        study: &HydraulicStudy,
        open: &OpenFaces,
        (grid, flow): (&Grid, &Flow),
        rates: &[Row],
        [time, end]: [Real; 2],
    ) -> Option<Self> {
        let slots = open.ramps(study, time, end);
        if slots.is_empty() {
            return None;
        }
        let ramp = |slot| {
            let (axis, high, cell) = open.place(slot);
            let (start, lift) = flow.crossing(grid, (axis, high, cell));
            Ramp {
                slot,
                cell,
                axis,
                high,
                start,
                lift,
                rates: rates[cell],
                outward: [0.0; 2],
            }
        };
        Some(Self {
            faces: slots.into_iter().map(ramp).collect(),
        })
    }

    /// Set the rates to the mean over the step, which may be shorter than before.
    pub fn average(
        &mut self,
        study: &HydraulicStudy,
        grid: &Grid,
        open: &mut OpenFaces,
        rates: &mut [Row],
        [time, end]: [Real; 2],
    ) -> Result<(), String> {
        // A cell can have two such faces.
        for ramp in &self.faces {
            rates[ramp.cell] = ramp.rates;
        }
        for ramp in &mut self.faces {
            let (mean, outward) = open.ramp(study, ramp.slot, time, end)?;
            ramp.outward = outward;
            let mean = across(mean, ramp.lift);
            let change: Face = std::array::from_fn(|k| mean[k] - ramp.start[k]);
            let size = match ramp.axis {
                Axis::X => grid.dx,
                Axis::Y => grid.dy,
            };
            let scale = if ramp.high { -1.0 / size } else { 1.0 / size };
            let [mass, left, right, tangent, vertical] = change.map(|change| scale * change);
            let normal = if ramp.high { left } else { right };
            let (x, y) = match ramp.axis {
                Axis::X => (normal, tangent),
                Axis::Y => (tangent, normal),
            };
            let change = [mass, x, y, vertical];
            for (rate, change) in rates[ramp.cell].iter_mut().zip(change) {
                *rate += change;
            }
        }
        Ok(())
    }

    /// Outward fluxes of the first stage.
    pub fn outward(&self, mut fluxes: Vec<[Real; 2]>) -> Vec<[Real; 2]> {
        for ramp in &self.faces {
            fluxes[ramp.slot] = ramp.outward;
        }
        fluxes
    }
}

/// A flux that carries vertical momentum with the velocity of the cell.
pub(super) fn across(flow: Flux, lift: Real) -> Face {
    [
        flow.mass,
        flow.normal_left,
        flow.normal_right,
        flow.tangent,
        flow.mass * lift,
    ]
}

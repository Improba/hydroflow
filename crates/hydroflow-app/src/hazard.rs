//! Hazard values of a study, with their storage in the run directory.

mod file;
#[cfg(test)]
mod tests;

pub(crate) use hydroflow_engine::hazard::Quantity;
use hydroflow_engine::{
    hazard::HazardCells,
    solver2d::{Restart, Workers},
};
use hydroflow_model::{contract::Positive, hydraulic::HydraulicStudy, study::Study};

use crate::{Error, Result};

pub(crate) struct HazardMaps {
    nx: usize,
    ny: usize,
    step: u64,
    time: f64,
    cells: HazardCells,
}

impl HazardMaps {
    /// Start empty, or return none when the study does not ask for hazard maps.
    pub fn new(study: &Study, hydraulic: &HydraulicStudy) -> Option<Self> {
        let hazard = study.outputs.hazard.as_ref()?;
        let thresholds = hazard.depth_thresholds_m.iter().copied();
        Some(Self {
            nx: hydraulic.nx,
            ny: hydraulic.ny,
            step: 0,
            time: 0.0,
            cells: HazardCells::new(
                hydraulic.h.len(),
                hydraulic.dry_depth,
                thresholds.map(Positive::get).collect(),
            ),
        })
    }

    /// Record one accepted state, already checked by the run diagnostics.
    pub fn observe(&mut self, step: u64, time: f64, state: [&[f64]; 3], workers: &Workers<'_>) {
        self.cells.observe(time, state, workers);
        self.step = step;
        self.time = time;
    }

    /// Check that these values end at the restored state.
    pub fn validate_restore(&self, restart: &Restart) -> Result<()> {
        if self.step != restart.step
            || self.time != restart.time
            || !self.cells.agrees(restart.time, &restart.h)
        {
            return Err(Error::invalid(
                "hazard values disagree with the restart state",
            ));
        }
        Ok(())
    }

    /// Time of the last recorded state.
    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn step(&self) -> u64 {
        self.step
    }

    /// The value in one cell, by row from the north and column from the west.
    pub fn value(&self, [row, column]: [usize; 2], quantity: Quantity) -> Option<f64> {
        (self.cells).value(self.cell([row, column]), quantity, self.time)
    }

    /// Whether that cell was above a threshold, given by index, in the last recorded state.
    pub fn above_at_end(&self, place: [usize; 2], threshold: usize) -> bool {
        self.cells.above_at_end(self.cell(place), threshold)
    }

    fn cell(&self, [row, column]: [usize; 2]) -> usize {
        (self.ny - 1 - row) * self.nx + column
    }

    /// One value per cell from north to south, west to east.
    pub fn rows(&self, quantity: Quantity) -> impl Iterator<Item = Option<f64>> {
        (0..self.ny).rev().flat_map(move |row| {
            (row * self.nx..(row + 1) * self.nx)
                .map(move |cell| self.cells.value(cell, quantity, self.time))
        })
    }
}

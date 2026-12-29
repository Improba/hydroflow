//! Evaluate each face once, including both mirror walls.

use super::{
    flux::{Face, Flux, flux},
    reconstruction::{BedStep, BedSteps},
    state::{Axis, Grid, State},
};
use crate::Real;

pub(super) struct Sweep {
    axis: Axis,
    bed: BedSteps,
    mass: Vec<Real>,
    normal_left: Vec<Real>,
    normal_right: Vec<Real>,
    tangent: Vec<Real>,
}

impl Sweep {
    pub fn new(grid: &Grid, axis: Axis) -> Result<Self, String> {
        let faces = grid.bed.len()
            + match axis {
                Axis::X => grid.ny,
                Axis::Y => grid.nx,
            };
        Ok(Self {
            axis,
            bed: BedSteps::new(grid, axis)?,
            mass: vec![0.0; faces],
            normal_left: vec![0.0; faces],
            normal_right: vec![0.0; faces],
            tangent: vec![0.0; faces],
        })
    }

    fn store(&mut self, f: usize, flux: Flux) {
        self.mass[f] = flux.mass;
        self.normal_left[f] = flux.normal_left;
        self.normal_right[f] = flux.normal_right;
        self.tangent[f] = flux.tangent;
    }

    pub fn evaluate(
        &mut self,
        grid: &Grid,
        state: &State,
        gravity: Real,
        dry_depth: Real,
    ) -> Result<(), String> {
        let axis = self.axis;
        for i in grid.blocks().flatten() {
            let (pos, len, stride) = grid.line(i, axis);
            let [lo, hi] = grid.faces(i, axis);
            let here = state.cell(i);
            if pos == 0 {
                let wall = Face {
                    gravity,
                    dry_depth,
                    bed: BedStep::default(),
                };
                let flow = flux::<true>(wall, here.mirror(axis), here, axis)
                    .map_err(|why| format!("{why} at {axis:?} wall, cell {i}: {here:?}"))?;
                self.store(lo, flow);
            }
            let right = if pos + 1 == len {
                here.mirror(axis)
            } else {
                state.cell(i + stride)
            };
            let face = Face {
                gravity,
                dry_depth,
                bed: self.bed.get(i),
            };
            let flow = flux::<true>(face, here, right, axis).map_err(|why| {
                format!("{why} at high {axis:?} face, cell {i}: {face:?}, {here:?}, {right:?}")
            })?;
            self.store(hi, flow);
        }
        Ok(())
    }

    pub fn balance(&self, grid: &Grid, i: usize) -> Balance {
        let [lo, hi] = grid.faces(i, self.axis);
        Balance {
            low: self.mass[lo],
            high: self.mass[hi],
            normal: self.normal_left[hi] - self.normal_right[lo],
            tangent: self.tangent[hi] - self.tangent[lo],
        }
    }
}

#[derive(Debug)]
pub(super) struct Balance {
    pub low: Real,
    pub high: Real,
    pub normal: Real,
    pub tangent: Real,
}

impl Balance {
    pub fn outflow(&self) -> Real {
        (-self.low).max(0.0) + self.high.max(0.0)
    }
}

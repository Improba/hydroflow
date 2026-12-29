//! Evaluate each face once, sharing a single flux across each periodic seam.

use super::{
    flux::{Face, Flux, flux},
    reconstruction::{BedStep, BedSteps},
    state::{Axis, Grid, State},
};
use crate::Real;
use hydroflow_model::hydraulic::Boundary;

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

    pub fn store(&mut self, f: usize, flux: Flux) {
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
        let [low, high] = grid.sides(axis);
        for i in grid.face_cells(axis) {
            let (pos, len, stride) = grid.line(i, axis);
            let [lo, hi] = grid.faces(i, axis);
            let here = state.cell(i);
            if pos == 0 && matches!(low, Boundary::Wall) {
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
                match high {
                    Boundary::Wall => here.mirror(axis),
                    Boundary::Periodic { .. } => state.cell(i - pos * stride),
                    _ => continue, // Physical open flux already set before the CFL scan.
                }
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
            if pos + 1 == len && matches!(high, Boundary::Periodic { .. }) {
                self.store(grid.faces(i - pos * stride, axis)[0], flow);
            }
        }
        Ok(())
    }

    /// The low and high wall HLLC problems are distinct. Compare each
    /// against the true interior flux, including each side's normal
    /// momentum and the signed mass flux used by the outflow budget.
    fn identical_wall_fluxes(&self, grid: &Grid) -> bool {
        debug_assert_eq!(grid.repeated, Some(self.axis));
        let (_, len, stride) = grid.line(0, self.axis);
        let offset = (len - 1) * stride;
        for i in grid.representative_blocks().flatten() {
            let [low, inside] = grid.faces(i, self.axis);
            let high = grid.faces(i + offset, self.axis)[1];
            for values in [
                &self.mass,
                &self.normal_left,
                &self.normal_right,
                &self.tangent,
            ] {
                let bits = values[inside].to_bits();
                if values[low].to_bits() != bits || values[high].to_bits() != bits {
                    return false;
                }
            }
        }
        true
    }

    /// On a mismatch retain both transverse walls and expand only the
    /// faces whose HLLC or open boundary stencils were identical.
    fn expand(&mut self, grid: &Grid, repeated: Axis) {
        let width = grid.nx + usize::from(self.axis == Axis::X);
        let margin = usize::from(self.axis == repeated);
        for field in [
            &mut self.mass,
            &mut self.normal_left,
            &mut self.normal_right,
            &mut self.tangent,
        ] {
            repeated.copy_lines(field, width, margin);
        }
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

/// Retain representative updates only when every flux agrees. On
/// fallback, restore the full budget loop and return the axis for a
/// fresh symmetry check before applying Manning.
pub(super) fn prepare_update(grid: &mut Grid, x: &mut Sweep, y: &mut Sweep) -> Option<Axis> {
    let repeated = grid.repeated?;
    let transverse = match repeated {
        Axis::X => &*x,
        Axis::Y => &*y,
    };
    if transverse.identical_wall_fluxes(grid) {
        return None;
    }
    x.expand(grid, repeated);
    y.expand(grid, repeated);
    grid.repeated.take()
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

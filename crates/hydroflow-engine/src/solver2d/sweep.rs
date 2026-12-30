//! Evaluate each face once, sharing a single flux across each periodic seam.

use super::{
    active::Active,
    flux::{Face, Flux, flux},
    reconstruction::{BedStep, BedSteps},
    state::{Axis, Grid, State},
};
use crate::Real;
use hydroflow_model::hydraulic::Boundary;
use rayon::prelude::*;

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

    pub fn evaluate(&mut self, grid: &Grid, state: &State) -> Result<(), String> {
        // The parallel face order differs from cell order on the south
        // edge. On failure replay just this sweep in the original order
        // to report exactly the serial face, state and error.
        if let Some(active) = &grid.active
            && grid.repeated.is_none()
        {
            if let Err(why) = self.parallel_faces(grid, state, active) {
                self.serial_faces(grid, state, grid.gravity, grid.dry_depth)?;
                return Err(format!(
                    "parallel {:?} sweep failed only on workers: {why}",
                    self.axis
                ));
            }
            return Ok(());
        }
        self.serial_faces(grid, state, grid.gravity, grid.dry_depth)
    }

    fn serial_faces(
        &mut self,
        grid: &Grid,
        state: &State,
        gravity: Real,
        dry_depth: Real,
    ) -> Result<(), String> {
        let axis = self.axis;
        if grid.repeated == Some(axis) && axis.positive_zero_normals(grid, state) {
            return self.still_transverse(grid, state, gravity, dry_depth);
        }
        let [_, high] = grid.sides(axis);
        for i in grid.face_cells(axis) {
            let (pos, len, stride) = grid.line(i, axis);
            let [lo, hi] = grid.faces(i, axis);
            let here = state.cell(i);
            if pos == 0 && matches!(grid.boundary(axis, false, i), Boundary::Wall) {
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
                match grid.boundary(axis, true, i) {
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

    /// Each worker owns whole rows of the staggered arrays. Interior
    /// faces then use fixed strides, without inverting a face index.
    fn parallel_faces(
        &mut self,
        grid: &Grid,
        state: &State,
        active: &Active,
    ) -> Result<(), &'static str> {
        let axis = self.axis;
        let [_, high] = grid.sides(axis);
        let bed = &self.bed;
        let nx = grid.nx;
        let width = nx + usize::from(axis == Axis::X);
        let fields = (
            self.mass.par_chunks_mut(width),
            self.normal_left.par_chunks_mut(width),
            self.normal_right.par_chunks_mut(width),
            self.tangent.par_chunks_mut(width),
        );
        let face = |bed| Face {
            gravity: grid.gravity,
            dry_depth: grid.dry_depth,
            bed,
        };
        fields
            .into_par_iter()
            .with_min_len(3)
            .enumerate()
            .try_for_each(|(row, (mass, left, right, tangent))| {
                let mut store = |j: usize, flow: Flux| {
                    mass[j] = flow.mass;
                    left[j] = flow.normal_left;
                    right[j] = flow.normal_right;
                    tangent[j] = flow.tangent;
                };
                let mut edge = |j, i, high| -> Result<(), &'static str> {
                    let here = state.cell(i);
                    let flow = match (high, grid.boundary(axis, high, i)) {
                        (false, Boundary::Wall) => {
                            flux::<true>(face(BedStep::default()), here.mirror(axis), here, axis)?
                        }
                        (true, Boundary::Wall) => {
                            flux::<true>(face(bed.get(i)), here, here.mirror(axis), axis)?
                        }
                        (true, Boundary::Periodic { .. }) => {
                            let opposite = if axis == Axis::X { i + 1 - nx } else { j };
                            flux::<true>(face(bed.get(i)), here, state.cell(opposite), axis)?
                        }
                        // Open fluxes are prefilled. Copy low periodic faces after joining.
                        _ => return Ok(()),
                    };
                    store(j, flow);
                    Ok(())
                };
                let (start, len, stride, offset) = match axis {
                    Axis::X => {
                        let start = row * nx;
                        edge(0, start, false)?;
                        edge(nx, start + nx - 1, true)?;
                        (start, nx - 1, 1, 1)
                    }
                    Axis::Y if row == 0 || row == grid.ny => {
                        let start = row.saturating_sub(1) * nx;
                        for j in 0..nx {
                            edge(j, start + j, row != 0)?;
                        }
                        return Ok(());
                    }
                    Axis::Y => ((row - 1) * nx, nx, nx, 0),
                };
                for j in active.faces(start, len, stride) {
                    let i = start + j;
                    let flow = flux::<true>(
                        face(bed.get(i)),
                        state.cell(i),
                        state.cell(i + stride),
                        axis,
                    )?;
                    store(j + offset, flow);
                }
                Ok(())
            })?;
        if matches!(high, Boundary::Periodic { .. }) {
            for field in [
                &mut self.mass,
                &mut self.normal_left,
                &mut self.normal_right,
                &mut self.tangent,
            ] {
                match axis {
                    Axis::X => {
                        for row in field.chunks_exact_mut(grid.nx + 1) {
                            row[0] = row[grid.nx];
                        }
                    }
                    Axis::Y => field.copy_within(grid.bed.len().., 0),
                }
            }
        }
        Ok(())
    }

    /// One actual HLLC solve per position for three bit-equivalent stencils.
    /// The low wall is first in the ordinary sweep, preserving error context.
    ///
    /// Equal beds give dz = db = +0. Both reconstructed depths equal h.
    /// At zero depth all three take the same emergent-step branch. Inactive
    /// layers use zero velocities, including after reflection. Otherwise
    /// the low wall, interior and high wall have normal discharges
    /// (-0,+0), (+0,+0), (+0,-0) respectively, with speeds (-c,+c).
    /// In each case sr*qL - sl*qR = +0. Adding sl*sr*(h-h) leaves +0.
    /// Thus all three carry the same signed tangential flux (+0)*v.
    ///
    /// The normal momentum flux on either side is (+0) + pressure.
    /// Its HLL numerator before the jump is positive or +0, so adding
    /// the signed zero from sl*sr*(qR-qL) has the same bits in all three.
    /// Both bed corrections use identical operands. Any failed trace,
    /// overflow or nonfinite flux occurs in the low-wall solve too.
    /// Negative zero in the interior would invalidate the mass argument.
    fn still_transverse(
        &mut self,
        grid: &Grid,
        state: &State,
        gravity: Real,
        dry_depth: Real,
    ) -> Result<(), String> {
        let axis = self.axis;
        let face = Face {
            gravity,
            dry_depth,
            bed: BedStep::default(),
        };
        let (_, len, stride) = grid.line(0, axis);
        let offset = (len - 1) * stride;
        for i in grid.representative_blocks().flatten() {
            let here = state.cell(i);
            let flow = flux::<true>(face, here.mirror(axis), here, axis)
                .map_err(|why| format!("{why} at {axis:?} wall, cell {i}: {here:?}"))?;
            let [low, inside] = grid.faces(i, axis);
            self.store(low, flow);
            self.store(inside, flow);
            self.store(grid.faces(i + offset, axis)[1], flow);
        }
        Ok(())
    }

    /// Check both walls against the interior flux, including each side's normal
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

    #[inline]
    pub fn balance(&self, [lo, hi]: [usize; 2]) -> Balance {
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

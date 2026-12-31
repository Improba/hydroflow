//! Reuse a cell update only for bit-identical stencils.
//!
//! Along a repeated axis bounded by walls, the transverse interior faces
//! all see the same pair of cells and zero bed differences. For positive
//! zero normal discharge the wall and interior results coincide (see
//! Sweep::still_transverse). In the other direction the whole line
//! repeats, including the boundary prescription and both bed limiters.
//! Before sharing the budget and Euler update, compare both wall fluxes to
//! the transverse interior flux bit for bit. All four faces of each copy
//! then supply identical operands. The same Manning coefficient gives the
//! same next state, preserving the invariant by induction. Open faces and
//! their volume sums always run in full grid order.

use super::state::{Axis, Grid, State};
use crate::Real;
use hydroflow_model::hydraulic::Boundary;

impl Grid<'_> {
    /// Establish the static part once, after dry projection and zone resolution.
    pub fn find_repetition(&self, state: &State, roughness: Option<&[Real]>) -> Option<Axis> {
        // A partition varies along one axis and breaks the wall pair on
        // the other. Even identical initial rows can then evolve differently.
        if [Axis::X, Axis::Y]
            .into_iter()
            .flat_map(|axis| self.sides(axis))
            .any(|side| matches!(side, Boundary::Partition { .. } | Boundary::Segments { .. }))
        {
            return None;
        }
        [Axis::Y, Axis::X].into_iter().find(|&axis| {
            let [low, high] = self.sides(axis);
            self.line(0, axis).1 > 1
                && matches!((low, high), (Boundary::Wall, Boundary::Wall))
                && axis.identical(self, self.bed)
                && roughness.is_none_or(|n| axis.identical(self, n))
                && axis.repeated_state(self, state)
        })
    }

    /// Keep the original blocks and visit only the first copy within them.
    pub fn representative_blocks(&self) -> impl Iterator<Item = impl Iterator<Item = usize>> {
        let (end, stride) = match self.repeated {
            Some(Axis::X) => (self.bed.len(), self.nx),
            Some(Axis::Y) => (self.nx, 1),
            None => (self.bed.len(), 1),
        };
        self.blocks()
            .take_while(move |block| block.start < end)
            .map(move |block| {
                (block.start.next_multiple_of(stride)..block.end.min(end)).step_by(stride)
            })
    }

    /// The first line contains the low wall and the first interior face.
    /// Include the last line to evaluate the high wall independently.
    pub fn face_cells(&self, normal: Axis) -> impl Iterator<Item = usize> {
        let step = |axis, len| {
            if self.repeated == Some(axis) {
                len - usize::from(axis == normal)
            } else {
                1
            }
        };
        let (dx, dy) = (step(Axis::X, self.nx), step(Axis::Y, self.ny));
        (0..self.ny).step_by(dy).flat_map(move |y| {
            let start = y * self.nx;
            (start..start + self.nx).step_by(dx)
        })
    }
}

impl Axis {
    /// The currently repeated state was proved equal across this axis.
    /// Check every representative again because tangent inflow can change it.
    pub fn positive_zero_normals(self, grid: &Grid, state: &State) -> bool {
        debug_assert_eq!(grid.repeated, Some(self));
        let q = match self {
            Self::X => &state.qx,
            Self::Y => &state.qy,
        };
        grid.representative_blocks()
            .flatten()
            .all(|i| q[i].to_bits() == 0)
    }

    fn identical(self, grid: &Grid, values: &[Real]) -> bool {
        match self {
            Self::X => values
                .chunks_exact(grid.nx)
                .all(|row| row.iter().all(|v| v.to_bits() == row[0].to_bits())),
            Self::Y => values[grid.nx..]
                .iter()
                .zip(values)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
        }
    }

    pub fn repeated_state(self, grid: &Grid, state: &State) -> bool {
        self.identical(grid, &state.h)
            && self.identical(grid, &state.qx)
            && self.identical(grid, &state.qy)
    }

    /// Publish full grids, including after a frictionless step.
    pub fn replicate(self, grid: &Grid, state: &mut State) {
        for field in [&mut state.h, &mut state.qx, &mut state.qy] {
            self.copy_lines(field, grid.nx, 0);
        }
    }

    /// The margin excludes the two walls on a transverse face array.
    pub fn copy_lines(self, field: &mut [Real], width: usize, margin: usize) {
        match self {
            Self::X => {
                for row in field.chunks_exact_mut(width) {
                    let value = row[margin];
                    row[margin + 1..width - margin].fill(value);
                }
            }
            Self::Y => {
                let end = field.len() - margin * width;
                let (first, rest) = field[margin * width..end].split_at_mut(width);
                for row in rest.chunks_exact_mut(width) {
                    row.copy_from_slice(first);
                }
            }
        }
    }
}

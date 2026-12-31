//! River sides that act as walls: an inlet without discharge, or ground above it.

use hydroflow_model::hydraulic::Boundary;

use super::super::state::{Axis, Grid};

/// A side of a cell, the high one if true.
pub(super) type Place = (Axis, bool, usize);

/// Side of the domain beside a cell and the position along it.
pub(super) fn place(grid: &Grid, (axis, high, cell): Place) -> (usize, usize) {
    let along = match axis {
        Axis::X => cell / grid.nx,
        Axis::Y => cell % grid.nx,
    };
    (2 * axis as usize + usize::from(high), along)
}

pub(super) struct Shut {
    flags: [Vec<bool>; 4],
    list: Vec<Place>,
}

impl Shut {
    pub fn new(grid: &Grid) -> Self {
        Self {
            flags: [grid.ny, grid.ny, grid.nx, grid.nx].map(|n| vec![false; n]),
            list: vec![],
        }
    }

    pub fn add(&mut self, grid: &Grid, at: Place) {
        let (side, along) = place(grid, at);
        self.flags[side][along] = true;
        self.list.push(at);
    }

    /// Open all sides again and give those that were shut.
    pub fn drain(&mut self, grid: &Grid) -> Vec<Place> {
        for &at in &self.list {
            let (side, along) = place(grid, at);
            self.flags[side][along] = false;
        }
        std::mem::take(&mut self.list)
    }

    /// Condition that holds for now.
    pub fn boundary<'a>(&self, grid: &Grid<'a>, at: Place) -> &'a Boundary {
        let (side, along) = place(grid, at);
        if self.flags[side][along] {
            return &Boundary::Wall;
        }
        let (axis, high, cell) = at;
        grid.boundary(axis, high, cell)
    }
}

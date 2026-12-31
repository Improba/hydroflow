//! River sides that act as walls: an inlet without discharge, or ground above it.
//! Those that let almost nothing through come close to one without a jump.

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::state::{Axis, Grid},
    face::Face,
    profile::Profile,
};
use crate::Real;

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
    /// How far each side is open, from zero for a wall to one.
    gaps: [Vec<Real>; 4],
    list: Vec<Place>,
}

impl Shut {
    pub fn new(grid: &Grid) -> Self {
        Self {
            gaps: [grid.ny, grid.ny, grid.nx, grid.nx].map(|n| vec![1.0; n]),
            list: vec![],
        }
    }

    pub fn add(&mut self, grid: &Grid, at: Place, gap: Real) {
        let (side, along) = place(grid, at);
        self.gaps[side][along] = gap;
        self.list.push(at);
    }

    /// Open all sides again and give those that were shut.
    pub fn drain(&mut self, grid: &Grid) -> Vec<Place> {
        for &at in &self.list {
            let (side, along) = place(grid, at);
            self.gaps[side][along] = 1.0;
        }
        std::mem::take(&mut self.list)
    }

    pub fn gap(&self, grid: &Grid, at: Place) -> Real {
        let (side, along) = place(grid, at);
        self.gaps[side][along]
    }

    /// Condition that holds for now, a wall if the side is almost one.
    pub fn boundary<'a>(&self, grid: &Grid<'a>, at: Place) -> &'a Boundary {
        if self.gap(grid, at) < 1.0 {
            return &Boundary::Wall;
        }
        let (axis, high, cell) = at;
        grid.boundary(axis, high, cell)
    }
}

/// Between the profile beside a wall and the flat one beside an open side.
pub(super) fn flatten(beside_wall: Profile, gap: Real) -> Profile {
    if gap == 0.0 {
        return beside_wall;
    }
    let share = 1.0 - gap;
    Profile {
        half: beside_wall.half.map(|v| share * v),
        rest: 1.0 - share * (1.0 - beside_wall.rest),
    }
}

/// Between the flux at a wall and the open one, which keeps all of its mass.
pub(super) fn blend(wall: Face, open: Face, gap: Real) -> Face {
    if gap == 0.0 {
        return wall;
    }
    let mut out = open;
    for k in 1..3 {
        out[k] = gap * open[k] + (1.0 - gap) * wall[k];
    }
    out
}

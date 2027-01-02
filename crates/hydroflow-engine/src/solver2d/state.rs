use std::ops::Range;

use hydroflow_model::hydraulic::{Boundaries, Boundary, HydraulicStudy};

use super::active::Active;
use crate::Real;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    pub h: Real,
    pub qx: Real,
    pub qy: Real,
}

impl Cell {
    /// Retain the mass of inactive cells. Validate before projection.
    pub fn project(mut self, dry_depth: Real) -> Self {
        if self.h <= dry_depth {
            self.qx = 0.0;
            self.qy = 0.0;
        }
        self
    }

    pub fn velocity(self, dry_depth: Real) -> (Real, Real) {
        if self.h > dry_depth {
            (self.qx / self.h, self.qy / self.h)
        } else {
            (0.0, 0.0)
        }
    }

    pub fn mirror(self, axis: Axis) -> Self {
        match axis {
            Axis::X => Self {
                qx: -self.qx,
                ..self
            },
            Axis::Y => Self {
                qy: -self.qy,
                ..self
            },
        }
    }
}

#[derive(Clone)]
pub(super) struct State {
    pub h: Vec<Real>,
    pub qx: Vec<Real>,
    pub qy: Vec<Real>,
}

impl State {
    pub fn initial(input: &HydraulicStudy) -> Self {
        let mut state = Self {
            h: input.h.clone(),
            qx: input.qx.clone(),
            qy: input.qy.clone(),
        };
        for i in Grid::new(input).blocks().flatten() {
            state.set(i, state.cell(i), input.dry_depth);
        }
        state
    }

    pub fn set(&mut self, i: usize, cell: Cell, dry_depth: Real) {
        let cell = cell.project(dry_depth);
        self.h[i] = cell.h;
        self.qx[i] = cell.qx;
        self.qy[i] = cell.qy;
    }

    pub fn fields(&self) -> [&[Real]; 3] {
        [&self.h, &self.qx, &self.qy]
    }

    pub fn cell(&self, i: usize) -> Cell {
        Cell {
            h: self.h[i],
            qx: self.qx[i],
            qy: self.qy[i],
        }
    }
}

pub(super) struct Grid<'a> {
    pub repeated: Option<Axis>,
    pub active: Option<Active>,
    pub dry_depth: Real,
    pub gravity: Real,
    pub nx: usize,
    pub ny: usize,
    pub dx: Real,
    pub dy: Real,
    pub bed: &'a [Real],
    pub boundaries: Option<&'a Boundaries>,
}

impl<'a> Grid<'a> {
    pub fn new(input: &'a HydraulicStudy) -> Self {
        Self {
            repeated: None,
            active: None,
            dry_depth: input.dry_depth,
            gravity: input.gravity,
            nx: input.nx,
            ny: input.ny,
            dx: input.dx,
            dy: input.dy,
            bed: &input.bed,
            boundaries: input.boundaries.as_ref(),
        }
    }

    pub fn sides(&self, axis: Axis) -> [&'a Boundary; 2] {
        match (self.boundaries, axis) {
            (Some(b), Axis::X) => [&b.west, &b.east],
            (Some(b), Axis::Y) => [&b.south, &b.north],
            (None, _) => [&Boundary::Wall; 2],
        }
    }

    /// Resolve an exterior face in the same southwest-first order as the bed.
    pub fn boundary(&self, axis: Axis, high: bool, cell: usize) -> &'a Boundary {
        match self.sides(axis)[high as usize] {
            Boundary::Partition { outflow } => {
                let along = match axis {
                    Axis::X => cell / self.nx,
                    Axis::Y => cell % self.nx,
                };
                if outflow[along] {
                    &Boundary::Outflow
                } else {
                    &Boundary::Wall
                }
            }
            side @ Boundary::Segments { parts, .. } => {
                let along = match axis {
                    Axis::X => cell / self.nx,
                    Axis::Y => cell % self.nx,
                };
                &parts[side.part_at(along)]
            }
            side => side,
        }
    }

    pub const BLOCK: usize = 256;

    pub fn blocks(&self) -> impl Iterator<Item = Range<usize>> {
        let block = Self::BLOCK;
        let n = self.bed.len();
        (0..n)
            .step_by(block)
            .map(move |start| start..(start + block).min(n))
    }

    /// Position, line length and stride in the chosen direction.
    pub fn line(&self, i: usize, axis: Axis) -> (usize, usize, usize) {
        match axis {
            Axis::X => (i % self.nx, self.nx, 1),
            Axis::Y => (i / self.nx, self.ny, self.nx),
        }
    }

    /// Low and high face indices in the staggered face arrays.
    pub fn faces(&self, i: usize, axis: Axis) -> [usize; 2] {
        match axis {
            Axis::X => {
                let west = i + i / self.nx;
                [west, west + 1]
            }
            Axis::Y => [i, i + self.nx],
        }
    }
}

//! What the open sides read from the flow and store in it.

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::{
        boundary::calm,
        flux::Flux,
        reconstruction::minmod,
        state::{Axis, Cell, Grid},
    },
    edges::bed_rise,
    face::{Face, reach},
    flow::Flow,
    ramp::across,
    shut::{Place, place},
};
use crate::Real;

impl Flow {
    /// Turn these faces into walls, with their mirrored bed, until the next call.
    pub fn shut(&mut self, grid: &Grid, faces: impl Iterator<Item = (Place, Real)>) {
        for (axis, _, cell) in self.shut.drain(grid) {
            self.rise[cell][axis as usize] = bed_rise(grid, cell, axis);
        }
        for (at, gap) in faces {
            self.shut.add(grid, at, gap);
            self.rise[at.2][at.0 as usize] *= gap;
        }
    }

    /// Water beside an open face, with the rise that pushes on its cell.
    pub fn open_face(&self, grid: &Grid, i: usize, axis: Axis, high: bool) -> (Cell, Real) {
        let p = self.points[i];
        let cell = Cell {
            h: p[0],
            qx: p[0] * p[2],
            qy: p[0] * p[3],
        };
        (cell, self.edge_rise(grid, i, axis, high))
    }

    /// Rise of the water over the last half cell, no more than its bed. The face
    /// behind the cell already pushes with a part of the level difference.
    pub fn edge_rise(&self, grid: &Grid, i: usize, axis: Axis, high: bool) -> Real {
        let (_, len, stride) = grid.line(i, axis);
        if len == 1 {
            return 0.0;
        }
        let inward = if high { i - stride } else { i + stride };
        let side = self.edge(grid, i, axis, high);
        // Ground that falls towards a free side goes on falling past it. A push
        // bounded by the level would let uniform flow drift to another depth.
        let boundary = self.shut.boundary(grid, (axis, high, i));
        if matches!(boundary, Boundary::Outflow | Boundary::NormalDepth { .. }) && side.rise < 0.0 {
            return side.rise;
        }
        let behind = self.edge(grid, inward, axis, high);
        let ahead = self.edge(grid, i, axis, !high);
        let whole = self.points[i][1] - self.points[inward][1];
        let pushed = minmod(
            side.rise,
            ahead.part(&behind) * (ahead.at[1] - behind.at[1]),
        );
        let dz = grid.bed[inward] - grid.bed[i];
        let push = reach(self.points[i][0], self.points[inward][0], dz)
            * minmod(side.rise, whole - pushed);
        if matches!(boundary, Boundary::RiverLevel { .. }) {
            return calm(push, side.rise);
        }
        push
    }

    /// Vertical momentum crosses an open side with the velocity of its cell.
    pub fn store_open(&mut self, grid: &Grid, axis: Axis, face: usize, flow: Flux) {
        let nx = grid.nx;
        let (side, along, cell) = match axis {
            Axis::X => {
                let (j, i) = (face / (nx + 1), face % (nx + 1));
                (usize::from(i > 0), j, j * nx + i.min(nx - 1))
            }
            Axis::Y => {
                let (j, i) = (face / nx, face % nx);
                (2 + usize::from(j > 0), i, j.min(grid.ny - 1) * nx + i)
            }
        };
        self.sides[side][along] = across(flow, self.points[cell][4]);
    }

    /// Flux stored at an open side, and the vertical velocity of its cell.
    pub fn crossing(&self, grid: &Grid, at: Place) -> (Face, Real) {
        let (side, along) = place(grid, at);
        (self.sides[side][along], self.points[at.2][4])
    }
}

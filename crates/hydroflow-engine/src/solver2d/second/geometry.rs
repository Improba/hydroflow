//! Corners, neighbours and centred slopes of a cell.
//!
//! Pressure fields live on a padded grid of `nx + 3` by `ny + 3` points, where
//! every cell and corner has all its neighbours. A cell has the place of its
//! south-west corner.

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::state::{Axis, Grid},
    flow::Row,
};
use crate::Real;

/// Points in a padded row.
pub(super) fn width(grid: &Grid) -> usize {
    grid.nx + 3
}

/// Place of a cell or corner on the padded grid.
pub(super) fn place(grid: &Grid, i: usize, j: usize) -> usize {
    (j + 1) * width(grid) + i + 1
}

/// Neighbours west, east, south and north. A side returns the cell itself.
pub(super) fn neighbours(grid: &Grid, i: usize, j: usize) -> [usize; 4] {
    let c = j * grid.nx + i;
    [
        if i > 0 { c - 1 } else { c },
        if i + 1 < grid.nx { c + 1 } else { c },
        if j > 0 { c - grid.nx } else { c },
        if j + 1 < grid.ny { c + grid.nx } else { c },
    ]
}

/// Mean vertical velocity implied by the horizontal motion over a sloping bed.
pub(super) fn kinematic(
    grid: &Grid,
    slopes: &[[Real; 2]],
    rows: &[Row],
    i: usize,
    j: usize,
) -> Real {
    let c = j * grid.nx + i;
    let [h, qx, qy, _] = rows[c];
    if h <= grid.dry_depth {
        return 0.0;
    }
    let n = neighbours(grid, i, j);
    let speed = |k: usize, high: bool| {
        let (o, axis) = (n[2 * k + usize::from(high)], [Axis::X, Axis::Y][k]);
        if o == c {
            // Nothing crosses a wall. Water passes an open side unchanged.
            return if matches!(grid.boundary(axis, high, c), Boundary::Wall) {
                -rows[c][1 + k] / h
            } else {
                rows[c][1 + k] / h
            };
        }
        if rows[o][0] > grid.dry_depth {
            rows[o][1 + k] / rows[o][0]
        } else {
            rows[c][1 + k] / h
        }
    };
    let (rx, ry) = (0.5 / grid.dx, 0.5 / grid.dy);
    let spread = (speed(0, true) - speed(0, false)) * rx + (speed(1, true) - speed(1, false)) * ry;
    let [bx, by] = slopes[c];
    -0.5 * h * spread + (qx * bx + qy * by) / h
}

/// Centred bed slope. The bed is level across a wall and goes on past an open side.
pub(super) fn bed_slope(grid: &Grid, i: usize, j: usize) -> [Real; 2] {
    let (c, n) = (j * grid.nx + i, neighbours(grid, i, j));
    let along = |axis: Axis, size: Real| {
        let [low, high] = [n[2 * axis as usize], n[2 * axis as usize + 1]];
        let open =
            |o: usize, high| o == c && !matches!(grid.boundary(axis, high, c), Boundary::Wall);
        let width = if open(low, false) || open(high, true) {
            size
        } else {
            2.0 * size
        };
        (grid.bed[high] - grid.bed[low]) / width
    };
    [along(Axis::X, grid.dx), along(Axis::Y, grid.dy)]
}

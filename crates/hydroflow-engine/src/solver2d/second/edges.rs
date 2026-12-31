//! Slopes and bed differences of cells that may lie beside a side of the domain.

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::{
        reconstruction::minmod,
        state::{Axis, Grid},
    },
    flow::Point,
    profile::{Profile, inner, limited},
};
use crate::Real;

pub(super) fn seam(grid: &Grid, axis: Axis) -> Real {
    match grid.sides(axis)[1] {
        Boundary::Periodic { bed_offset_m } => *bed_offset_m,
        _ => 0.0,
    }
}

/// Slopes of a cell. The caller says which condition holds at each side of the domain.
pub(super) fn slope<'a>(
    grid: &Grid,
    points: &[Point],
    c: usize,
    axis: Axis,
    thin: Real,
    mut boundary: impl FnMut(bool) -> &'a Boundary,
) -> Profile {
    let p = points[c];
    let (pos, len, stride) = grid.line(c, axis);
    let a = axis as usize;
    let mut open = false;
    let mut side = |high: bool| -> Point {
        if (high && pos + 1 < len) || (!high && pos > 0) {
            return points[if high { c + stride } else { c - stride }];
        }
        match boundary(high) {
            Boundary::Wall => {
                let mut mirror = p;
                mirror[2 + a] = -p[2 + a];
                mirror
            }
            Boundary::Periodic { .. } => {
                let shift = seam(grid, axis);
                let mut q = points[if high {
                    c - pos * stride
                } else {
                    c + (len - 1) * stride
                }];
                q[1] += if high { shift } else { -shift };
                q
            }
            _ => {
                open = true;
                p
            }
        }
    };
    let (low, high) = (side(false), side(true));
    // Prescribed values hold at the centre of the cell beside an open side.
    if open {
        return Profile::FLAT;
    }
    inner(&p, &low, &high, thin)
}

/// Changes of the bed towards a cell and away from it. The bed is mirrored at a
/// wall. It goes on past an open side as far as the next cells inside agree: a
/// step there is not a slope, and would push a film with its whole height.
fn changes(grid: &Grid, c: usize, axis: Axis) -> (Real, Real) {
    let (pos, len, stride) = grid.line(c, axis);
    let (z, shift) = (grid.bed, seam(grid, axis));
    let around = matches!(grid.sides(axis)[1], Boundary::Periodic { .. });
    let low = if pos > 0 {
        Some(z[c] - z[c - stride])
    } else {
        around.then(|| z[c] - z[c + (len - 1) * stride] + shift)
    };
    let high = if pos + 1 < len {
        Some(z[c + stride] - z[c])
    } else {
        around.then(|| z[c - pos * stride] - z[c] + shift)
    };
    let open = |high| !matches!(grid.boundary(axis, high, c), Boundary::Wall);
    match (low, high) {
        (Some(a), Some(b)) => (a, b),
        (None, Some(b)) if open(false) && len > 2 => (b, z[c + 2 * stride] - z[c + stride]),
        (Some(a), None) if open(true) && len > 2 => (z[c - stride] - z[c - 2 * stride], a),
        _ => (0.0, 0.0),
    }
}

/// Half the change of a smooth bed across a cell.
pub(super) fn bed_rise(grid: &Grid, c: usize, axis: Axis) -> Real {
    let (a, b) = changes(grid, c, axis);
    0.5 * minmod(a, b)
}

/// Slope of the bed seen by the pressure. A cliff beside a flat bed is not a slope,
/// and ground steeper than 45 degrees counts as 45: one pressure per column has no
/// meaning along a wall.
pub(super) fn bed_slope(grid: &Grid, c: usize) -> [Real; 2] {
    let along = |axis: Axis, size: Real| {
        let (a, b) = changes(grid, c, axis);
        Real::clamp(2.0 * limited(a, b) / size, -1.0, 1.0)
    };
    [along(Axis::X, grid.dx), along(Axis::Y, grid.dy)]
}

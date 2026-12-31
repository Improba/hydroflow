//! Slopes and bed differences of cells that may lie beside a side of the domain.

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::{
        reconstruction::minmod,
        state::{Axis, Grid},
    },
    flow::Point,
    mask::Mask,
    profile::{Profile, inner},
};
use crate::Real;

pub(super) fn seam(grid: &Grid, axis: Axis) -> Real {
    match grid.sides(axis)[1] {
        Boundary::Periodic { bed_offset_m } => *bed_offset_m,
        _ => 0.0,
    }
}

pub(super) fn slope(grid: &Grid, points: &[Point], c: usize, axis: Axis, thin: Real) -> Profile {
    let p = points[c];
    let (pos, len, stride) = grid.line(c, axis);
    let a = axis as usize;
    let mut open = false;
    let mut side = |high: bool| -> Point {
        if (high && pos + 1 < len) || (!high && pos > 0) {
            return points[if high { c + stride } else { c - stride }];
        }
        match grid.boundary(axis, high, c) {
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

/// Cells beside a river or a level, or an empty set when there are none.
pub(super) fn fed(grid: &Grid) -> Mask {
    let river = |axis| {
        grid.sides(axis)
            .iter()
            .any(|side| side.parts().iter().any(Boundary::is_river))
    };
    if !river(Axis::X) && !river(Axis::Y) {
        return Mask::default();
    }
    Mask::from_fn(grid.nx, grid.ny, |c| {
        [Axis::X, Axis::Y].into_iter().any(|axis| {
            let (pos, len, _) = grid.line(c, axis);
            [(false, 0), (true, len - 1)]
                .into_iter()
                .any(|(high, end)| {
                    pos == end
                        && matches!(
                            grid.boundary(axis, high, c),
                            Boundary::RiverInflow { .. } | Boundary::RiverLevel { .. }
                        )
                })
        })
    })
}

/// Half the change of a smooth bed across a cell. The bed is mirrored at a wall. It
/// goes on past an open side as far as the next cells inside agree: a step there
/// is not a slope, and would push a film with its whole height.
pub(super) fn bed_rise(grid: &Grid, c: usize, axis: Axis) -> Real {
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
    let (a, b) = match (low, high) {
        (Some(a), Some(b)) => (a, b),
        (None, Some(b)) if open(false) && len > 2 => (b, z[c + 2 * stride] - z[c + stride]),
        (Some(a), None) if open(true) && len > 2 => (z[c - stride] - z[c - 2 * stride], a),
        _ => return 0.0,
    };
    0.5 * minmod(a, b)
}

//! Cells that a river or a level can wet from outside.

use hydroflow_model::hydraulic::Boundary;

use super::{
    super::state::{Axis, Grid},
    mask::Mask,
};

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

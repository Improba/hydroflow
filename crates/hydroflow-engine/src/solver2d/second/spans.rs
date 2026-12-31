//! Columns of each row that may hold water. Everything outside is exactly zero.

use std::ops::Range;

use hydroflow_model::hydraulic::Boundary;

use super::super::state::{Axis, Grid};

pub(super) type Span = Range<usize>;

pub(super) fn join(a: &Span, b: &Span) -> Span {
    match (a.is_empty(), b.is_empty()) {
        (true, _) => b.clone(),
        (_, true) => a.clone(),
        _ => a.start.min(b.start)..a.end.max(b.end),
    }
}

pub(super) fn widen(a: &Span, len: usize) -> Span {
    if a.is_empty() {
        0..0
    } else {
        a.start.saturating_sub(1)..(a.end + 1).min(len)
    }
}

/// Union of a row's columns with those of its two neighbours.
pub(super) fn around(rows: &[Span], j: usize, centre: Span) -> Span {
    let mut all = centre;
    if j > 0 {
        all = join(&all, &rows[j - 1]);
    }
    if j + 1 < rows.len() {
        all = join(&all, &rows[j + 1]);
    }
    all
}

/// Union of two sets of rows.
pub(super) fn merge(a: &[Span], b: &[Span]) -> Vec<Span> {
    a.iter().zip(b).map(|(a, b)| join(a, b)).collect()
}

/// Columns of each row that water can enter from a side when all is dry.
pub(super) fn fed(grid: &Grid) -> Vec<Span> {
    let enters = |axis, high, cell| {
        matches!(
            grid.boundary(axis, high, cell),
            Boundary::RiverInflow { .. } | Boundary::RiverLevel { .. }
        )
    };
    (0..grid.ny)
        .map(|j| {
            let row = |i| j * grid.nx + i;
            let opens = |i: &usize| {
                (*i == 0 && enters(Axis::X, false, row(0)))
                    || (*i + 1 == grid.nx && enters(Axis::X, true, row(*i)))
                    || (j == 0 && enters(Axis::Y, false, row(*i)))
                    || (j + 1 == grid.ny && enters(Axis::Y, true, row(*i)))
            };
            let first = (0..grid.nx).find(opens);
            let last = (0..grid.nx).rfind(opens);
            first.map_or(0..0, |first| first..last.unwrap_or(first) + 1)
        })
        .collect()
}

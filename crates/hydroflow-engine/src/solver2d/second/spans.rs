//! Columns of each row that may hold water. Everything outside is exactly zero.

use std::ops::Range;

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

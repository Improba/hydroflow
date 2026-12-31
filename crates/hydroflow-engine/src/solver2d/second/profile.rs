//! Limited profiles inside a cell.

use super::flow::Point;
use crate::Real;

/// Monotonised central difference. It keeps face depths nonnegative.
#[inline(always)]
pub(super) fn limited(a: Real, b: Real) -> Real {
    let least = if a.abs() < b.abs() { a.abs() } else { b.abs() };
    let mean = 0.25 * (a + b).abs();
    let size = 2.0 * if least < mean { least } else { mean };
    if a * b > 0.0 { size.copysign(a) } else { 0.0 }
}

/// Slopes of a cell away from every side.
#[inline(always)]
pub(super) fn inner(p: &Point, low: &Point, high: &Point, thin: Real) -> Option<Point> {
    if low[0] < thin || high[0] < thin {
        return None;
    }
    let mut s = [0.0; 5];
    for k in 0..5 {
        s[k] = limited(p[k] - low[k], high[k] - p[k]);
    }
    Some(s)
}

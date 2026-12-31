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
///
/// Level and bed are limited, and the depth follows from them. Limiting the
/// depth instead can put the bed of a face above both cells: water then meets
/// a sill that the terrain does not have.
#[inline(always)]
pub(super) fn inner(p: &Point, low: &Point, high: &Point, thin: Real) -> Option<Point> {
    if low[0] < thin || high[0] < thin {
        return None;
    }
    let mut s = [0.0; 5];
    for k in 1..5 {
        s[k] = limited(p[k] - low[k], high[k] - p[k]);
    }
    let bed = |q: &Point| q[1] - q[0];
    s[0] = s[1] - limited(bed(p) - bed(low), bed(high) - bed(p));
    let half = 0.5 * s[0];
    // The limiter often lands on the bound itself. Rounding must not decide.
    let within = |d: Real| half * d >= 0.0 && half.abs() <= 1.001 * d.abs();
    let small = half.abs() < 0.05 * p[0];
    let kept = small || within(high[0] - p[0]) && within(p[0] - low[0]);
    (kept && half.abs() < p[0]).then_some(s)
}

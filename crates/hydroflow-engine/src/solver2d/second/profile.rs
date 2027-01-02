//! Limited profiles inside a cell.

use super::flow::Point;
use crate::Real;

/// Shares of the depth that a face may leave the range of its neighbours by.
const SLACK: Real = 0.05;
/// How fast the profile then becomes flat. A slower fall keeps slopes on crests
/// of one cell, which raises the water above levees. A faster one changes nothing.
const FALL: Real = 6.0;

/// Change of the water from the centre of a cell to its high side, and the share
/// of the bed that this change leaves to the faces.
#[derive(Clone, Copy)]
pub(super) struct Profile {
    pub half: Point,
    pub rest: Real,
}

impl Profile {
    pub const FLAT: Self = Self {
        half: [0.0; 5],
        rest: 1.0,
    };
}

/// Half the monotonised central difference.
#[inline(always)]
pub(super) fn limited(a: Real, b: Real) -> Real {
    let least = if a.abs() < b.abs() { a.abs() } else { b.abs() };
    let mean = 0.25 * (a + b).abs();
    let size = if least < mean { least } else { mean };
    if a * b > 0.0 { size.copysign(a) } else { 0.0 }
}

/// Profile of a cell between two neighbours.
///
/// Level and bed are limited, and the depth follows from them. Limiting the
/// depth instead can put the bed of a face above both cells: water then meets
/// a sill that the terrain does not have. The whole profile shrinks where a
/// face depth would leave the range of its neighbours, and towards thin water.
/// It never switches, since rounding would then choose between two results.
#[inline(always)]
pub(super) fn inner(p: &Point, low: &Point, high: &Point, thin: Real) -> Profile {
    let least = p[0].min(low[0]).min(high[0]);
    if least <= thin {
        return Profile::FLAT;
    }
    let mut half = [0.0; 5];
    for k in 1..5 {
        half[k] = limited(p[k] - low[k], high[k] - p[k]);
    }
    let bed = |q: &Point| q[1] - q[0];
    half[0] = half[1] - limited(bed(p) - bed(low), bed(high) - bed(p));
    let (a, b) = (p[0] - low[0], high[0] - p[0]);
    let crest = (bed(p) - bed(low)).min(bed(p) - bed(high));
    let mut most = SLACK * p[0];
    if a * b > 0.0 && half[0] * a > 0.0 {
        most = most.max(a.abs().min(b.abs()));
    }
    let mut share = (least / thin - 1.0).min(1.0);
    // A crest that rises over both neighbours by its depth controls the flow. A
    // slope there would allow a second steady state with more water behind it.
    if 2.0 * crest > p[0] {
        share *= (2.0 - 2.0 * crest / p[0]).max(0.0);
    }
    if half[0].abs() > most {
        share *= (1.0 - FALL * (half[0].abs() / most - 1.0)).max(0.0);
    }
    Profile {
        half: half.map(|v| share * v),
        rest: 1.0 - share,
    }
}

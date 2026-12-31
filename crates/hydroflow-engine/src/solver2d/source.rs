//! Normal momentum corrections at an interior face (§5.4).

use super::reconstruction::{BedStep, Surface};
use crate::Real;

#[inline(always)]
pub(super) fn bed_force(
    gravity: Real,
    dry_depth: Real,
    bed: BedStep,
    surface: &Surface,
    left: Real,
    right: Real,
) -> [Real; 2] {
    let dl = surface.m;
    let dr = surface.m - bed.dz;
    // The *other* cell center controls each cap, independently of its trace. A step
    // beyond the slope of a cell only confines its water. Pushing with it would
    // accelerate water at the bottom of a hollow without end.
    let cap_l = if right > dry_depth {
        bed.beyond[0].min(dl - left)
    } else {
        dl - left
    }
    .max(0.0);
    let cap_r = if left > dry_depth {
        bed.beyond[1].min(dr - right)
    } else {
        dr - right
    }
    .max(0.0);
    [
        0.5 * gravity * (left + surface.left) * (dl - cap_l),
        0.5 * gravity * (right + surface.right) * (dr - cap_r),
    ]
}

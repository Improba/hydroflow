//! Normal momentum corrections at an interior face (§5.4).

use super::reconstruction::{BedStep, Surface};
use crate::Real;

/// Water above a face pushes with the whole slope from half the depth below.
const SHEET: Real = 2.0;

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
    let cap_l = cap(bed.beyond[0], dl - left, left, right, dry_depth);
    let cap_r = cap(bed.beyond[1], dr - right, right, left, dry_depth);
    [
        0.5 * gravity * (left + surface.left) * (dl - cap_l),
        0.5 * gravity * (right + surface.right) * (dr - cap_r),
    ]
}

/// Part of a rise that only confines the water of a cell instead of pushing it.
/// `hidden` is the height of the face above its surface. All of it confines beside a
/// dry *center*, whatever its trace. Water flows down the face as a sheet if it is
/// as deep above as below. A film must not push deep water with that slope, or it
/// gives it energy without end.
#[inline(always)]
fn cap(beyond: Real, hidden: Real, here: Real, there: Real, dry_depth: Real) -> Real {
    if there <= dry_depth || hidden <= 0.0 {
        return hidden.max(0.0);
    }
    let cap = beyond.min(hidden).max(0.0);
    let part = sheet(here, there);
    if part == 1.0 {
        cap
    } else {
        hidden - (hidden - cap) * part
    }
}

/// Part of the slope between two cells that carries a sheet, from the depth `here` below
/// the face and the depth `there` above it.
#[inline(always)]
pub(super) fn sheet(here: Real, there: Real) -> Real {
    if SHEET * there >= here {
        1.0
    } else {
        SHEET * there / here
    }
}

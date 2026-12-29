//! Normal momentum corrections on a face between two active cells (§5.4).

use super::reconstruction::{BedStep, Surface};
use crate::Real;

pub(super) fn bed_force(
    gravity: Real,
    bed: BedStep,
    surface: &Surface,
    left: Real,
    right: Real,
) -> [Real; 2] {
    let dl = surface.m;
    let dr = surface.m - bed.dz;
    let cap_l = bed.db.min(dl - left).max(0.0);
    let cap_r = (-bed.db).min(dr - right).max(0.0);
    [
        0.5 * gravity * (left + surface.left) * (dl - cap_l),
        0.5 * gravity * (right + surface.right) * (dr - cap_r),
    ]
}

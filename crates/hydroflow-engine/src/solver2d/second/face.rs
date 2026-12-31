//! HLLC flux between two reconstructed states, with dry-front speeds (sheet §1).

use super::{
    super::{reconstruction::minmod, state::Grid},
    flow::Point,
    profile::Profile,
};
use crate::Real;

/// Water beside a face. `rise` is the part of a smooth bed, from the centre of
/// the cell to the face, that the profile leaves out, and `rest` its share.
#[derive(Clone, Copy, Default)]
pub(super) struct Side {
    pub at: Point,
    pub rise: Real,
    pub rest: Real,
}

impl Side {
    /// Water of a cell at its low or high side.
    #[inline(always)]
    pub fn new(p: &Point, profile: &Profile, rise: Real, high: bool) -> Self {
        let sign = if high { 1.0 } else { -1.0 };
        Self {
            at: std::array::from_fn(|k| p[k] + sign * profile.half[k]),
            rise: sign * profile.rest * rise,
            rest: profile.rest,
        }
    }

    /// Part of a level difference at a face that this side takes from the other.
    #[inline(always)]
    pub fn part(&self, other: &Self) -> Real {
        let both = self.rest + other.rest;
        if both > 0.0 { self.rest / both } else { 0.0 }
    }
}

/// Share of a level difference that passes to water of depth `h` from water of
/// depth `other` on ground higher by `dz`. A film above a lake must not push it
/// like a full depth, nor by more than about its own depth. Nothing changes
/// between depths within a factor of two: a share that follows the depths there
/// makes uniform sheets unstable.
#[inline(always)]
pub(super) fn reach(h: Real, other: Real, dz: Real) -> Real {
    let delta = other + dz - h;
    if 2.0 * other >= h || delta <= 0.0 {
        return 1.0;
    }
    let lost = 1.0 - 2.0 * other / h;
    if delta < other {
        1.0 - delta / other * lost
    } else {
        (1.0 - lost).min(other / (lost * delta))
    }
}

/// Mass, normal momentum seen from the low and high cells, tangential
/// and vertical momentum.
pub(super) type Face = [Real; 5];

/// The two acoustic waves carry mass and normal momentum. The contact carries the rest.
#[inline(always)]
pub(super) fn flux(grid: &Grid, left: &Side, right: &Side, a: usize, fastest: &mut Real) -> Face {
    let (l, r) = (&left.at, &right.at);
    let g = grid.gravity;
    if l[0] <= 0.0 && r[0] <= 0.0 {
        return [0.0; 5];
    }
    let dz = (r[1] - r[0]) - (l[1] - l[0]);
    // Move the water along the bed that its profile leaves out, as far as the
    // levels ask for it.
    let delta = (r[0] - l[0]) + dz;
    let ahead = reach(l[0], r[0], dz) * minmod(left.rise, left.part(right) * delta);
    let back = reach(r[0], l[0], -dz) * minmod(right.rise, -right.part(left) * delta);
    // What remains is a step, which cuts the water below it.
    let step = (dz - ahead) + back;
    let (hl, hr) = (
        (l[0] - step.max(0.0)).max(0.0),
        (r[0] - (-step).max(0.0)).max(0.0),
    );
    let pl = 0.5 * g * (l[0] - hl) * (l[0] + hl) + g * l[0] * ahead;
    let pr = 0.5 * g * (r[0] - hr) * (r[0] + hr) + g * r[0] * back;
    let (ul, ur) = (l[2 + a], r[2 + a]);
    if hl <= 0.0 && hr <= 0.0 {
        // Ground above the water acts as a wall.
        for p in [l, r] {
            if p[0] > 0.0 {
                *fastest = fastest.max(p[2 + a].abs() + (g * p[0]).sqrt());
            }
        }
        return [0.0, pl, pr, 0.0, 0.0];
    }
    let (cl, cr) = ((g * hl).sqrt(), (g * hr).sqrt());
    let mut sl = (ul - cl).min(ur - cr).min(0.0);
    let mut sr = (ul + cl).max(ur + cr).max(0.0);
    // A front on dry ground runs at u + 2c, not u + c (Toro 2001). The change is
    // gradual, or rounding would choose between two speeds, and counts only what is
    // drier than the other side.
    let dry = |h: Real| ((10.0 * grid.dry_depth - h) / (9.0 * grid.dry_depth)).clamp(0.0, 1.0);
    if hl.min(hr) < 10.0 * grid.dry_depth {
        let (dl, dr) = (dry(hl), dry(hr));
        let (to_l, to_r) = ((dl - dr).max(0.0), (dr - dl).max(0.0));
        let kept = 1.0 - to_l - to_r;
        sl = kept * sl + to_r * (ul - cl).min(0.0) + to_l * (ur - 2.0 * cr).min(0.0);
        sr = kept * sr + to_r * (ul + 2.0 * cl).max(0.0) + to_l * (ur + cr).max(0.0);
    }
    let spread = sr - sl;
    if spread <= 0.0 {
        return [0.0, pl, pr, 0.0, 0.0];
    }
    let (ql, qr) = (hl * ul, hr * ur);
    let mass = (sr * ql - sl * qr + sl * sr * (hr - hl)) / spread;
    let normal = (sr * (ql * ul + 0.5 * g * hl * hl) - sl * (qr * ur + 0.5 * g * hr * hr)
        + sl * sr * (qr - ql))
        / spread;
    let up = if mass >= 0.0 { l } else { r };
    // A NaN would vanish in a maximum. Turn it into an infinite speed.
    let speed = sr.max(-sl);
    let sound = (mass + normal).is_finite();
    *fastest = fastest.max(if sound { speed } else { Real::INFINITY });
    [
        mass,
        normal + pl,
        normal + pr,
        mass * up[3 - a],
        mass * up[4],
    ]
}

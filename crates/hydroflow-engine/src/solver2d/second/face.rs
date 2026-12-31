//! HLLC flux between two reconstructed states, with dry-front speeds (sheet §1).

use super::{
    super::{reconstruction::minmod, state::Grid},
    flow::Point,
};
use crate::Real;

/// Water beside a face. With a flat profile it stands at the centre of its cell,
/// and `rise` is that of a smooth bed from there to the face.
#[derive(Clone, Copy, Default)]
pub(super) struct Side {
    pub at: Point,
    pub rise: Real,
    pub flat: bool,
}
impl Side {
    /// Water of a cell at its low or high side, from its slope if it has one.
    #[inline(always)]
    pub fn new(p: &Point, slope: &Option<Point>, rise: Real, high: bool) -> Self {
        let mut at = *p;
        let sign = if high { 1.0 } else { -1.0 };
        match slope {
            Some(s) => {
                for k in 0..5 {
                    at[k] += 0.5 * sign * s[k];
                }
                Self {
                    at,
                    rise: 0.0,
                    flat: false,
                }
            }
            None => Self {
                at,
                rise: sign * rise,
                flat: true,
            },
        }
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
    // Dry ground above the water acts as a wall.
    if (r[0] == 0.0 && dz >= l[0]) || (l[0] == 0.0 && -dz >= r[0]) {
        let still = |h: Real| 0.5 * g * h * h;
        for p in [l, r] {
            if p[0] > 0.0 {
                *fastest = fastest.max(p[2 + a].abs() + (g * p[0]).sqrt());
            }
        }
        return [0.0, still(l[0]), still(r[0]), 0.0, 0.0];
    }
    // Move the water of a flat profile along its bed to the face, as far as the
    // levels ask for it. Two flat sides share the difference.
    let delta = (r[0] - l[0]) + dz;
    let share = if left.flat && right.flat { 0.5 } else { 1.0 };
    let ahead = minmod(left.rise, share * delta);
    let back = minmod(right.rise, -share * delta);
    // What remains is a step, which cuts the water below it.
    let step = (dz - ahead) + back;
    let (hl, hr) = (
        (l[0] - step.max(0.0)).max(0.0),
        (r[0] - (-step).max(0.0)).max(0.0),
    );
    let pl = 0.5 * g * (l[0] - hl) * (l[0] + hl) + g * l[0] * ahead;
    let pr = 0.5 * g * (r[0] - hr) * (r[0] + hr) + g * r[0] * back;
    let (ul, ur) = (l[2 + a], r[2 + a]);
    let (cl, cr) = ((g * hl).sqrt(), (g * hr).sqrt());
    let mut sl = (ul - cl).min(ur - cr).min(0.0);
    let mut sr = (ul + cl).max(ur + cr).max(0.0);
    let (dry_l, dry_r) = (hl <= grid.dry_depth, hr <= grid.dry_depth);
    if dry_l != dry_r {
        // A front on dry ground runs at u + 2c, not u + c (Toro 2001).
        if dry_r {
            (sl, sr) = ((ul - cl).min(0.0), (ul + 2.0 * cl).max(0.0));
        } else {
            (sl, sr) = ((ur - 2.0 * cr).min(0.0), (ur + cr).max(0.0));
        }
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

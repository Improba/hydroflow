//! Face-local HLLC flux and HLL control (model §§5.3-5.4).

use super::{
    reconstruction::{BedStep, reconstruct},
    source::bed_force,
    state::{Axis, Cell},
};
use crate::Real;

#[derive(Clone, Copy, Debug)]
pub(super) struct Face {
    pub gravity: Real,
    pub dry_depth: Real,
    pub bed: BedStep,
}

impl Face {
    pub fn wall_flux(self, cell: Cell, axis: Axis, high: bool) -> Result<Flux, &'static str> {
        let mirror = cell.mirror(axis);
        let (left, right) = if high { (cell, mirror) } else { (mirror, cell) };
        flux::<true>(self, left, right, axis)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Flux {
    pub mass: Real,
    pub normal_left: Real,
    pub normal_right: Real,
    pub tangent: Real,
}

struct Trace {
    h: Real,
    u: Real,
    v: Real,
    c: Real,
}

impl Trace {
    fn new(cell: Cell, h: Real, axis: Axis, face: Face) -> Result<Self, &'static str> {
        // Any positive trace uses the center velocity, even if h <= dry_depth.
        let (x, y) = if h == 0.0 {
            (0.0, 0.0)
        } else {
            cell.velocity(face.dry_depth)
        };
        let (u, v) = match axis {
            Axis::X => (x, y),
            Axis::Y => (y, x),
        };
        let c = (face.gravity * h).sqrt();
        if !u.is_finite() || !v.is_finite() || !c.is_finite() || (h > 0.0 && c == 0.0) {
            return Err("unrepresentable trace velocity or celerity");
        }
        Ok(Self { h, u, v, c })
    }

    fn discharge(&self) -> Real {
        self.h * self.u
    }

    fn momentum_flux(&self, g: Real) -> Real {
        self.discharge() * self.u + 0.5 * g * self.h * self.h
    }
}

/// Normal points east or north from left to right. HLLC replaces only the
/// tangential HLL flux, so both modes share the same two acoustic waves.
#[inline(always)]
pub(super) fn flux<const HLLC: bool>(
    face: Face,
    left: Cell,
    right: Cell,
    normal: Axis,
) -> Result<Flux, &'static str> {
    let g = face.gravity;
    // An emergent step (§5.2) already includes the bed force. Use exact
    // dryness here to avoid erasing a positive layer below the cutoff.
    if (right.h == 0.0 && face.bed.dz >= left.h) || (left.h == 0.0 && -face.bed.dz >= right.h) {
        let [hit_l, hit_r] = impacts(face, left, right, normal, [0.0; 2])?;
        let normal_left = 0.5 * g * left.h * left.h + hit_l;
        let normal_right = 0.5 * g * right.h * right.h + hit_r;
        if !normal_left.is_finite() || !normal_right.is_finite() {
            return Err("nonfinite emergent step pressure");
        }
        return Ok(Flux {
            mass: 0.0,
            normal_left,
            normal_right,
            tangent: 0.0,
        });
    }
    let surface = reconstruct(face.bed, left.h, right.h)?;
    let l = Trace::new(left, surface.left, normal, face)?;
    let r = Trace::new(right, surface.right, normal, face)?;
    let sl = (l.u - l.c).min(r.u - r.c).min(0.0);
    let sr = (l.u + l.c).max(r.u + r.c).max(0.0);
    let spread = sr - sl;
    if !spread.is_finite() {
        return Err("nonfinite wave speed range");
    }

    let hll = |fl, fr, jump| {
        if spread == 0.0 {
            0.0
        } else {
            (sr * fl - sl * fr + sl * sr * jump) / spread
        }
    };
    let ql = l.discharge();
    let qr = r.discharge();
    let mass = hll(ql, qr, r.h - l.h);
    let momentum = hll(l.momentum_flux(g), r.momentum_flux(g), qr - ql);
    let tangent = if HLLC {
        mass * if mass >= 0.0 { l.v } else { r.v }
    } else {
        hll(ql * l.v, qr * r.v, r.h * r.v - l.h * l.v)
    };
    let [fl, fr] = bed_force(g, face.dry_depth, face.bed, &surface, left.h, right.h);
    let [hit_l, hit_r] = impacts(face, left, right, normal, [l.h, r.h])?;
    let normal_left = momentum + fl + hit_l;
    let normal_right = momentum + fr + hit_r;
    if !mass.is_finite()
        || !normal_left.is_finite()
        || !normal_right.is_finite()
        || !tangent.is_finite()
    {
        return Err("nonfinite numerical flux");
    }
    Ok(Flux {
        mass,
        normal_left,
        normal_right,
        tangent,
    })
}

/// Pressures beyond rest of water that meets or leaves a step too high for its head, as
/// at a wall (§5.4). Without them nothing damps a pool between its banks.
#[inline(always)]
fn impacts(
    face: Face,
    left: Cell,
    right: Cell,
    normal: Axis,
    over: [Real; 2],
) -> Result<[Real; 2], &'static str> {
    let g = face.gravity;
    let impact = |cell: Cell, toward: Real, rise: Real, over: Real| {
        if rise <= 0.0 || cell.h >= rise || cell.h == 0.0 {
            return Ok(0.0);
        }
        let trace = Trace::new(cell, cell.h, normal, face)?;
        let u = toward * trace.u;
        if cell.h + 0.5 * u * u / g >= rise {
            return Ok(0.0);
        }
        if u >= 0.0 {
            return Ok((cell.h - over) * u * (2.0 * u + trace.c));
        }
        // Exact depth at a wall that water leaves: h (1 + u / 2c)², or none.
        let left = (1.0 + 0.5 * u / trace.c).max(0.0).powi(4);
        Ok(0.5 * g * (cell.h - over) * cell.h * (left - 1.0))
    };
    Ok([
        impact(left, 1.0, face.bed.dz, over[0])?,
        impact(right, -1.0, -face.bed.dz, over[1])?,
    ])
}

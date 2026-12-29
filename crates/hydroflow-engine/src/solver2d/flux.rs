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
    pub bed: BedStep,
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
    fn new(cell: Cell, h: Real, axis: Axis, g: Real) -> Result<Self, &'static str> {
        // Cell centers are wet. A bed step can still expose a dry trace.
        let (qn, qt) = match axis {
            Axis::X => (cell.qx, cell.qy),
            Axis::Y => (cell.qy, cell.qx),
        };
        let (u, v) = if h == 0.0 {
            (0.0, 0.0)
        } else {
            (qn / cell.h, qt / cell.h)
        };
        let c = (g * h).sqrt();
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
pub(super) fn flux<const HLLC: bool>(
    face: Face,
    left: Cell,
    right: Cell,
    normal: Axis,
) -> Result<Flux, &'static str> {
    let g = face.gravity;
    let surface = reconstruct(face.bed, left.h, right.h)?;
    let l = Trace::new(left, surface.left, normal, g)?;
    let r = Trace::new(right, surface.right, normal, g)?;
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
    let [fl, fr] = bed_force(g, face.bed, &surface, left.h, right.h);
    let normal_left = momentum + fl;
    let normal_right = momentum + fr;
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

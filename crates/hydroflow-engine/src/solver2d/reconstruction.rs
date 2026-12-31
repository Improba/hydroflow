//! Limited bed differences and Xia surface reconstruction (model §§5.1-5.2).

use super::state::{Axis, Grid};
use crate::Real;
use hydroflow_model::hydraulic::Boundary;

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct BedStep {
    pub dz: Real,
    pub db: Real,
}

pub(super) fn minmod(a: Real, b: Real) -> Real {
    if a.is_sign_positive() != b.is_sign_positive() {
        0.0
    } else if a.abs() < b.abs() {
        a
    } else {
        b
    }
}

/// Indexed by the cell on the low side of each face. Walls have no jump.
pub(super) struct BedSteps {
    dz: Vec<Real>,
    db: Vec<Real>,
}

impl BedSteps {
    pub fn new(grid: &Grid, axis: Axis) -> Result<Self, String> {
        let z = grid.bed;
        let offset = match grid.sides(axis)[1] {
            Boundary::Periodic { bed_offset_m } => Some(*bed_offset_m),
            _ => None,
        };
        let mut dz = vec![0.0; z.len()];
        let mut db = vec![0.0; z.len()];
        for i in grid.blocks().flatten() {
            let (pos, len, stride) = grid.line(i, axis);
            dz[i] = if pos + 1 < len {
                z[i + stride] - z[i]
            } else if let Some(shift) = offset {
                // Add the high side's offset after taking the elevation difference.
                (z[i - pos * stride] - z[i]) + shift
            } else {
                0.0
            };
            if !dz[i].is_finite() {
                return Err(format!("nonfinite bed step at cell {i}, axis {axis:?}"));
            }
        }
        for i in grid.blocks().flatten() {
            let (pos, len, stride) = grid.line(i, axis);
            if pos + 1 < len || offset.is_some() {
                // Across a seam, both limiters see the same shifted difference.
                let prev = if pos > 0 {
                    dz[i - stride]
                } else if offset.is_some() {
                    dz[i + (len - 1) * stride]
                } else {
                    dz[i]
                };
                let next = if pos + 1 == len {
                    dz[i - pos * stride]
                } else if pos + 2 == len && offset.is_none() {
                    dz[i]
                } else {
                    dz[i + stride]
                };
                db[i] = dz[i] - (minmod(prev, dz[i]) + minmod(dz[i], next)) / 2.0;
                if !db[i].is_finite() {
                    return Err(format!("nonfinite bed jump at cell {i}, axis {axis:?}"));
                }
            }
        }
        Ok(Self { dz, db })
    }

    pub fn get(&self, i: usize) -> BedStep {
        BedStep {
            dz: self.dz[i],
            db: self.db[i],
        }
    }
}

pub(super) struct Surface {
    pub left: Real,
    pub right: Real,
    pub m: Real,
}

#[inline(always)]
pub(super) fn reconstruct(bed: BedStep, left: Real, right: Real) -> Result<Surface, &'static str> {
    let BedStep { dz, db } = bed;
    let delta = right - left + dz;
    let slope = dz - db;
    if !delta.is_finite() || !slope.is_finite() {
        return Err("nonfinite surface difference");
    }
    let rise_l = slope.min(delta).max(0.0);
    let rise_r = (-slope).min(-delta).max(0.0);
    let m = rise_l.max(dz + rise_r);
    let cut_l = m - rise_l;
    let cut_r = m - dz - rise_r;
    if !cut_l.is_finite() || !cut_r.is_finite() {
        return Err("nonfinite surface reconstruction");
    }
    Ok(Surface {
        left: (left - cut_l).max(0.0),
        right: (right - cut_r).max(0.0),
        m,
    })
}

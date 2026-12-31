//! Discharge of a river shared among the faces of its inlet (§6.3).

use hydroflow_model::hydraulic::HydraulicStudy;

use super::{OpenFace, river::critical_depth};
use crate::Real;

/// Faces of one inlet, with what never changes about their cells.
pub(super) struct River {
    pub part: usize,
    pub slots: Vec<usize>,
    width: Real,
    /// Bed above the lowest cell, then the same in ascending order.
    bed: Vec<Real>,
    sorted: Vec<Real>,
    /// Inverse of the roughness.
    ease: Vec<Real>,
}

impl River {
    pub fn new(study: &HydraulicStudy, part: usize, slots: Vec<usize>, faces: &[OpenFace]) -> Self {
        let cells = || slots.iter().map(|&slot| faces[slot].cell);
        let low = cells()
            .map(|i| study.bed[i])
            .fold(Real::INFINITY, Real::min);
        let bed: Vec<_> = cells().map(|i| study.bed[i] - low).collect();
        let mut sorted = bed.clone();
        sorted.sort_unstable_by(Real::total_cmp);
        let mut ease: Vec<_> = cells().map(|i| 1.0 / study.roughness_at(i)).collect();
        if ease.iter().any(|e| !e.is_finite()) {
            // Conveyance needs friction everywhere. Depth alone shares the rest.
            ease.fill(1.0);
        }
        Self {
            part,
            width: slots.first().map_or(1.0, |&slot| faces[slot].width),
            slots,
            bed,
            sorted,
            ease,
        }
    }

    /// Level that holds as much water above the bed as the cells do now. Unlike
    /// the highest cell level, a film on a bank hardly moves it.
    fn still(&self, depths: Real) -> Real {
        let mut below = 0.0;
        for (count, (i, &bed)) in (1..).zip(self.sorted.iter().enumerate()) {
            below += bed;
            let level = (depths + below) / Real::from(count);
            if self.sorted.get(i + 1).is_none_or(|&next| level <= next) {
                return level;
            }
        }
        0.0
    }

    /// Level at which critical flow over the whole segment carries `q`, in m²/s
    /// summed over the faces. The sum of powers 3/2 is convex, so Newton comes
    /// down from the level of a single cell that carries everything.
    fn critical(&self, g: Real, q: Real) -> Real {
        let mut level = critical_depth(g, q);
        for _ in 0..60 {
            let (mut flow, mut slope) = (0.0, 0.0);
            for &bed in self.sorted.iter().take_while(|&&bed| bed < level) {
                let c = (g * (level - bed)).sqrt();
                flow += (level - bed) * c;
                slope += 1.5 * c;
            }
            let step = (flow - q) / slope;
            if step <= 1e-12 * level {
                break;
            }
            level -= step;
        }
        level
    }

    /// Unit discharge of each face, summing to the total of the river.
    pub fn share(&self, g: Real, total: Real, depths: Real, units: &mut Vec<Real>) {
        units.clear();
        let q = total / self.width;
        if q <= 0.0 {
            units.resize(self.bed.len(), 0.0);
            return;
        }
        let level = self.still(depths).max(self.critical(g, q));
        let mut sum: Real = 0.0;
        // The power 5/3 of a depth can be lost where the discharge is not.
        for scale in [1.0, 1.0 / level] {
            units.clear();
            units.extend(self.bed.iter().zip(&self.ease).map(|(&bed, &ease)| {
                let depth = (level - bed).max(0.0) * scale;
                let r = libm::cbrt(depth);
                depth * r * r * ease
            }));
            sum = units.iter().sum();
            if sum > 0.0 {
                break;
            }
        }
        for unit in units {
            let part = *unit / sum;
            // Such a share is lost to rounding anyway.
            *unit = if part < 1e-30 { 0.0 } else { q * part };
        }
    }
}

impl River {
    /// Share a discharge among the faces from the water they saw.
    pub fn assign(&self, g: Real, total: Real, faces: &mut [OpenFace], units: &mut Vec<Real>) {
        let depths = self.slots.iter().map(|&slot| faces[slot].seen.cell.h).sum();
        self.share(g, total, depths, units);
        for (&slot, &unit) in self.slots.iter().zip(units.iter()) {
            faces[slot].unit = unit;
        }
    }
}

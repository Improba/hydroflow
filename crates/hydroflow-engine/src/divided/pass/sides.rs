//! Conditions of the faces of the sides, and new values for signals that change with time.

use super::{Kernel, Mesh, Opposite, Side, Sides};
use crate::base::check_change;
use crate::divided::SideFace;

/// Condition of each face of the sides: that of the starting cell beside it.
pub(super) fn of_faces(mesh: &Mesh, sides: &Sides) -> Vec<Side> {
    (mesh.sides().iter())
        .map(|at| sides[at.side][mesh.start(at.cell)[1 - at.side / 2]])
        .collect()
}

/// Faces opposite to an imposed discharge `q`, the one numbered `entry`.
pub(super) fn opposite(mesh: &Mesh, at: &SideFace, entry: usize, q: f64) -> Vec<Opposite> {
    (mesh.around(at.cell, at.side / 2).iter())
        .filter(|seen| seen.face != at.face)
        .filter_map(|seen| {
            let pair = [at.face.min(seen.face), at.face.max(seen.face)].map(|k| k as u32);
            let pairs = &mesh.exchanges.pairs;
            Some(Opposite {
                face: seen.face,
                entry,
                pair: pairs.binary_search_by_key(&pair, |p| p.faces).ok()?,
                brought: q * mesh.links[seen.face].length,
            })
        })
        .collect()
}

impl Kernel {
    /// Take new values on faces of the same kinds, and tell whether any changes. States made
    /// before this call keep the old values beyond the cells.
    pub fn replace_sides(&mut self, sides: &Sides) -> Result<bool, String> {
        let grid = self.mesh.grid();
        check_change([grid.nx, grid.ny], sides, self.sides.iter().flatten())?;
        if *sides == self.sides {
            return Ok(false);
        }
        self.sides.clone_from(sides);
        self.conditions = of_faces(&self.mesh, sides);
        let (cells, conditions) = (self.mesh.cells().len(), &self.conditions);
        for (k, condition) in conditions.iter().enumerate() {
            if let Side::Level { eta, .. } = *condition {
                self.ended[cells + k] = (eta - self.bed[cells + k]).max(0.0);
            }
        }
        for level in &mut self.levels {
            if let Side::Level { speed, .. } = conditions[level.ghost - cells] {
                level.speed = speed;
            }
        }
        // Entries follow the faces of the sides with a discharge, in order.
        let values = conditions.iter().filter_map(|condition| match *condition {
            Side::Discharge { q, speed } => Some((q, speed)),
            _ => None,
        });
        for (entry, (q, speed)) in self.entries.iter_mut().zip(values) {
            (entry.q, entry.speed) = (q, speed);
        }
        for to in &mut self.opposites {
            to.brought = self.entries[to.entry].q * self.mesh.links[to.face].length;
        }
        Ok(true)
    }
}

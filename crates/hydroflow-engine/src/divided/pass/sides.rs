//! New values on sides of the same kinds, for signals that change with time.

use super::{Kernel, Side};

impl Kernel {
    /// States made before this call keep the old values beyond the cells.
    pub fn replace_sides(&mut self, sides: &[Side; 4]) {
        let (cells, outer) = (self.mesh.cells().len(), self.mesh.sides());
        for (k, at) in outer.iter().enumerate() {
            if let Side::Level { eta, .. } = sides[at.side] {
                self.ended[cells + k] = (eta - self.bed[cells + k]).max(0.0);
            }
        }
        for level in &mut self.levels {
            if let Side::Level { speed, .. } = sides[outer[level.ghost - cells].side] {
                level.speed = speed;
            }
        }
        // Entries follow the faces of the sides with a discharge, in order.
        let values = outer.iter().filter_map(|at| match sides[at.side] {
            Side::Discharge { q, speed } => Some((q, speed)),
            _ => None,
        });
        for (entry, (q, speed)) in self.entries.iter_mut().zip(values) {
            (entry.q, entry.speed) = (q, speed);
        }
        for to in &mut self.opposites {
            to.brought = self.entries[to.entry].q * self.mesh.links[to.face].length;
        }
    }
}

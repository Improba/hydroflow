//! Conditions of the faces of the sides, and new values for signals that change with time.

use super::{Kernel, Mesh, Side, Sides};
use crate::base::{Entering, GRAVITY, Inlet, River, braked, check_change, inward};
use crate::divided::SideFace;

/// An imposed discharge.
pub(super) struct Entry {
    pub face: usize,
    pub cell: usize,
    /// 1 when it enters towards the increasing coordinate, -1 otherwise.
    pub sign: f64,
    pub water: Entering,
}

/// A face opposite to an imposed discharge, in the same cell.
pub(super) struct Opposite {
    pub face: usize,
    /// Index of the discharge.
    pub entry: usize,
    /// Their exchange.
    pub pair: usize,
    /// Part of the discharge meant for this face, by its length, m3/s.
    pub brought: f64,
}

/// Weight of the water on the slope of the river after a side.
pub(super) struct Weight {
    pub face: usize,
    pub cell: usize,
    /// Momentum gained per unit time and depth of the cell, towards the outside.
    pub factor: f64,
}

impl Weight {
    /// `thin` is the inverse of the area whose water the face moves, half that of the cell.
    pub fn new(at: &SideFace, slope: f64, thin: f64) -> Self {
        Self {
            face: at.face,
            cell: at.cell,
            factor: -inward(at.side) * GRAVITY * slope * 0.5 / thin,
        }
    }
}

/// Rivers that enter by the faces of the sides, which they count among the imposed discharges.
pub(super) fn rivers(
    mesh: &Mesh,
    conditions: &[Side],
    bed: &[f64],
    manning: &[f64],
) -> Result<Vec<River>, String> {
    let beside = (conditions.iter().zip(mesh.sides())).map(|(side, at)| {
        let inlet = Inlet {
            bed: bed[at.cell],
            manning: manning[at.cell],
            length: mesh.links[at.face].length,
        };
        (side, inlet)
    });
    braked(beside.clone())?;
    River::all(beside.filter(|(side, _)| side.entering(0.0).is_some()))
}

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
        let conditions = &self.conditions;
        let imposed: Vec<&Side> = (conditions.iter())
            .filter(|side| side.entering(0.0).is_some())
            .collect();
        for river in &mut self.rivers {
            river.replace(|k| imposed[k]);
        }
        self.set_values(0.0)?;
        Ok(true)
    }

    /// Whether a value imposed on the sides changes during the next step.
    pub fn varies(&self) -> bool {
        self.rivers.iter().any(River::varies) || self.conditions.iter().any(Side::varies)
    }

    /// What the sides impose during a step of `dt`, told to the opposite faces. Rivers share theirs
    /// between their faces.
    pub fn set_values(&mut self, dt: f64) -> Result<(), String> {
        let cells = self.mesh.cells().len();
        for level in &mut self.levels {
            let condition = &self.conditions[level.ghost - cells];
            if let Some(beyond) = condition.beyond(self.bed[level.ghost], dt) {
                level.beyond = beyond;
                self.ended[level.ghost] = beyond.depth;
            }
        }
        // Entries follow the faces of the sides with a discharge, in order.
        let values = self.conditions.iter().filter_map(|side| side.entering(dt));
        for (entry, water) in self.entries.iter_mut().zip(values) {
            entry.water = water;
        }
        for river in &self.rivers {
            river.enter(dt, |k, water| self.entries[k].water = water)?;
        }
        for to in &mut self.opposites {
            to.brought = self.entries[to.entry].water.q * self.mesh.links[to.face].length;
        }
        Ok(())
    }
}

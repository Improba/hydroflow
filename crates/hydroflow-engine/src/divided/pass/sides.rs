//! Conditions of the faces of the sides, and new values for signals that change with time.

use super::{Kernel, Mesh, Side, Sides, State};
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
    River::all(beside.filter(|(side, _)| side.entering().is_some()))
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
        let (cells, conditions) = (self.mesh.cells().len(), &self.conditions);
        for (k, condition) in conditions.iter().enumerate() {
            if let Some((eta, _)) = condition.level() {
                self.ended[cells + k] = (eta - self.bed[cells + k]).max(0.0);
            }
        }
        for level in &mut self.levels {
            if let Some((_, speed)) = conditions[level.ghost - cells].level() {
                level.speed = speed;
            }
        }
        // Entries follow the faces of the sides with a discharge, in order.
        let values = conditions.iter().filter_map(Side::entering);
        for (entry, water) in self.entries.iter_mut().zip(values) {
            entry.water = water;
        }
        let imposed: Vec<&Side> = (conditions.iter())
            .filter(|side| side.entering().is_some())
            .collect();
        for river in &mut self.rivers {
            river.replace(|k| imposed[k]);
        }
        self.set_rivers(0.0)?;
        Ok(true)
    }

    /// Water of a river stands beyond its level with the speed of the face.
    pub fn carry_levels(&self, x: &mut State) {
        let beyond = self.mesh.faces().len();
        for level in self.levels.iter().filter(|level| level.speed.is_none()) {
            x.u[beyond + level.ghost - self.mesh.cells().len()] = x.u[level.face];
        }
    }

    /// Refuse a step that starts with a drowned torrent.
    pub fn drowned(&self, x: &State) -> Result<(), String> {
        (self.mesh.sides().iter().zip(&self.conditions)).try_for_each(|(at, condition)| {
            let along = self.mesh.start(at.cell)[1 - at.side / 2];
            condition.drowned(x.h[at.cell], at.side, along)
        })
    }

    /// Whether a river changes during the next step.
    pub fn varies(&self) -> bool {
        self.rivers.iter().any(River::varies)
    }

    /// Share the rivers between their faces for a step of `dt`, and tell the opposite faces.
    pub fn set_rivers(&mut self, dt: f64) -> Result<(), String> {
        for river in &self.rivers {
            river.enter(dt, |k, water| self.entries[k].water = water)?;
        }
        for to in &mut self.opposites {
            to.brought = self.entries[to.entry].water.q * self.mesh.links[to.face].length;
        }
        Ok(())
    }
}

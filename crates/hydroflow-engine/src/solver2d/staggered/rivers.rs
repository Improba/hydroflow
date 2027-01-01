//! Rivers that enter a study, and what a reader must know of them.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{cell_beside, conditions};
use crate::{
    Real,
    base::{GRAVITY, Grid, Inlet, share},
    divided::Mesh,
};

/// A river as the staggered scheme lets it in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiverEntry {
    /// West, east, south or north.
    pub side: usize,
    /// Position in [`Boundary::parts`], on a side with several conditions.
    pub part: Option<usize>,
    /// Whether the study gives its slope before the side. The level is critical otherwise.
    pub sloped: bool,
    /// Whether that slope makes a torrent on some face at the largest discharge. Its water still
    /// enters at the critical depth.
    pub torrent: bool,
}

/// Rivers that enter a valid study, by side then segment.
pub fn river_entries(study: &HydraulicStudy) -> Result<Vec<RiverEntry>, String> {
    let sides = conditions(study);
    let mut mesh = None;
    let mut entries = Vec::new();
    for (side, condition) in sides.into_iter().enumerate() {
        for (part, river) in condition.parts().iter().enumerate() {
            let Boundary::RiverInflow {
                discharge_m3_s,
                slope,
            } = river
            else {
                continue;
            };
            let torrent = if let Some(slope) = slope {
                if mesh.is_none() {
                    mesh = divided(study)?;
                }
                let inlets = inlets(study, mesh.as_ref(), side, part);
                let shares = share(&inlets, Some(*slope), discharge_m3_s.largest())?;
                (inlets.iter().zip(shares)).any(|(inlet, q)| {
                    let depth = libm::pow(q * inlet.manning / slope.sqrt(), 0.6);
                    is_torrent(depth, q)
                })
            } else {
                false
            };
            entries.push(RiverEntry {
                side,
                part: (condition.parts().len() > 1).then_some(part),
                sloped: slope.is_some(),
                torrent,
            });
        }
    }
    Ok(entries)
}

/// Whether water of this depth is shallower than the critical depth of a discharge.
fn is_torrent(depth: Real, discharge: Real) -> bool {
    discharge > 0.0 && depth < libm::cbrt(discharge * discharge / GRAVITY)
}

fn divided(study: &HydraulicStudy) -> Result<Option<Mesh>, String> {
    let grid = Grid {
        nx: study.nx,
        ny: study.ny,
        dx: study.dx,
    };
    let mesh = |division: &hydroflow_model::hydraulic::Division| {
        Mesh::new(grid, &division.levels, [false; 2])
    };
    study.division.as_ref().map(mesh).transpose()
}

/// Ground beside the faces of a part of a side.
fn inlets(study: &HydraulicStudy, mesh: Option<&Mesh>, side: usize, part: usize) -> Vec<Inlet> {
    let condition = conditions(study)[side];
    if let (Some(mesh), Some(division)) = (mesh, &study.division) {
        let starts = division.starts([study.nx, study.ny]);
        let order = super::fine::order(mesh, division, &starts);
        let faces = mesh.sides().iter().filter(|at| {
            at.side == side && condition.part_at(mesh.start(at.cell)[1 - side / 2]) == part
        });
        return faces
            .map(|at| {
                let [i, j] = mesh.start(at.cell);
                Inlet {
                    bed: division.bed[order[at.cell]],
                    manning: study.roughness_at(j * study.nx + i),
                    length: mesh.length(&mesh.faces()[at.face]),
                }
            })
            .collect();
    }
    let along = if side < 2 { study.ny } else { study.nx };
    let count = [study.nx, study.ny];
    (0..along)
        .filter(|k| condition.part_at(*k) == part)
        .map(|k| {
            let cell = cell_beside(count, side, k);
            Inlet {
                bed: study.bed[cell],
                manning: study.roughness_at(cell),
                length: study.dx,
            }
        })
        .collect()
}

/// Side and place of each face of a whole grid with these conditions.
pub(super) fn faces(study: &HydraulicStudy, like: impl Fn(&Boundary) -> bool) -> Vec<[usize; 2]> {
    let mut faces = Vec::new();
    for (side, condition) in conditions(study).into_iter().enumerate() {
        let along = if side < 2 { study.ny } else { study.nx };
        let chosen = |k: &usize| like(condition.at(*k));
        faces.extend((0..along).filter(chosen).map(|k| [side, k]));
    }
    faces
}

/// Whether water enters faster than its waves by a face with the level of a river, over this bed.
/// The level then leaves the discharge to the scheme.
pub(super) fn is_fast(
    study: &HydraulicStudy,
    time: Real,
    [side, along]: [usize; 2],
    bed: Real,
    inward: Real,
) -> bool {
    let Boundary::RiverLevel { stage_m } = conditions(study)[side].at(along) else {
        return false;
    };
    let outside = stage_m.value_at(time) - bed;
    outside > 0.0 && inward > (GRAVITY * outside).sqrt()
}

/// What the sides see before a step.
pub(super) struct Start {
    /// Water stands at a free side without leaving faster than its waves.
    pub slow: bool,
    /// Water enters faster than its waves under the level of a river.
    pub fast: bool,
    /// Depths beside the faces where a river enters.
    pub rivers: Vec<Real>,
}

impl Start {
    /// Whether one of these depths is below the critical one of what then enters, per metre.
    pub fn is_torrent(&self, entering: impl Iterator<Item = Real>) -> bool {
        let mut faces = self.rivers.iter().zip(entering);
        faces.any(|(depth, discharge)| is_torrent(*depth, discharge))
    }
}

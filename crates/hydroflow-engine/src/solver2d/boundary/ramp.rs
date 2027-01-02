//! Mean flux beside a level that changes during a step (§6.3).

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    super::flux::Flux,
    Forcing, Input, OpenFace, OpenFaces,
    forcing::last_value,
    river::{Closure, Inside, close},
};
use crate::Real;

/// Gauss points and weights on a unit interval, exact up to degree five.
const NODES: [(Real, Real); 3] = [
    (0.112_701_665_379_258_3, 5.0 / 18.0),
    (0.5, 8.0 / 18.0),
    (0.887_298_334_620_741_7, 5.0 / 18.0),
];

/// Shorter parts of a step than this come from rounding.
const SLIVER: Real = 1e-9;

/// Gauss points and weights of a part of a step.
fn nodes(from: Real, to: Real) -> impl Iterator<Item = (Real, Real)> {
    let length = to - from;
    NODES
        .into_iter()
        .filter(move |_| length > 0.0)
        .map(move |(x, w)| (from + length * x, length * w))
}

/// Mean flux against the main one while a level passes the depth that stops the
/// water. The integral is cut there and at the kinks of the flux.
fn turned(g: Real, inside: Inside, [first, last]: [Real; 2]) -> Result<Real, String> {
    let part = |depth: Real| ((depth - (first - inside.bed)) / (last - first)).clamp(0.0, 1.0);
    let Some(still) = inside.still_level(g).map(part) else {
        return Ok(0.0);
    };
    if still == 0.0 || still == 1.0 {
        return Ok(0.0);
    }
    let mut cuts = [0.0, part(inside.least_level(g)), part(inside.h), still, 1.0];
    cuts.sort_unstable_by(Real::total_cmp);
    let mut sides = [0.0 as Real; 2];
    for (at, weight) in cuts.windows(2).flat_map(|cut| nodes(cut[0], cut[1])) {
        let stage = [first + (last - first) * at; 2];
        if let Closure::Open(trace) | Closure::Loose(trace) =
            close(g, inside, Forcing::RiverLevel { stage }, 0.0)?
        {
            sides[usize::from(trace.f > 0.0)] += weight * trace.f.abs();
        }
    }
    Ok(sides[0].min(sides[1]))
}

impl OpenFace {
    /// Part of the step after which the level starts or stops to act on the cell.
    pub fn turn(
        &self,
        study: &HydraulicStudy,
        cell: super::Cell,
        [first, last]: [Real; 2],
    ) -> Result<Option<Real>, String> {
        let inside = self.inside(study, cell)?;
        let at = (inside.least_level(study.gravity) - (first - inside.bed)) / (last - first);
        Ok((0.0 < at && at < 1.0).then_some(at))
    }

    /// As [`Self::close`], with the mean flux if a level changes over the step. The
    /// inflow onto dry ground grows with the power 3/2 of the time since the level
    /// passed it, so the times before and after that count apart. Water that goes
    /// the other way for a while only counts in the volumes.
    pub fn over(
        &mut self,
        study: &HydraulicStudy,
        input: Input,
        data: Forcing,
    ) -> Result<(Flux, [Real; 2], bool), String> {
        self.turned = 0.0;
        let stage = match data {
            Forcing::RiverLevel { stage } if stage[0] != stage[1] => stage,
            _ => return self.close(study, input, data),
        };
        let at = |part: Real| stage[0] + (stage[1] - stage[0]) * part;
        // The ends only count for the speeds.
        let (mut speeds, mut loose, mut gap) = ([0.0 as Real; 2], false, 0.0 as Real);
        let mut mean = [0.0; 4];
        let turn = self.turn(study, input.cell, stage)?.unwrap_or(1.0);
        let ends = [(0.0, 0.0), (1.0, 0.0)];
        let nodes = nodes(0.0, turn).chain(nodes(turn, 1.0));
        for (part, weight) in ends.into_iter().chain(nodes) {
            let stage = [at(part); 2];
            let (flow, fast, free) = self.close(study, input, Forcing::RiverLevel { stage })?;
            speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
            if weight > 0.0 {
                loose |= free && weight > SLIVER;
                gap = gap.max(self.gap);
                let parts = [
                    self.outward_flux,
                    flow.normal_left,
                    flow.normal_right,
                    flow.tangent,
                ];
                mean = std::array::from_fn(|k| mean[k] + weight * parts[k]);
            }
        }
        self.gap = gap;
        self.outward_flux = mean[0];
        let inside = self.inside(study, input.cell)?;
        self.turned = turned(study.gravity, inside, stage)?;
        if self.turned > 0.0 {
            // Only the water that leaves carries momentum along the side.
            let leaving = mean[0].max(0.0) + self.turned;
            mean[3] = if self.side.high() { leaving } else { -leaving } * inside.ut;
        }
        let flow = Flux {
            mass: if self.side.high() { mean[0] } else { -mean[0] },
            normal_left: mean[1],
            normal_right: mean[2],
            tangent: mean[3],
        };
        Ok((flow, speeds, loose))
    }
}

impl OpenFaces {
    /// Stages beside a face at both ends of a step.
    pub(super) fn level(
        &self,
        study: &HydraulicStudy,
        slot: usize,
        time: Real,
        end: Real,
    ) -> Option<[Real; 2]> {
        let Boundary::RiverLevel { stage_m } = self.parts[self.faces[slot].part].condition(study)
        else {
            return None;
        };
        Some([stage_m.value_at(time), last_value(stage_m, time, end)])
    }

    /// The same if they differ.
    pub(super) fn stages(
        &self,
        study: &HydraulicStudy,
        slot: usize,
        time: Real,
        end: Real,
    ) -> Option<[Real; 2]> {
        let stage = self.level(study, slot, time, end);
        stage.filter(|stage| stage[0] != stage[1])
    }

    /// Faces beside levels that change over a step.
    pub fn ramps(&self, study: &HydraulicStudy, time: Real, end: Real) -> Vec<usize> {
        let slots = 0..self.faces.len();
        slots
            .filter(|&slot| self.stages(study, slot, time, end).is_some())
            .collect()
    }

    /// Mean flux through one of them for the water at the start of the step, with
    /// what [`Self::fluxes`] tells of it. A shorter step can lose the change of the
    /// level to rounding.
    pub fn ramp(
        &mut self,
        study: &HydraulicStudy,
        slot: usize,
        time: Real,
        end: Real,
    ) -> Result<(Flux, [Real; 2]), String> {
        let stage = self.level(study, slot, time, end);
        let stage = stage.ok_or("only levels change their flux during a step")?;
        let face = &mut self.faces[slot];
        let (flow, _, loose) = face.over(study, face.begun, Forcing::RiverLevel { stage })?;
        let outward = [face.outward_flux, face.turned];
        if loose {
            self.balance.first_loose_level_s.get_or_insert(time);
        }
        Ok((flow, outward))
    }

    /// Axis and side of a face, the high one if true, and its cell.
    pub fn place(&self, slot: usize) -> (super::Axis, bool, usize) {
        let face = &self.faces[slot];
        (face.side.axis(), face.side.high(), face.cell)
    }
}

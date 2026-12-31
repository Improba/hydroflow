//! Mean flux beside a level that changes during a step (§6.3).

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{super::flux::Flux, Forcing, Input, OpenFace, OpenFaces, forcing::last_value};
use crate::Real;

/// Gauss points and weights on a unit interval, exact up to degree five.
const NODES: [(Real, Real); 3] = [
    (0.112_701_665_379_258_3, 5.0 / 18.0),
    (0.5, 8.0 / 18.0),
    (0.887_298_334_620_741_7, 5.0 / 18.0),
];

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
    /// passed it, so the times before and after that count apart.
    pub fn over(
        &mut self,
        study: &HydraulicStudy,
        input: Input,
        data: Forcing,
    ) -> Result<(Flux, [Real; 2], bool), String> {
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
        let nodes = [(0.0, turn), (turn, 1.0 - turn)]
            .into_iter()
            .filter(|&(_, length)| length > 0.0)
            .flat_map(|(from, length)| NODES.map(|(x, w)| (from + length * x, length * w)));
        for (part, weight) in ends.into_iter().chain(nodes) {
            let stage = [at(part); 2];
            let (flow, fast, free) = self.close(study, input, Forcing::RiverLevel { stage })?;
            speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
            if weight > 0.0 {
                loose |= free && self.outward_flux > 0.0;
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
    /// Stages beside a face at both ends of a step, if they differ.
    pub(super) fn stages(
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
        let stage = [stage_m.value_at(time), last_value(stage_m, time, end)];
        (stage[0] != stage[1]).then_some(stage)
    }

    /// Faces beside levels that change over a step.
    pub fn ramps(&self, study: &HydraulicStudy, time: Real, end: Real) -> Vec<usize> {
        let slots = 0..self.faces.len();
        slots
            .filter(|&slot| self.stages(study, slot, time, end).is_some())
            .collect()
    }

    /// Mean flux through one of them for the water at the start of the step, with
    /// its outward part.
    pub fn ramp(
        &mut self,
        study: &HydraulicStudy,
        slot: usize,
        time: Real,
        end: Real,
    ) -> Result<(Flux, Real), String> {
        let stage = self
            .stages(study, slot, time, end)
            .ok_or("a level stopped to change")?;
        let face = &mut self.faces[slot];
        let (flow, ..) = face.over(study, face.begun, Forcing::RiverLevel { stage })?;
        Ok((flow, face.outward_flux))
    }

    /// Axis and side of a face, the high one if true, and its cell.
    pub fn place(&self, slot: usize) -> (super::Axis, bool, usize) {
        let face = &self.faces[slot];
        (face.side.axis(), face.side.high(), face.cell)
    }
}

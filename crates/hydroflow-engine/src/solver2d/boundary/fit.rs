//! Length of a step that brings water from rivers and levels (§6.3).

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy};

use super::{
    super::{flux::Flux, state::Axis},
    Forcing, OpenFaces,
    forcing::last_value,
};
use crate::Real;

/// Accepted distance to the longest step.
const NEAR: Real = 0.05;
/// A step ends where a level reaches a cell if this happens between these parts of
/// it. Bounds from below keep a rough bank from cutting a rise into tiny steps.
const TURN: [Real; 2] = [0.25, 0.95];

impl OpenFaces {
    /// Step whose signals obey the Courant limit, close to the longest one, from the
    /// `top` speeds at its start and those of the water that rivers and levels bring
    /// by its end, even onto dry ground. Gives the limit, the step and its end.
    ///
    /// A step takes the mean of the discharges at its start and end, so linear
    /// series and holds enter exactly. With `store`, the river faces are set to that
    /// mean. Heun steps reach it from their two stages.
    pub fn fit(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        top: [Real; 2],
        window: impl Fn(Option<Real>) -> (Real, Real),
        courant: impl Fn([Real; 2]) -> Result<Option<Real>, String>,
        mut store: Option<&mut dyn FnMut(Axis, usize, Flux)>,
    ) -> Result<(Option<Real>, Real, Real), String> {
        for face in &mut self.faces {
            face.begun = face.seen;
        }
        let mut limit = courant(top)?;
        let (mut dt, mut end) = window(limit);
        // Longest step known to be allowed, and shortest known not to be.
        let (mut low, mut high) = (0.0, Real::INFINITY);
        let (mut cut, mut loose) = (false, false);
        for round in 0.. {
            let speeds;
            (speeds, loose) = self.incoming(study, [time, end], top, &mut store)?;
            let Some(bound) = courant(speeds)? else { break };
            if bound >= dt {
                limit = Some(limit.map_or(bound, |limit| limit.min(bound)));
                low = dt;
                if cut || high.is_infinite() || high <= (1.0 + NEAR) * low {
                    match self.turn(study, time, end)? {
                        Some(part) if !cut => {
                            cut = true;
                            limit = Some(part * dt);
                            (dt, end) = window(limit);
                            continue;
                        }
                        _ => break,
                    }
                }
            } else {
                high = dt;
                // Shorter steps meet slower water.
                low = if low < dt { bound.max(low) } else { bound };
            }
            let next = if round > 60 {
                0.5 * low
            } else if high <= (1.0 + NEAR) * low {
                low
            } else {
                0.5 * (low + high)
            };
            limit = Some(next);
            (dt, end) = window(limit);
        }
        if loose && store.is_some() {
            self.balance.first_loose_level_s.get_or_insert(time);
        }
        Ok((limit, dt, end))
    }

    /// Part of the step before a level first reaches or leaves a cell, if it is
    /// worth ending the step there.
    fn turn(&self, study: &HydraulicStudy, time: Real, end: Real) -> Result<Option<Real>, String> {
        let mut first: Option<Real> = None;
        for (slot, face) in self.faces.iter().enumerate() {
            let Some(stage) = self.stages(study, slot, time, end) else {
                continue;
            };
            if let Some(at) = face.turn(study, face.begun.cell, stage)?
                && (TURN[0]..TURN[1]).contains(&at)
            {
                first = Some(first.map_or(at, |old| old.min(at)));
            }
        }
        Ok(first)
    }

    /// Spread the discharge of each river over its faces, with this weight on the end
    /// of the step and the rest on its start.
    fn share(&mut self, study: &HydraulicStudy, [time, end]: [Real; 2], late: Real) {
        for river in &self.rivers {
            let Boundary::RiverInflow { discharge_m3_s, .. } =
                self.parts[river.part].condition(study)
            else {
                unreachable!("only river inlets share a discharge");
            };
            let last = last_value(discharge_m3_s, time, end);
            let total = (1.0 - late) * discharge_m3_s.value_at(time) + late * last;
            river.assign(study.gravity, total, &mut self.faces, &mut self.units);
        }
    }

    /// Speeds beside rivers and beside the levels that change, by the end of a step,
    /// and whether water leaves without obeying one of these.
    fn incoming(
        &mut self,
        study: &HydraulicStudy,
        [time, end]: [Real; 2],
        mut speeds: [Real; 2],
        store: &mut Option<&mut dyn FnMut(Axis, usize, Flux)>,
    ) -> Result<([Real; 2], bool), String> {
        let mut loose = false;
        self.share(study, [time, end], 1.0);
        if store.is_some() {
            // The waves at the end of the step count, not those of the mean.
            for face in &mut self.faces {
                if matches!(
                    self.parts[face.part].condition(study),
                    Boundary::RiverInflow { .. }
                ) {
                    let data = Forcing::RiverInflow { total: face.unit };
                    let (_, fast, _) = face.over(study, face.begun, data)?;
                    speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
                }
            }
            self.share(study, [time, end], 0.5);
        }
        for slot in 0..self.faces.len() {
            let data = match self.parts[self.faces[slot].part].condition(study) {
                Boundary::RiverInflow { .. } => Forcing::RiverInflow {
                    total: self.faces[slot].unit,
                },
                // A shorter step can lose the change of the level to rounding. The
                // flux of the longer one must not stay.
                _ => match self.level(study, slot, time, end) {
                    Some(stage) if store.is_some() || stage[0] != stage[1] => {
                        Forcing::RiverLevel { stage }
                    }
                    _ => continue,
                },
            };
            let face = &mut self.faces[slot];
            let kept = (face.outward_flux, face.turned, face.gap);
            let (flow, fast, free) = face.over(study, face.begun, data)?;
            loose |= free;
            speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
            match store {
                Some(store) => {
                    let flow = face.lean(study, face.begun.cell, flow)?;
                    store(face.side.axis(), face.index, flow);
                }
                None => (face.outward_flux, face.turned, face.gap) = kept,
            }
        }
        Ok((speeds, loose))
    }
}

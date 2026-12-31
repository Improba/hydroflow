//! Length of a step that brings water from rivers and levels (§6.3).

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Signal};

use super::{
    super::{flux::Flux, state::Axis},
    Forcing, OpenFaces,
};
use crate::Real;

impl OpenFaces {
    /// Longest step whose signals obey the Courant limit, from the `top` speeds
    /// at its start and those of the water that rivers and levels bring by its end,
    /// even onto dry ground. Gives the limit, the step and its end.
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
        let mut limit = courant(top)?;
        let (mut dt, mut end) = window(limit);
        for round in 0.. {
            // A signal that jumps at the end still has its value before it.
            let last = end.next_down();
            let mut speeds = self.rising(study, last, top)?;
            for river in &self.rivers {
                let Boundary::RiverInflow { discharge_m3_s } =
                    self.parts[river.part].condition(study)
                else {
                    unreachable!("only river inlets share a discharge");
                };
                let last = discharge_m3_s.value_at(last);
                let total = if store.is_some() {
                    0.5 * discharge_m3_s.value_at(time) + 0.5 * last
                } else {
                    last
                };
                river.assign(study.gravity, total, &mut self.faces, &mut self.units);
                for &slot in &river.slots {
                    let face = &mut self.faces[slot];
                    let (kept, shut) = (face.outward_flux, face.shut);
                    let data = Forcing::RiverInflow { total };
                    let (flow, fast, _) = face.close(study, face.seen, data)?;
                    speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
                    match &mut store {
                        Some(store) => store(face.side.axis(), face.index, flow),
                        None => (face.outward_flux, face.shut) = (kept, shut),
                    }
                }
            }
            let Some(bound) = courant(speeds)? else { break };
            limit = Some(limit.map_or(bound, |limit| limit.min(bound)));
            if bound >= dt {
                break;
            }
            if round > 8 {
                limit = Some(bound.min(0.5 * dt));
            }
            (dt, end) = window(limit);
        }
        Ok((limit, dt, end))
    }

    /// Speeds beside the levels that change, as they will stand at a later time.
    fn rising(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        mut speeds: [Real; 2],
    ) -> Result<[Real; 2], String> {
        for face in &mut self.faces {
            let Boundary::RiverLevel {
                stage_m: stage_m @ Signal::Series { .. },
            } = self.parts[face.part].condition(study)
            else {
                continue;
            };
            let (kept, shut) = (face.outward_flux, face.shut);
            let stage = stage_m.value_at(time);
            let (_, fast, _) = face.close(study, face.seen, Forcing::RiverLevel { stage })?;
            (face.outward_flux, face.shut) = (kept, shut);
            speeds = [speeds[0].max(fast[0]), speeds[1].max(fast[1])];
        }
        Ok(speeds)
    }
}

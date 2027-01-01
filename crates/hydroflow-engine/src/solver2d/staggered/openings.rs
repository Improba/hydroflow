//! Structures of a study on the faces of the engine, and the water that passes through them.

use hydroflow_model::hydraulic::{FaceOpening, HydraulicStudy};

use crate::{Real, base::Opening};

/// Water through one opening of a structure, positive from the left to the right of its line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OpeningFlow {
    /// Mean over the last step.
    pub discharge_m3_s: Real,
    /// Net volume since the start.
    pub volume_m3: Real,
    /// Largest discharge of a step in either direction, with its sign.
    pub peak_m3_s: Real,
    /// End of that step. `None` while no water has passed.
    pub peak_time_s: Option<Real>,
    /// Width in metres that the grid gives to the opening: its faces above the ground, seen
    /// along the jet.
    pub width_m: Real,
}

/// What a restart needs to go on with structures.
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningState {
    /// Speed of each opening on each of its faces, in the order of `HydraulicStudy::face_openings`.
    pub speeds: Vec<Real>,
    /// By structure, then by opening.
    pub flows: Vec<OpeningFlow>,
}

impl OpeningState {
    pub(in super::super) fn check(
        &self,
        study: &HydraulicStudy,
        step: u64,
        time: Real,
    ) -> Result<(), String> {
        let faces = study.face_openings().map_err(|why| why.to_string())?;
        let start = still(study, &faces);
        let openings = start.len();
        if self.speeds.len() != faces.len() || self.flows.len() != openings {
            return Err(format!(
                "restart structures must have {} speeds and {openings} openings, found {} and {}",
                faces.len(),
                self.speeds.len(),
                self.flows.len()
            ));
        }
        let valid = |flow: &OpeningFlow| {
            let values = [flow.discharge_m3_s, flow.volume_m3, flow.peak_m3_s];
            values.iter().all(|value| value.is_finite())
                && flow.discharge_m3_s.abs() <= flow.peak_m3_s.abs()
                && match flow.peak_time_s {
                    Some(peak) => flow.peak_m3_s != 0.0 && peak > 0.0 && peak <= time,
                    None => values == [0.0; 3],
                }
        };
        if self.speeds.iter().any(|speed| !speed.is_finite())
            || !self.flows.iter().all(valid)
            || (self.flows.iter().zip(&start)).any(|(flow, start)| flow.width_m != start.width_m)
            || (step == 0 && self.speeds.iter().any(|&speed| speed != 0.0))
        {
            return Err("restart structures hold invalid speeds or discharges".into());
        }
        Ok(())
    }
}

/// Place of the first opening of each structure among those of the study, then their number.
fn places(study: &HydraulicStudy) -> Vec<usize> {
    let mut next = vec![0];
    for structure in &study.structures {
        next.push(next[next.len() - 1] + structure.openings.len());
    }
    next
}

/// Openings of a study before any water has passed.
fn still(study: &HydraulicStudy, faces: &[FaceOpening]) -> Vec<OpeningFlow> {
    let first = places(study);
    let mut flows = vec![OpeningFlow::default(); first[study.structures.len()]];
    for face in faces {
        if let Some(opening) = face.opening
            && face.top > face.bottom
        {
            let width = face.direction[face.axis].abs() * study.dx;
            flows[first[face.structure] + opening].width_m += width;
        }
    }
    flows
}

pub(super) struct Structures {
    /// For each opening of the engine, its place in `flows` and its sense. Walls have no place.
    places: Vec<Option<(usize, Real)>>,
    pub flows: Vec<OpeningFlow>,
}

impl Structures {
    /// Follow the openings of a study from a saved state, with those to give to the engine.
    pub fn new(
        study: &HydraulicStudy,
        saved: Option<&OpeningState>,
    ) -> Result<(Option<Self>, Vec<Opening>), String> {
        if study.structures.is_empty() {
            return Ok((None, Vec::new()));
        }
        let faces = study.face_openings().map_err(|why| why.to_string())?;
        let first = places(study);
        let structures = Self {
            places: faces
                .iter()
                .map(|face| Some((first[face.structure] + face.opening?, face.sign)))
                .collect(),
            flows: match saved {
                Some(saved) => saved.flows.clone(),
                None => still(study, &faces),
            },
        };
        let openings = faces.iter().map(|face| Opening {
            axis: face.axis,
            cell: face.cell,
            bottom: face.bottom,
            top: face.top,
            coefficient: face.coefficient,
            direction: face.direction,
        });
        Ok((Some(structures), openings.collect()))
    }

    /// Add a step of length `dt` that ends at `end`, from the discharges per unit width.
    pub fn add(&mut self, unit: &[Real], width: Real, dt: Real, end: Real) -> Result<(), String> {
        for flow in &mut self.flows {
            flow.discharge_m3_s = 0.0;
        }
        for (place, q) in self.places.iter().zip(unit) {
            if let Some((k, sign)) = *place {
                self.flows[k].discharge_m3_s += sign * width * q;
            }
        }
        for flow in &mut self.flows {
            flow.volume_m3 += dt * flow.discharge_m3_s;
            if flow.discharge_m3_s.abs() > flow.peak_m3_s.abs() {
                flow.peak_m3_s = flow.discharge_m3_s;
                flow.peak_time_s = Some(end);
            }
            if !flow.volume_m3.is_finite() {
                return Err(format!("nonfinite volume through a structure: {flow:?}"));
            }
        }
        Ok(())
    }
}

//! Depths of the fine cells of a divided grid, which the means over the study grid hide.

use hydroflow_engine::solver2d::FineState;
use hydroflow_model::{contract::Finite, hydraulic::HydraulicStudy, study::Study};
use hydroflow_store::SeriesSample;
use serde::{Deserialize, Serialize};

use super::History;
use crate::{
    Error, Result,
    fine_cells::{FineDepths, divided_levels},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Fine {
    /// Position of each probe in a divided cell, and its fine cell.
    probes: Vec<(usize, usize)>,
    pub depths: FineDepths,
}

fn row(probe: usize) -> String {
    format!("probe_{probe}_refined_depth_m")
}

impl Fine {
    pub fn rows(&self) -> impl Iterator<Item = String> {
        self.probes.iter().map(|(probe, _)| row(*probe))
    }

    pub fn samples(&self, elapsed_s: u32) -> impl Iterator<Item = Result<SeriesSample>> {
        self.probes.iter().map(move |&(probe, cell)| {
            Ok(SeriesSample {
                elapsed_s,
                name: row(probe),
                value: Finite::new(self.depths.last_depth_m[cell])?,
            })
        })
    }
}

impl History {
    /// Follow the fine cells when the study has some.
    pub(in crate::worker) fn with_fine_cells(
        mut self,
        study: &Study,
        hydraulic: &HydraulicStudy,
    ) -> Self {
        self.fine = hydraulic.division.as_ref().map(|division| Fine {
            probes: study.refined_probes(hydraulic),
            depths: FineDepths {
                max_depth_m: vec![0.0; division.h.len()],
                last_depth_m: vec![0.0; division.h.len()],
            },
        });
        self
    }

    pub(in crate::worker) fn observe_fine(&mut self, depths: Option<&[f64]>) -> Result<()> {
        match (&mut self.fine, depths) {
            (Some(fine), Some(depths)) if depths.len() == fine.depths.max_depth_m.len() => {
                fine.depths.last_depth_m.copy_from_slice(depths);
                for (most, depth) in fine.depths.max_depth_m.iter_mut().zip(depths) {
                    *most = most.max(*depth);
                }
                Ok(())
            }
            (None, None) => Ok(()),
            _ => Err(Error::invalid("fine depths differ from the study")),
        }
    }

    /// Water level of each divided study cell at the last observation, NaN elsewhere.
    pub(in crate::worker) fn divided_level(&self, hydraulic: &HydraulicStudy) -> Vec<f64> {
        let mut values = vec![f64::NAN; hydraulic.nx * hydraulic.ny];
        if let Some(fine) = &self.fine {
            for (cell, level) in divided_levels(hydraulic, &fine.depths.last_depth_m) {
                values[cell] = level.unwrap_or(f64::NAN);
            }
        }
        values
    }

    pub(in crate::worker) fn validate_fine(
        &self,
        study: &Study,
        hydraulic: &HydraulicStudy,
        restart: Option<&FineState>,
    ) -> Result<()> {
        let valid = match (&self.fine, restart) {
            (None, None) => hydraulic.division.is_none(),
            (Some(Fine { probes, depths }), Some(state)) => {
                let most = &depths.max_depth_m;
                *probes == study.refined_probes(hydraulic)
                    && depths.last_depth_m == state.h
                    && most.len() == state.h.len()
                    && most.iter().zip(&state.h).all(|(most, depth)| most >= depth)
            }
            _ => false,
        };
        if valid {
            Ok(())
        } else {
            Err(Error::invalid(
                "fine depths disagree with the restart state",
            ))
        }
    }
}

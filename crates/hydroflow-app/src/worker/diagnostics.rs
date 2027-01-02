mod fine;
mod grid;
mod series;
mod steps;
#[cfg(test)]
mod tests;

use crate::{Error, Result, fine_cells::FineDepths, verification::structure_flows};
use fine::Fine;
pub(super) use grid::MapScratch;
use grid::{Maps, bed_steps};
use hydroflow_engine::solver2d::{BoundaryBalance, OpeningFlow, Restart, Workers};
use hydroflow_model::{
    contract::{Finite, Positive},
    hydraulic::HydraulicStudy,
    manifest::HydraulicDiagnostics,
};
use serde::{Deserialize, Serialize};
use steps::Steps;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct History {
    steps: Steps,
    bed_steps: Vec<f64>,
    maxima: Maps,
    latest: Option<HydraulicDiagnostics>,
    /// Only for studies with fine zones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fine: Option<Fine>,
}

impl History {
    pub(super) fn new(study: &HydraulicStudy) -> Self {
        Self {
            steps: Steps::default(),
            bed_steps: bed_steps(study),
            maxima: Maps::empty(study.h.len()),
            latest: None,
            fine: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn observe(
        &mut self,
        study: &HydraulicStudy,
        step: u64,
        time: f64,
        state: [&[f64]; 3],
        balance: BoundaryBalance,
        flows: &[OpeningFlow],
        work: Option<(&Workers<'_>, &mut MapScratch)>,
    ) -> Result<()> {
        let old = self.latest.as_ref();
        if old.map_or(step != 0 || time != 0.0, |s| {
            step != u64::from(s.step_count) + 1
        }) {
            return Err(Error::invalid("out-of-order hydraulic diagnostic state"));
        }
        let state = self.maxima.observe(study, &self.bed_steps, state, work)?;
        if step > 0 {
            self.steps.add(time).map_err(Error::invalid)?;
        }
        let (min_dt, median_dt) = self.steps.stats();
        let initial = old.map_or(state.volume, |s| s.initial_volume_m3.get());
        let residual = state.volume - initial - balance.inflow_m3 + balance.outflow_m3;
        let scale = state
            .volume
            .max(initial)
            .max(balance.inflow_m3)
            .max(balance.outflow_m3);
        let (peak, peak_step, peak_scale) = match old {
            Some(s) if s.max_abs_residual_m3.get() >= residual.abs() => (
                s.max_abs_residual_m3.get(),
                s.max_residual_step,
                s.max_residual_scale_m3.get(),
            ),
            _ => (residual.abs(), self.steps.len(), scale),
        };
        let latest = HydraulicDiagnostics {
            elapsed_s: Finite::new(time)?,
            step_count: self.steps.len(),
            initial_volume_m3: Finite::new(initial)?,
            final_volume_m3: Finite::new(state.volume)?,
            inflow_m3: Finite::new(balance.inflow_m3)?,
            outflow_m3: Finite::new(balance.outflow_m3)?,
            backflow_m3: Finite::new(balance.backflow_m3)?,
            residual_m3: Finite::new(residual)?,
            volume_scale_m3: Finite::new(scale)?,
            relative_residual: (scale > 0.0)
                .then(|| Finite::new(residual.abs() / scale))
                .transpose()?,
            max_abs_residual_m3: Finite::new(peak)?,
            max_residual_step: peak_step,
            max_residual_scale_m3: Finite::new(peak_scale)?,
            min_depth_m: Finite::new(old.map_or(state.min_depth, |s| {
                s.min_depth_m.get().min(state.min_depth)
            }))?,
            min_dt_s: min_dt.map(Positive::new).transpose()?,
            median_dt_s: median_dt.map(Positive::new).transpose()?,
            affected_volume_fraction: Finite::new(state.affected)?,
            max_affected_volume_fraction: Finite::new(old.map_or(state.affected, |s| {
                s.max_affected_volume_fraction.get().max(state.affected)
            }))?,
            structures: structure_flows(study, flows)?,
        };
        latest.validate()?;
        self.latest = Some(latest);
        Ok(())
    }

    pub(super) fn summary(&self) -> Result<HydraulicDiagnostics> {
        self.latest
            .clone()
            .ok_or_else(|| Error::invalid("missing initial diagnostic state"))
    }

    pub(super) fn maxima(&self, study: &HydraulicStudy) -> Result<Vec<u8>> {
        let fields = |data: &[f64]| -> Vec<f64> {
            data.chunks_exact(study.nx)
                .rev()
                .flatten()
                .copied()
                .collect()
        };
        #[derive(Serialize)]
        struct MapsFile<'a> {
            nx: usize,
            ny: usize,
            max_bed_step_ratio: Vec<f64>,
            max_froude: Vec<f64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            refined: Option<&'a FineDepths>,
        }
        Ok(serde_json::to_vec(&MapsFile {
            nx: study.nx,
            ny: study.ny,
            max_bed_step_ratio: fields(&self.maxima.max_bed_step_ratio),
            max_froude: fields(&self.maxima.max_froude),
            refined: self.fine.as_ref().map(|fine| &fine.depths),
        })?)
    }

    pub(super) fn validate_restore(&self, study: &HydraulicStudy, restart: &Restart) -> Result<()> {
        let s = self.summary()?;
        s.validate()?;
        let (min_dt, median_dt) = self.steps.stats();
        let terrain = bed_steps(study);
        let flows = restart.openings.as_ref().map_or(&[][..], |o| &o.flows);
        let mut endpoints = Maps::empty(study.h.len());
        let initial = endpoints.observe(study, &terrain, [&study.h, &study.qx, &study.qy], None)?;
        let current = endpoints.observe(
            study,
            &terrain,
            [&restart.h, &restart.qx, &restart.qy],
            None,
        )?;
        if self.bed_steps != terrain
            || self.steps.time() != restart.time
            || self.steps.len() != s.step_count
            || u64::from(s.step_count) != restart.step
            || s.elapsed_s.get() != restart.time
            || s.min_dt_s.map(Positive::get) != min_dt
            || s.median_dt_s.map(Positive::get) != median_dt
            || s.inflow_m3.get() != restart.balance.inflow_m3
            || s.outflow_m3.get() != restart.balance.outflow_m3
            || s.backflow_m3.get() != restart.balance.backflow_m3
            || s.structures != structure_flows(study, flows)?
            || s.initial_volume_m3.get() != initial.volume
            || s.final_volume_m3.get() != current.volume
            || s.min_depth_m.get() > initial.min_depth.min(current.min_depth)
            || s.affected_volume_fraction.get() != current.affected
            || s.max_affected_volume_fraction.get() < initial.affected
            || !self.maxima.covers(&endpoints)
            || (restart.step <= 1
                && (self.maxima != endpoints
                    || s.min_depth_m.get() != initial.min_depth.min(current.min_depth)
                    || s.max_affected_volume_fraction.get()
                        != initial.affected.max(current.affected)))
        {
            return Err(Error::invalid(
                "hydraulic diagnostics disagree with the restart state",
            ));
        }
        Ok(())
    }
}

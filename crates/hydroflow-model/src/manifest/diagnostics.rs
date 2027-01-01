use crate::contract::{ContractError, Finite, Index, Label, Positive, present};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Diagnostics accumulated through the last observed hydraulic state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HydraulicDiagnostics {
    pub elapsed_s: Finite,
    pub step_count: u32,
    pub initial_volume_m3: Finite,
    pub final_volume_m3: Finite,
    pub inflow_m3: Finite,
    pub outflow_m3: Finite,
    pub backflow_m3: Finite,
    pub residual_m3: Finite,
    pub volume_scale_m3: Finite,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Finite")]
    pub relative_residual: Option<Finite>,
    pub max_abs_residual_m3: Finite,
    pub max_residual_step: u32,
    pub max_residual_scale_m3: Finite,
    pub min_depth_m: Finite,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Positive")]
    pub min_dt_s: Option<Positive>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Positive")]
    pub median_dt_s: Option<Positive>,
    pub affected_volume_fraction: Finite,
    pub max_affected_volume_fraction: Finite,
    /// Water through each opening of each declared structure, in the order of the study.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structures: Vec<StructureFlow>,
}

/// Water through one opening, positive from the left to the right of the line of its structure, walked from its first point to its last.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StructureFlow {
    /// Name of the structure.
    pub structure: Label,
    /// Zero-based position of the opening in its structure.
    pub opening: Index,
    /// Width in metres that the grid gives to the opening: its cell sides above the ground, seen along the jet.
    pub width_m: Positive,
    /// Mean discharge over the last step in cubic metres per second.
    pub discharge_m3_s: Finite,
    /// Net volume since the start in cubic metres.
    pub volume_m3: Finite,
    /// Discharge of the step where it was largest in either direction, with its sign.
    pub peak_m3_s: Finite,
    /// End of that step in seconds. Omitted while no water has passed.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Finite")]
    pub peak_time_s: Option<Finite>,
}

impl StructureFlow {
    fn is_consistent(&self, elapsed_s: f64) -> bool {
        let peak = self.peak_m3_s.get().abs();
        let quiet = self.discharge_m3_s.get() == 0.0 && self.volume_m3.get() == 0.0;
        self.discharge_m3_s.get().abs() <= peak
            && match self.peak_time_s {
                Some(time) => peak > 0.0 && time.get() > 0.0 && time.get() <= elapsed_s,
                None => peak == 0.0 && quiet,
            }
    }
}

impl HydraulicDiagnostics {
    pub fn validate(&self) -> Result<(), ContractError> {
        let scale = self
            .initial_volume_m3
            .get()
            .max(self.final_volume_m3.get())
            .max(self.inflow_m3.get())
            .max(self.outflow_m3.get());
        let residual =
            self.final_volume_m3.get() - self.initial_volume_m3.get() - self.inflow_m3.get()
                + self.outflow_m3.get();
        let ratio = (scale > 0.0).then(|| residual.abs() / scale);
        let nonnegative = [
            self.elapsed_s,
            self.initial_volume_m3,
            self.final_volume_m3,
            self.inflow_m3,
            self.outflow_m3,
            self.backflow_m3,
            self.max_residual_scale_m3,
            self.min_depth_m,
        ];
        if nonnegative.iter().any(|v| v.get() < 0.0)
            || self.backflow_m3 > self.inflow_m3
            || scale != self.volume_scale_m3.get()
            || residual != self.residual_m3.get()
            || ratio != self.relative_residual.map(Finite::get)
            || self.max_abs_residual_m3.get() < residual.abs()
            || (self.step_count == 0
                && (self.final_volume_m3 != self.initial_volume_m3
                    || self.inflow_m3.get() != 0.0
                    || self.outflow_m3.get() != 0.0
                    || self.affected_volume_fraction != self.max_affected_volume_fraction))
            || (self.max_residual_step == 0
                && (self.max_abs_residual_m3.get() != 0.0
                    || self.max_residual_scale_m3 != self.initial_volume_m3))
            || (self.max_residual_step > 0 && self.max_abs_residual_m3.get() == 0.0)
            || (self.max_residual_step == self.step_count
                && (self.max_abs_residual_m3.get() != residual.abs()
                    || self.max_residual_scale_m3 != self.volume_scale_m3))
            || self.max_residual_step > self.step_count
            || self.max_residual_scale_m3.get() < self.initial_volume_m3.get()
            || (self.step_count == 0) != (self.elapsed_s.get() == 0.0)
            || self.step_count > crate::hydraulic::MAX_STEPS as u32
            || self.min_dt_s.is_some() != (self.step_count > 0)
            || self.median_dt_s.is_some() != (self.step_count > 0)
            || self.min_dt_s > self.median_dt_s
            || self
                .median_dt_s
                .is_some_and(|v| v.get() > self.elapsed_s.get())
            || !(0.0..=self.max_affected_volume_fraction.get())
                .contains(&self.affected_volume_fraction.get())
            || self.max_affected_volume_fraction.get() > 1.0
            || (self.structures.iter()).any(|flow| !flow.is_consistent(self.elapsed_s.get()))
        {
            return Err(ContractError::new("inconsistent hydraulic diagnostics"));
        }
        Ok(())
    }
}

//! Input contract for single-threaded hydraulic verification.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::contract::{ContractError, Finite, Positive, Version1};

/// Maximum number of updates in a hydraulic verification run.
pub const MAX_STEPS: u64 = 100_000;

/// Fully specified initial state on a rectangular Cartesian grid with mirror walls.
///
/// Each field array is row-major from the southwest, with x increasing first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HydraulicStudy {
    #[schemars(with = "Version1")]
    pub schema_version: u32,
    /// Number of cells in the x direction.
    #[schemars(range(min = 1))]
    pub nx: usize,
    /// Number of cells in the y direction.
    #[schemars(range(min = 1))]
    pub ny: usize,
    /// Cell width in metres.
    #[schemars(with = "Positive")]
    pub dx: f64,
    /// Cell height in metres.
    #[schemars(with = "Positive")]
    pub dy: f64,
    /// Gravitational acceleration in metres per square second.
    #[schemars(with = "Positive")]
    pub gravity: f64,
    /// Courant number, strictly between zero and one.
    #[schemars(schema_with = "cfl_schema")]
    pub cfl: f64,
    /// Dry-depth threshold in metres.
    #[schemars(with = "Positive")]
    pub dry_depth: f64,
    /// Bed elevation in metres.
    #[schemars(with = "Vec<Finite>", length(min = 1))]
    pub bed: Vec<f64>,
    /// Initial water depth in metres, nonnegative even in inactive cells.
    #[schemars(schema_with = "depths_schema")]
    pub h: Vec<f64>,
    /// Initial discharge per unit width in x, in square metres per second.
    #[schemars(with = "Vec<Finite>", length(min = 1))]
    pub qx: Vec<f64>,
    /// Initial discharge per unit width in y, in square metres per second.
    #[schemars(with = "Vec<Finite>", length(min = 1))]
    pub qy: Vec<f64>,
    pub stop: Stop,
}

/// Termination condition for hydraulic verification.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Stop {
    /// Run for the specified number of accepted updates.
    Steps(#[schemars(range(min = 1, max = MAX_STEPS))] u64),
    /// Run to the specified elapsed time in seconds, subject to the update cap.
    Time(#[schemars(with = "Positive")] f64),
}

fn depths_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "type": "array", "minItems": 1,
        "items": {"type": "number", "minimum": 0, "maximum": f64::MAX}
    })
}

fn cfl_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 1})
}

impl HydraulicStudy {
    /// Validate the complete initial state before execution.
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.schema_version != 1 {
            return Err(ContractError::new(format!(
                "unsupported schema_version {}, expected 1",
                self.schema_version
            )));
        }
        let cells = self
            .nx
            .checked_mul(self.ny)
            .filter(|&count| count > 0)
            .ok_or_else(|| {
                ContractError::new("nx and ny must define a nonempty grid that fits in usize")
            })?;

        for (field, value) in [
            ("dx", self.dx),
            ("dy", self.dy),
            ("gravity", self.gravity),
            ("dry_depth", self.dry_depth),
        ] {
            require_positive(field, value)?;
        }
        if !(self.cfl > 0.0 && self.cfl < 1.0) {
            return Err(ContractError::new("cfl must be strictly between 0 and 1"));
        }
        match self.stop {
            Stop::Steps(steps) if !(1..=MAX_STEPS).contains(&steps) => {
                return Err(ContractError::new(format!(
                    "stop.steps must be between 1 and {MAX_STEPS}"
                )));
            }
            Stop::Time(seconds) => require_positive("stop.time", seconds)?,
            Stop::Steps(_) => {}
        }

        for (field, values) in [
            ("bed", &self.bed),
            ("h", &self.h),
            ("qx", &self.qx),
            ("qy", &self.qy),
        ] {
            if values.len() != cells {
                return Err(ContractError::new(format!(
                    "{field} must have {cells} values, found {}",
                    values.len()
                )));
            }
            if let Some(index) = values.iter().position(|value| !value.is_finite()) {
                return Err(ContractError::new(format!(
                    "{field}[{index}] must be finite"
                )));
            }
        }
        if let Some(index) = self.h.iter().position(|&depth| depth < 0.0) {
            return Err(ContractError::new(format!(
                "h[{index}] must be nonnegative"
            )));
        }
        Ok(())
    }
}

fn require_positive(field: &str, value: f64) -> Result<(), ContractError> {
    Positive::new(value)
        .map(|_| ())
        .map_err(|error| ContractError::new(format!("{field}: {error}")))
}

//! Input contract for single-threaded hydraulic verification.

mod boundary;
mod division;
mod line;
mod scheme;
mod structures;

use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::contract::{ContractError, Finite, Positive, Version1, present};

pub use boundary::{Boundaries, Boundary, Interpolation, Sample, Signal};
pub use division::{Division, mean, parts};
pub use scheme::{Enrichment, Scheme};
pub use structures::{FaceOpening, Levels, Structure, StructureOpening};

/// Maximum number of updates in a hydraulic trajectory, including restarts.
/// The output clock needs this times any u32 period to stay below 2^53.
pub const MAX_STEPS: u64 = 1_000_000;

/// Initial state and boundary conditions on a rectangular Cartesian grid.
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
    /// Optional Manning bed friction. Omit for frictionless flow.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Manning")]
    pub manning: Option<Manning>,
    /// Boundary conditions by grid side. Omit for four mirror walls.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Boundaries")]
    pub boundaries: Option<Boundaries>,
    /// Calculation. Every new study sets kind to staggered. Omitted only in earlier studies, which run the first-order scheme.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Scheme")]
    pub scheme: Option<Scheme>,
    /// Steps, weirs, dykes, gates and bridges, for the staggered scheme only. The origin of their lines is the southwest corner of the grid.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structures: Vec<Structure>,
    /// Fine cells of a [`crate::study::Study`]. It has no form in this document.
    #[serde(skip)]
    pub division: Option<Division>,
    pub stop: Stop,
}

/// Time-independent Manning roughness by cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Manning {
    /// Roughness used by cells with zone ID zero.
    pub default: Roughness,
    /// Zone overrides ordered by ID starting at one.
    pub zones: Vec<Roughness>,
    /// One zone ID per cell in the same row-major order as the bed. Both arrays may be empty for uniform roughness.
    pub zone_ids: Vec<usize>,
}

/// A Manning coefficient with its provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Roughness {
    /// Finite, nonnegative Manning coefficient in seconds per cube root of metre.
    #[schemars(schema_with = "nonnegative_schema")]
    pub n: f64,
    /// Citation or documented assumption supporting the coefficient.
    #[schemars(regex(pattern = r"\S"))]
    pub source: String,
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

pub(crate) fn depths_schema(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "type": "array", "minItems": 1,
        "items": nonnegative_schema(generator)
    })
}

fn nonnegative_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "number", "minimum": 0, "maximum": f64::MAX})
}

pub(crate) fn cfl_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 1})
}

impl HydraulicStudy {
    /// Whether the default scheme runs, asked for or not.
    pub fn is_first_order(&self) -> bool {
        matches!(self.scheme, None | Some(Scheme::FirstOrder {}))
    }

    /// Validate the complete initial state before execution.
    pub fn validate(&self) -> Result<(), ContractError> {
        self.validated_cells().map(|_| ())
    }

    /// Validate the study and resolve its Manning coefficients in row-major order.
    ///
    /// Returns `None` for studies that omit Manning friction. The study retains the
    /// original zone definitions and sources.
    pub fn resolved_manning(&self) -> Result<Option<Vec<f64>>, ContractError> {
        let cells = self.validated_cells()?;
        Ok(self.manning.as_ref().map(|manning| {
            if manning.zone_ids.is_empty() {
                return vec![manning.default.n; cells];
            }
            manning
                .zone_ids
                .iter()
                .map(|&id| match id {
                    0 => manning.default.n,
                    _ => manning.zones[id - 1].n,
                })
                .collect()
        }))
    }

    /// Manning coefficient of one cell, zero without friction. Call only once
    /// the roughness has been validated.
    pub fn roughness_at(&self, cell: usize) -> f64 {
        let Some(manning) = &self.manning else {
            return 0.0;
        };
        match manning.zone_ids.get(cell) {
            Some(&id) if id > 0 => manning.zones[id - 1].n,
            _ => manning.default.n,
        }
    }

    fn validated_cells(&self) -> Result<usize, ContractError> {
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
        if let Some(manning) = &self.manning {
            manning.validate(cells)?;
        }
        if let Some(boundaries) = &self.boundaries {
            boundaries.validate(self)?;
        }
        if let Some(scheme) = &self.scheme {
            scheme.validate(self)?;
        }
        if let Some(division) = &self.division {
            division.validate(self)?;
        }
        self.face_openings()?;
        Ok(cells)
    }
}

impl Manning {
    fn validate(&self, cells: usize) -> Result<(), ContractError> {
        self.default.validate("manning.default")?;
        for (index, roughness) in self.zones.iter().enumerate() {
            roughness.validate(format_args!("manning.zones[{index}]"))?;
        }
        if self.zones.is_empty() && self.zone_ids.is_empty() {
            return Ok(());
        }
        if self.zone_ids.len() != cells {
            return Err(ContractError::new(format!(
                "manning.zone_ids must have {cells} values, found {}",
                self.zone_ids.len()
            )));
        }
        if let Some(index) = self.zone_ids.iter().position(|&id| id > self.zones.len()) {
            return Err(ContractError::new(format!(
                "manning.zone_ids[{index}] is {}, expected an ID from 0 to {}",
                self.zone_ids[index],
                self.zones.len()
            )));
        }
        Ok(())
    }
}

impl Roughness {
    fn validate(&self, field: impl fmt::Display) -> Result<(), ContractError> {
        if !self.n.is_finite() || self.n < 0.0 {
            return Err(ContractError::new(format!(
                "{field}.n must be finite and nonnegative"
            )));
        }
        if self.source.trim().is_empty() {
            return Err(ContractError::new(format!(
                "{field}.source must cite a source or document an assumption"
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

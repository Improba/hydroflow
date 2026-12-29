//! Versioned input shared by the CLI, API and MCP.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    contract::{ContractError, Count, Finite, Index, Label, Positive, Timestamp, Version1},
    coordinates::{PixelRegistration, ProjectedCrs, RowOrder, VerticalDatum},
};

mod spatial;

use spatial::{PixelRegistrationWire, ProjectedCrsWire, RowOrderWire, vertical_datum};

const MAX_DUMMY_CELLS: u64 = 240_000;
const MAX_DUMMY_STEPS: u32 = 100_000;
const MAX_DUMMY_CELL_STEPS: u64 = 24_000_000;

/// A resolved v1 study. All settings needed for replay are explicit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub schema_version: Version1,
    pub name: Label,
    pub model: Model,
    pub domain: Domain,
    pub conditions: Conditions,
    pub numerics: Numerics,
    pub outputs: Outputs,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    /// Deterministic synthetic values for testing the execution chain.
    Dummy,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Domain {
    /// A projected CRS in metres. Verify the EPSG reference against source metadata.
    #[serde(with = "ProjectedCrsWire")]
    #[schemars(with = "ProjectedCrsWire")]
    pub projected_crs: ProjectedCrs,
    #[serde(with = "vertical_datum")]
    #[schemars(with = "vertical_datum::Wire")]
    pub vertical_datum: VerticalDatum,
    pub grid: Grid,
    pub terrain: Terrain,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    pub columns: Count,
    pub rows: Count,
    pub origin_easting_m: Finite,
    pub origin_northing_m: Finite,
    /// Corner containing the first raster cell, regardless of registration.
    pub origin_corner: OriginCorner,
    #[serde(with = "PixelRegistrationWire")]
    #[schemars(with = "PixelRegistrationWire")]
    pub pixel_registration: PixelRegistration,
    /// Coordinates are easting then northing. Columns increase eastward.
    pub axis_order: AxisOrder,
    #[serde(with = "RowOrderWire")]
    #[schemars(with = "RowOrderWire")]
    pub row_order: RowOrder,
    pub cell_width_m: Positive,
    pub cell_height_m: Positive,
    pub missing_data: MissingData,
}

impl Grid {
    pub fn cell_count(&self) -> u64 {
        u64::from(self.columns.get()) * u64::from(self.rows.get())
    }

    fn validate_geometry(&self) -> Result<(), ContractError> {
        let (expected_corner, northing_direction) = match self.row_order {
            RowOrder::NorthToSouth => (OriginCorner::NorthWest, -1.0),
            RowOrder::SouthToNorth => (OriginCorner::SouthWest, 1.0),
        };
        if self.origin_corner != expected_corner {
            return Err(ContractError::new(format!(
                "domain.grid.origin_corner must be {} for this row_order",
                expected_corner.as_str()
            )));
        }

        let intervals = [
            (
                "easting",
                self.origin_easting_m.get(),
                self.cell_width_m.get(),
                self.columns.get(),
            ),
            (
                "northing",
                self.origin_northing_m.get(),
                northing_direction * self.cell_height_m.get(),
                self.rows.get(),
            ),
        ];
        for (axis, origin, increment, count) in intervals {
            let start = match self.pixel_registration {
                PixelRegistration::CellCorner => origin,
                PixelRegistration::CellCentre => origin - increment / 2.0,
            };
            let end = start + increment * f64::from(count);
            if !start.is_finite()
                || !end.is_finite()
                || start + increment == start
                || end - increment == end
            {
                return Err(ContractError::new(format!(
                    "domain.grid {axis} extent must be finite and represent a cell increment at both ends"
                )));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OriginCorner {
    NorthWest,
    SouthWest,
}

impl OriginCorner {
    const fn as_str(self) -> &'static str {
        match self {
            Self::NorthWest => "north_west",
            Self::SouthWest => "south_west",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AxisOrder {
    EastingNorthing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MissingData {
    /// Every cell must have a value.
    Reject,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Terrain {
    SyntheticFlat { elevation_m: Finite },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Conditions {
    pub start_time_utc: Timestamp,
    pub duration_s: Count,
    /// Segments partition the four edges of the rectangular grid.
    pub boundaries: Vec<BoundarySegment>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BoundarySegment {
    pub edge: Edge,
    /// Zero-based index of the first edge cell. North and south index columns,
    /// east and west index rows, following the grid's storage order.
    pub start_index: Index,
    pub end_index_exclusive: Count,
    pub condition: BoundaryCondition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Edge {
    North,
    East,
    South,
    West,
}

impl Edge {
    const fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }
}

/// Boundary metadata for the dummy model.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BoundaryCondition {
    Wall {},
    Open {},
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Numerics {
    /// Fixed length of one dummy time step in whole seconds.
    pub time_step_s: Count,
    pub warning: DummyWarning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DummyWarning {
    Disabled {},
    /// Emit one synthetic warning after completing this one-based step.
    AtStep {
        step: Count,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Outputs {
    /// Store the initial state, then every N steps through the final state.
    pub every_steps: Count,
    pub fields: Vec<OutputField>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputField {
    pub name: FieldName,
    pub unit: FieldUnit,
    pub dimensions: FieldDimensions,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldName {
    DummySignal,
    DummyEastComponent,
    DummyNorthComponent,
}

impl FieldName {
    pub const fn unit(self) -> FieldUnit {
        match self {
            Self::DummySignal => FieldUnit::Dimensionless,
            Self::DummyEastComponent | Self::DummyNorthComponent => FieldUnit::MetresPerSecond,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum FieldUnit {
    #[serde(rename = "1")]
    Dimensionless,
    #[serde(rename = "m/s")]
    MetresPerSecond,
}

impl FieldUnit {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Dimensionless => "1",
            Self::MetresPerSecond => "m/s",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FieldDimensions {
    /// A time series with one value per output time.
    Scalar {},
    /// Dimensions in storage order are time, row, column.
    HorizontalGrid { vertical: VerticalSampling },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum VerticalSampling {
    Surface {},
    DepthAverage {},
    /// Elevation in metres above the study's vertical datum.
    Elevation {
        elevation_m: Finite,
    },
}

impl Study {
    /// Step count for a validated study.
    pub fn step_count(&self) -> u32 {
        self.conditions.duration_s.get() / self.numerics.time_step_s.get()
    }

    /// Check relationships that cannot be expressed as individual field constraints.
    /// Call after deserializing and before accepting a study for execution.
    pub fn validate(&self) -> Result<(), ContractError> {
        self.domain.grid.validate_geometry()?;
        self.validate_schedule()?;
        self.validate_boundaries()?;
        self.validate_outputs()
    }

    fn validate_schedule(&self) -> Result<(), ContractError> {
        let duration = self.conditions.duration_s.get();
        let time_step = self.numerics.time_step_s.get();
        if !duration.is_multiple_of(time_step) {
            return Err(ContractError::new(
                "conditions.duration_s must be a whole multiple of numerics.time_step_s",
            ));
        }
        let steps = self.step_count();
        if steps > MAX_DUMMY_STEPS {
            return Err(ContractError::new(format!(
                "the dummy model permits at most {MAX_DUMMY_STEPS} time steps"
            )));
        }
        let cells = self.domain.grid.cell_count();
        if cells > MAX_DUMMY_CELLS {
            return Err(ContractError::new(format!(
                "the dummy model permits at most {MAX_DUMMY_CELLS} grid cells"
            )));
        }
        if cells * u64::from(steps) > MAX_DUMMY_CELL_STEPS {
            return Err(ContractError::new(format!(
                "the dummy model permits at most {MAX_DUMMY_CELL_STEPS} grid cells times time steps"
            )));
        }
        if let DummyWarning::AtStep { step } = &self.numerics.warning
            && step.get() > steps
        {
            return Err(ContractError::new(format!(
                "numerics.warning.step must be at most {steps} for this study"
            )));
        }
        if !steps.is_multiple_of(self.outputs.every_steps.get()) {
            return Err(ContractError::new(
                "outputs.every_steps must divide the number of time steps",
            ));
        }
        Ok(())
    }

    fn validate_boundaries(&self) -> Result<(), ContractError> {
        let grid = &self.domain.grid;
        for (edge, length) in [
            (Edge::North, grid.columns.get()),
            (Edge::East, grid.rows.get()),
            (Edge::South, grid.columns.get()),
            (Edge::West, grid.rows.get()),
        ] {
            let mut segments: Vec<_> = self
                .conditions
                .boundaries
                .iter()
                .filter(|segment| segment.edge == edge)
                .collect();
            segments.sort_unstable_by_key(|segment| segment.start_index.get());
            let mut next_index = 0;
            for segment in segments {
                let end_index = segment.end_index_exclusive.get();
                if segment.start_index.get() != next_index
                    || end_index <= next_index
                    || end_index > length
                {
                    return Err(boundary_coverage_error(edge, length));
                }
                next_index = end_index;
            }
            if next_index != length {
                return Err(boundary_coverage_error(edge, length));
            }
        }
        Ok(())
    }

    fn validate_outputs(&self) -> Result<(), ContractError> {
        if self.outputs.fields.is_empty() {
            return Err(ContractError::new(
                "outputs.fields must contain at least one field",
            ));
        }
        for (index, field) in self.outputs.fields.iter().enumerate() {
            if self.outputs.fields[..index]
                .iter()
                .any(|previous| previous.name == field.name)
            {
                return Err(ContractError::new(
                    "outputs.fields must have distinct names",
                ));
            }
            if field.unit != field.name.unit() {
                return Err(ContractError::new(format!(
                    "outputs.fields[{index}].unit must be {} for this field",
                    field.name.unit().as_str()
                )));
            }
            if matches!(
                field.dimensions,
                FieldDimensions::HorizontalGrid {
                    vertical: VerticalSampling::Elevation { .. }
                }
            ) && self.domain.vertical_datum == VerticalDatum::Unknown
            {
                return Err(ContractError::new(
                    "outputs.fields elevation sampling requires a known domain.vertical_datum",
                ));
            }
        }
        Ok(())
    }
}

fn boundary_coverage_error(edge: Edge, length: u32) -> ContractError {
    ContractError::new(format!(
        "conditions.boundaries must cover the {} edge from 0 to {length} without gaps, overlap or empty segments",
        edge.as_str()
    ))
}

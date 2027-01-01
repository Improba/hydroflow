//! Versioned input shared by the CLI, API and MCP.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    contract::{Count, Finite, Index, Label, Positive, Timestamp, Version1, present},
    coordinates::{PixelRegistration, ProjectedCrs, RowOrder, VerticalDatum},
    hydraulic::{Boundary, Manning, Scheme, Structure, cfl_schema, depths_schema},
};

mod exclusion_mask;
mod geometry;
mod hazard;
mod outline;
mod refinement;
pub(crate) mod spatial;
mod terrain_metadata;
mod validation;

pub use exclusion_mask::{
    ExclusionMask, ExclusionMaskProvenance, ExclusionMaskRegistration, ExclusionPosition,
    ProbeApplicability, ProbeApplicabilityReason,
};
pub use geometry::{GridAxis, Probe, Section, StudyPoint};
pub use hazard::{Hazard, MAX_HAZARD_THRESHOLDS};
pub use refinement::{
    FineGround, MAX_GROUND_SAMPLES, Refinement, RefinementReport, Zone, ZoneReport,
};
use spatial::{PixelRegistrationWire, ProjectedCrsWire, RowOrderWire, vertical_datum};
pub use terrain_metadata::{BedDeclaration, TerrainMetadata};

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
    /// Two-dimensional depth-averaged shallow-water flow.
    #[serde(rename = "swe_2d")]
    Swe2d,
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
    /// The full computational rectangle and its georeferencing.
    pub grid: Grid,
    pub terrain: Terrain,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "TerrainMetadata")]
    pub terrain_metadata: Option<TerrainMetadata>,
    /// Optional spatial evidence for the applicability of point readings.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "ExclusionMask")]
    pub exclusion_mask: Option<Box<ExclusionMask>>,
    /// Named points in the study's projected coordinate system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<Probe>,
    /// Named straight sections in the study's projected coordinate system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
    /// Hydraulic structures, for the staggered scheme only. Their lines give easting then northing in the study's projected coordinate system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structures: Vec<Structure>,
    /// Zones where cells are finer, for the staggered scheme only. Omit to keep the grid whole.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Refinement")]
    pub refinement: Option<Box<Refinement>>,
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
    SyntheticFlat {
        elevation_m: Finite,
    },
    /// One bed elevation per cell in the grid's storage order.
    Grid {
        #[schemars(length(min = 1))]
        elevation_m: Vec<Finite>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Conditions {
    pub start_time_utc: Timestamp,
    pub duration_s: Count,
    /// Segments partition the four edges of the rectangular grid.
    pub boundaries: Vec<BoundarySegment>,
    /// Initial water state for the hydraulic model.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "InitialWater")]
    pub initial: Option<InitialWater>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InitialWater {
    /// Cell depths in metres.
    #[schemars(schema_with = "depths_schema")]
    pub depth_m: Vec<Finite>,
    /// Discharge per unit width in m²/s, positive eastward.
    #[schemars(length(min = 1))]
    pub qx_m2_s: Vec<Finite>,
    /// Discharge per unit width in m²/s, positive northward.
    #[schemars(length(min = 1))]
    pub qy_m2_s: Vec<Finite>,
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

/// Boundary metadata or hydraulic condition for a segment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BoundaryCondition {
    Wall {},
    Open {},
    Hydraulic { value: Boundary },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "dummy numerics with time_step_s and warning, or hydraulic numerics with gravity, cfl, dry_depth and threads"
)]
pub enum Numerics {
    Dummy {
        /// Fixed length of one dummy time step in whole seconds.
        time_step_s: Count,
        warning: DummyWarning,
    },
    Hydraulic {
        #[schemars(with = "Positive")]
        gravity: f64,
        #[schemars(schema_with = "cfl_schema")]
        cfl: f64,
        #[schemars(with = "Positive")]
        dry_depth: f64,
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "Manning")]
        manning: Option<Manning>,
        /// Numerical scheme. Omit for the first-order scheme.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "Scheme")]
        scheme: Option<Scheme>,
        /// Maximum integration time in milliseconds per invocation.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "Count")]
        max_runtime_ms: Option<Count>,
        #[schemars(schema_with = "thread_count_schema")]
        threads: Count,
    },
}

/// Largest hydraulic grid, for example 40 by 40 km at 20 m. Archive size
/// limits derive from it. See docs/contracts/resume.md.
pub const MAX_HYDRAULIC_CELLS: u64 = 4_000_000;

/// Resource bound for user-selected local parallelism.
pub const MAX_THREADS: u32 = 64;

fn thread_count_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({"type":"integer","minimum":1,"maximum":MAX_THREADS})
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
    /// Store initial and final states with a regular interval in dummy steps or hydraulic seconds.
    pub every_steps: Count,
    pub fields: Vec<OutputField>,
    /// Maxima, arrival times and durations for flood hazard maps. Omit to skip them.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Hazard")]
    pub hazard: Option<Hazard>,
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
    Depth,
    VelocityEast,
    VelocityNorth,
}

impl FieldName {
    pub const fn unit(self) -> FieldUnit {
        match self {
            Self::DummySignal => FieldUnit::Dimensionless,
            Self::Depth => FieldUnit::Metres,
            Self::DummyEastComponent
            | Self::DummyNorthComponent
            | Self::VelocityEast
            | Self::VelocityNorth => FieldUnit::MetresPerSecond,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
pub enum FieldUnit {
    #[serde(rename = "1")]
    Dimensionless,
    #[serde(rename = "m")]
    Metres,
    #[serde(rename = "m/s")]
    MetresPerSecond,
}

impl FieldUnit {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Dimensionless => "1",
            Self::Metres => "m",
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
        match self.numerics {
            Numerics::Dummy { time_step_s, .. } => {
                self.conditions.duration_s.get() / time_step_s.get()
            }
            Numerics::Hydraulic { .. } => self.conditions.duration_s.get(),
        }
    }

    /// Time between stored frames for a validated study in whole seconds.
    pub fn period_s(&self) -> u32 {
        let period = self.outputs.every_steps.get();
        match self.numerics {
            Numerics::Dummy { time_step_s, .. } => period * time_step_s.get(),
            Numerics::Hydraulic { .. } => period,
        }
    }

    /// Number of computational workers requested by a validated study.
    pub fn threads(&self) -> u32 {
        match self.numerics {
            Numerics::Dummy { .. } => 1,
            Numerics::Hydraulic { threads, .. } => threads.get(),
        }
    }

    /// Wall-clock integration limit for this study, in milliseconds.
    pub fn runtime_ms(&self) -> Option<u32> {
        match self.numerics {
            Numerics::Dummy { .. } => None,
            Numerics::Hydraulic { max_runtime_ms, .. } => max_runtime_ms.map(Count::get),
        }
    }
}

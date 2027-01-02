use std::collections::BTreeSet;

use hydroflow_model::{
    contract::{Count, Finite, Timestamp},
    coordinates::VerticalDatum,
    hydraulic::{Boundary, Scheme},
    study::{
        BedDeclaration, BoundaryCondition, DummyWarning, Grid, Numerics, Outputs, Study, Terrain,
    },
};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StudyAssumptions {
    pub projected_crs_epsg: u32,
    pub vertical_datum_epsg: Option<u32>,
    pub grid: Grid,
    pub terrain: TerrainAssumption,
    pub bed_declaration: Option<BedDeclaration>,
    pub uses_exclusion_mask: bool,
    pub start_time_utc: Timestamp,
    pub duration_s: Count,
    pub initial_water_recorded: bool,
    pub boundary_segment_count: usize,
    pub boundary_kinds: Vec<BoundaryKind>,
    /// Number of declared hydraulic structures. Omitted without any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structure_count: Option<usize>,
    /// Number of zones with finer cells. Omitted without any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fine_zone_count: Option<usize>,
    pub numerics: NumericalAssumptions,
    pub outputs: Outputs,
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TerrainAssumption {
    SyntheticFlat { elevation_m: Finite },
    Grid {},
}

#[derive(Clone, Copy, Debug, Eq, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryKind {
    Wall,
    Open,
    Outflow,
    Level,
    Discharge,
    SupercriticalInflow,
    Periodic,
    RiverInflow,
    RiverLevel,
    NormalDepth,
}

impl BoundaryKind {
    fn classify(condition: &BoundaryCondition) -> Self {
        match condition {
            BoundaryCondition::Wall {} => Self::Wall,
            BoundaryCondition::Open {} => Self::Open,
            BoundaryCondition::Hydraulic { value } => match value {
                Boundary::Wall => Self::Wall,
                Boundary::Outflow => Self::Outflow,
                Boundary::Level { .. } => Self::Level,
                Boundary::Discharge { .. } => Self::Discharge,
                Boundary::SupercriticalInflow { .. } => Self::SupercriticalInflow,
                Boundary::Periodic { .. } => Self::Periodic,
                Boundary::RiverInflow { .. } => Self::RiverInflow,
                Boundary::RiverLevel { .. } => Self::RiverLevel,
                Boundary::NormalDepth { .. } => Self::NormalDepth,
                Boundary::Partition { .. } | Boundary::Segments { .. } => {
                    unreachable!("solver-only boundary has no study representation")
                }
            },
        }
    }
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NumericalAssumptions {
    Dummy {
        time_step_s: Count,
        warning: DummyWarning,
    },
    Hydraulic {
        gravity: f64,
        cfl: f64,
        dry_depth: f64,
        threads: Count,
        max_runtime_ms: Option<Count>,
        /// Omitted for the first-order scheme.
        #[serde(skip_serializing_if = "Option::is_none")]
        scheme: Option<Scheme>,
        manning: Option<ManningAssumption>,
    },
}

#[derive(Debug, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManningAssumption {
    pub default_n: f64,
    pub zone_override_count: usize,
}

impl StudyAssumptions {
    pub(super) fn from_study(study: &Study) -> Self {
        let domain = &study.domain;
        let conditions = &study.conditions;
        let terrain = match domain.terrain {
            Terrain::SyntheticFlat { elevation_m } => {
                TerrainAssumption::SyntheticFlat { elevation_m }
            }
            Terrain::Grid { .. } => TerrainAssumption::Grid {},
        };
        let vertical_datum_epsg = match domain.vertical_datum {
            VerticalDatum::Unknown => None,
            VerticalDatum::Epsg(code) => Some(code.get()),
        };
        let numerics = match &study.numerics {
            Numerics::Dummy {
                time_step_s,
                warning,
            } => NumericalAssumptions::Dummy {
                time_step_s: *time_step_s,
                warning: warning.clone(),
            },
            Numerics::Hydraulic {
                gravity,
                cfl,
                dry_depth,
                threads,
                max_runtime_ms,
                manning,
                scheme,
            } => NumericalAssumptions::Hydraulic {
                gravity: *gravity,
                cfl: *cfl,
                dry_depth: *dry_depth,
                threads: *threads,
                max_runtime_ms: *max_runtime_ms,
                scheme: scheme.clone(),
                manning: manning.as_ref().map(|manning| ManningAssumption {
                    default_n: manning.default.n,
                    zone_override_count: manning.zones.len(),
                }),
            },
        };
        let boundary_kinds = conditions
            .boundaries
            .iter()
            .map(|segment| BoundaryKind::classify(&segment.condition))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Self {
            projected_crs_epsg: domain.projected_crs.epsg.get(),
            vertical_datum_epsg,
            grid: domain.grid.clone(),
            terrain,
            bed_declaration: domain
                .terrain_metadata
                .as_ref()
                .map(|metadata| metadata.bed.clone()),
            uses_exclusion_mask: domain.exclusion_mask.is_some(),
            start_time_utc: conditions.start_time_utc.clone(),
            duration_s: conditions.duration_s,
            initial_water_recorded: conditions.initial.is_some(),
            boundary_segment_count: conditions.boundaries.len(),
            boundary_kinds,
            structure_count: Some(domain.structures.len()).filter(|&count| count > 0),
            fine_zone_count: domain.refinement.as_ref().map(|r| r.zones.len()),
            numerics,
            outputs: study.outputs.clone(),
        }
    }
}

use super::{
    BoundaryCondition, BoundarySegment, DummyWarning, Edge, FieldDimensions, FieldName,
    MAX_HYDRAULIC_CELLS, Model, Numerics, RefinementReport, Study, Terrain, VerticalSampling,
    refinement::southwest,
};
use crate::{
    contract::{ContractError, Finite},
    coordinates::{RowOrder, VerticalDatum},
    hydraulic::{Boundaries, Boundary, HydraulicStudy, Manning, Stop, Structure},
};

const MAX_DUMMY_CELLS: u64 = 240_000;
const MAX_DUMMY_STEPS: u32 = 100_000;
const MAX_DUMMY_CELL_STEPS: u64 = 24_000_000;
const MAX_OUTPUT_INTERVALS: u32 = 100_000;
const MAX_CELL_INTERVALS: u64 = 500_000_000;

impl Study {
    /// Check relationships that cannot be expressed as individual field constraints.
    /// Call after deserializing and before accepting a study for execution.
    pub fn validate(&self) -> Result<(), ContractError> {
        match self.model {
            Model::Dummy => self.validate_dummy(),
            Model::Swe2d => self.hydraulic_study().map(|_| ()),
        }
    }

    fn validate_dummy(&self) -> Result<(), ContractError> {
        self.domain.validate_geometry()?;
        if !matches!(self.domain.terrain, Terrain::SyntheticFlat { .. }) {
            return Err(ContractError::new(
                "model dummy requires domain.terrain.kind synthetic_flat",
            ));
        }
        self.validate_terrain_metadata()?;
        if self.conditions.initial.is_some() {
            return Err(ContractError::new(
                "conditions.initial is supported only with model swe_2d",
            ));
        }
        if !self.domain.structures.is_empty() {
            return Err(ContractError::new(
                "domain.structures is supported only with model swe_2d",
            ));
        }
        if self.domain.refinement.is_some() {
            return Err(ContractError::new(
                "domain.refinement is supported only with model swe_2d",
            ));
        }
        let Numerics::Dummy {
            time_step_s,
            warning,
        } = &self.numerics
        else {
            return Err(ContractError::new(
                "model dummy requires numerics.time_step_s and numerics.warning",
            ));
        };
        self.validate_dummy_schedule(time_step_s.get(), warning)?;
        for edge in [Edge::North, Edge::East, Edge::South, Edge::West] {
            self.edge_segments(edge)?;
        }
        if self
            .conditions
            .boundaries
            .iter()
            .any(|segment| matches!(segment.condition, BoundaryCondition::Hydraulic { .. }))
        {
            return Err(ContractError::new(
                "model dummy requires wall or open conditions on every boundary segment",
            ));
        }
        self.validate_outputs()
    }

    fn validate_dummy_schedule(
        &self,
        time_step: u32,
        warning: &DummyWarning,
    ) -> Result<(), ContractError> {
        let duration = self.conditions.duration_s.get();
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
        if let DummyWarning::AtStep { step } = warning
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

    /// Validate and convert a hydraulic study to the solver's south-to-north row order.
    /// For mixed edges the result contains a solver-only face mask. Serialize
    /// the original Study for replay, since verification JSON has no such mask.
    pub fn hydraulic_study(&self) -> Result<HydraulicStudy, ContractError> {
        self.refined_study().map(|(study, _)| study)
    }

    /// As [`Self::hydraulic_study`], with how the fine zones were fitted to the grid.
    pub fn refined_study(
        &self,
    ) -> Result<(HydraulicStudy, Option<RefinementReport>), ContractError> {
        if self.model != Model::Swe2d {
            return Err(ContractError::new(
                "hydraulic conversion requires model swe_2d",
            ));
        }
        self.domain.validate_geometry()?;
        let grid = &self.domain.grid;
        if grid.row_order != RowOrder::NorthToSouth {
            return Err(ContractError::new(
                "model swe_2d requires domain.grid.row_order north_to_south",
            ));
        }
        let Numerics::Hydraulic {
            gravity,
            cfl,
            dry_depth,
            manning,
            scheme,
            threads,
            ..
        } = &self.numerics
        else {
            return Err(ContractError::new(
                "model swe_2d requires numerics.gravity, cfl, dry_depth and threads",
            ));
        };
        if threads.get() > super::MAX_THREADS {
            return Err(ContractError::new(format!(
                "numerics.threads must be at most {} for model swe_2d",
                super::MAX_THREADS
            )));
        }
        if self.domain.refinement.is_some() && threads.get() != 1 {
            return Err(ContractError::new(
                "domain.refinement runs on one thread. Set numerics.threads to 1",
            ));
        }
        self.validate_hydraulic_schedule()?;
        self.validate_outputs()?;
        let boundaries = Boundaries {
            north: self.hydraulic_edge(Edge::North)?,
            east: self.hydraulic_edge(Edge::East)?,
            south: self.hydraulic_edge(Edge::South)?,
            west: self.hydraulic_edge(Edge::West)?,
        };
        let Terrain::Grid { elevation_m } = &self.domain.terrain else {
            return Err(ContractError::new(
                "model swe_2d requires domain.terrain.kind grid",
            ));
        };
        self.validate_terrain_metadata()?;
        let initial =
            self.conditions.initial.as_ref().ok_or_else(|| {
                ContractError::new("conditions.initial is required for model swe_2d")
            })?;
        let nx = grid.columns.get() as usize;
        let ny = grid.rows.get() as usize;
        let cells = nx * ny;
        for (field, values) in [
            ("domain.terrain.elevation_m", elevation_m),
            ("conditions.initial.depth_m", &initial.depth_m),
            ("conditions.initial.qx_m2_s", &initial.qx_m2_s),
            ("conditions.initial.qy_m2_s", &initial.qy_m2_s),
        ] {
            validate_array_length(field, cells, values.len())?;
        }
        if let Some(index) = initial.depth_m.iter().position(|depth| depth.get() < 0.0) {
            return Err(ContractError::new(format!(
                "conditions.initial.depth_m[{index}] must be nonnegative"
            )));
        }
        if let Some(manning) = manning
            && !manning.zone_ids.is_empty()
        {
            validate_array_length("numerics.manning.zone_ids", cells, manning.zone_ids.len())?;
        }
        let manning = manning.as_ref().map(|manning| Manning {
            default: manning.default.clone(),
            zones: manning.zones.clone(),
            zone_ids: manning
                .zone_ids
                .rchunks_exact(nx)
                .flatten()
                .copied()
                .collect(),
        });
        let flip = |values: &[Finite]| {
            values
                .rchunks_exact(nx)
                .flatten()
                .map(|value| value.get())
                .collect()
        };
        let mut hydraulic = HydraulicStudy {
            schema_version: 1,
            nx,
            ny,
            dx: grid.cell_width_m.get(),
            dy: grid.cell_height_m.get(),
            gravity: *gravity,
            cfl: *cfl,
            dry_depth: *dry_depth,
            bed: flip(elevation_m),
            h: flip(&initial.depth_m),
            qx: flip(&initial.qx_m2_s),
            qy: flip(&initial.qy_m2_s),
            manning,
            scheme: scheme.clone(),
            structures: self.local_structures()?,
            division: None,
            boundaries: Some(boundaries),
            stop: Stop::Time(f64::from(self.conditions.duration_s.get())),
        };
        // Report a fault of the study itself before those of its zones.
        hydraulic.validate()?;
        let Some(refinement) = &self.domain.refinement else {
            return Ok((hydraulic, None));
        };
        let report = refinement.resolve(grid, &mut hydraulic)?;
        hydraulic.validate()?;
        Ok((hydraulic, Some(report)))
    }

    /// Structures with their lines measured from the southwest corner of the grid.
    fn local_structures(&self) -> Result<Vec<Structure>, ContractError> {
        let origin = southwest(&self.domain.grid)?;
        let mut structures = self.domain.structures.clone();
        for [x, y] in structures.iter_mut().flat_map(|s| &mut s.line) {
            *x -= origin[0];
            *y -= origin[1];
        }
        Ok(structures)
    }

    fn validate_terrain_metadata(&self) -> Result<(), ContractError> {
        if let Some(metadata) = &self.domain.terrain_metadata {
            metadata.validate(matches!(&self.domain.terrain, Terrain::Grid { .. }))?;
        }
        let refinement = self.domain.refinement.as_ref();
        if let Some(ground) = refinement.and_then(|refinement| refinement.ground.as_ref())
            && let Some(provenance) = &ground.provenance
        {
            self.domain.accepts_elevations(provenance.vertical_epsg())?;
        }
        Ok(())
    }

    fn validate_hydraulic_schedule(&self) -> Result<(), ContractError> {
        let duration = self.conditions.duration_s.get();
        let period = self.period_s();
        if !duration.is_multiple_of(period) {
            return Err(ContractError::new(
                "outputs.every_steps is measured in seconds and must divide conditions.duration_s",
            ));
        }
        let intervals = duration / period;
        if intervals > MAX_OUTPUT_INTERVALS {
            return Err(ContractError::new(format!(
                "model swe_2d permits at most {MAX_OUTPUT_INTERVALS} output intervals"
            )));
        }
        let cells = self.domain.grid.cell_count();
        if cells > MAX_HYDRAULIC_CELLS {
            return Err(ContractError::new(format!(
                "model swe_2d permits at most {MAX_HYDRAULIC_CELLS} grid cells"
            )));
        }
        if cells * u64::from(intervals) > MAX_CELL_INTERVALS {
            return Err(ContractError::new(format!(
                "model swe_2d permits at most {MAX_CELL_INTERVALS} grid cells times output intervals"
            )));
        }
        Ok(())
    }

    fn hydraulic_edge(&self, edge: Edge) -> Result<Boundary, ContractError> {
        let segments = self.edge_segments(edge)?;
        let mut parts = Vec::with_capacity(segments.len());
        let mut faces = Vec::new();
        for (part, segment) in (0..).zip(&segments) {
            let condition = match &segment.condition {
                BoundaryCondition::Wall {} => &Boundary::Wall,
                BoundaryCondition::Hydraulic {
                    value: Boundary::Partition { .. } | Boundary::Segments { .. },
                } => {
                    return Err(ContractError::new(
                        "use conditions.boundaries segments to partition a study edge",
                    ));
                }
                BoundaryCondition::Hydraulic { value } => value,
                BoundaryCondition::Open {} => {
                    return Err(ContractError::new(format!(
                        "conditions.boundaries on the {} edge must specify wall or a hydraulic condition",
                        edge.as_str()
                    )));
                }
            };
            if segments.len() == 1 {
                return Ok(condition.clone());
            }
            if matches!(condition, Boundary::Periodic { .. }) {
                return Err(ContractError::new(format!(
                    "conditions.boundaries does not allow a periodic condition on a segmented {} edge. Use one full segment",
                    edge.as_str()
                )));
            }
            parts.push(condition.clone());
            faces.resize(segment.end_index_exclusive.get() as usize, part);
        }
        // Keep uniform partitions on the same execution path as whole sides.
        for whole in [Boundary::Wall, Boundary::Outflow] {
            if parts.iter().all(|part| *part == whole) {
                return Ok(whole);
            }
        }
        if matches!(edge, Edge::West | Edge::East) {
            faces.reverse();
        }
        if parts
            .iter()
            .all(|part| matches!(part, Boundary::Wall | Boundary::Outflow))
        {
            let outflow = faces
                .into_iter()
                .map(|part: u32| parts[part as usize] == Boundary::Outflow)
                .collect();
            return Ok(Boundary::Partition { outflow });
        }
        Ok(Boundary::Segments { parts, faces })
    }

    fn edge_segments(&self, edge: Edge) -> Result<Vec<&BoundarySegment>, ContractError> {
        let grid = &self.domain.grid;
        let length = match edge {
            Edge::North | Edge::South => grid.columns.get(),
            Edge::West | Edge::East => grid.rows.get(),
        };
        let mut segments: Vec<_> = self
            .conditions
            .boundaries
            .iter()
            .filter(|segment| segment.edge == edge)
            .collect();
        segments.sort_unstable_by_key(|segment| segment.start_index.get());
        let mut next_index = 0;
        for segment in &segments {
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
        Ok(segments)
    }

    fn validate_outputs(&self) -> Result<(), ContractError> {
        self.validate_hazard()?;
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
            let field_model = match field.name {
                FieldName::DummySignal
                | FieldName::DummyEastComponent
                | FieldName::DummyNorthComponent => Model::Dummy,
                FieldName::Depth | FieldName::VelocityEast | FieldName::VelocityNorth => {
                    Model::Swe2d
                }
            };
            if field_model != self.model {
                return Err(ContractError::new(format!(
                    "outputs.fields[{index}].name is incompatible with the study model"
                )));
            }
            if field.unit != field.name.unit() {
                return Err(ContractError::new(format!(
                    "outputs.fields[{index}].unit must be {} for this field",
                    field.name.unit().as_str()
                )));
            }
            if self.model == Model::Swe2d
                && !matches!(
                    field.dimensions,
                    FieldDimensions::HorizontalGrid {
                        vertical: VerticalSampling::DepthAverage {}
                    }
                )
            {
                return Err(ContractError::new(format!(
                    "outputs.fields[{index}].dimensions must select a horizontal grid with depth_average sampling for model swe_2d"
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

fn validate_array_length(field: &str, expected: usize, actual: usize) -> Result<(), ContractError> {
    if expected != actual {
        return Err(ContractError::new(format!(
            "{field} must have {expected} values, found {actual}"
        )));
    }
    Ok(())
}

fn boundary_coverage_error(edge: Edge, length: u32) -> ContractError {
    ContractError::new(format!(
        "conditions.boundaries must cover the {} edge from 0 to {length} without gaps, overlap or empty segments",
        edge.as_str()
    ))
}

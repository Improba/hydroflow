use std::collections::BTreeMap;

use hydroflow_model::{
    contract::{Finite, Label},
    study::{FieldUnit, StudyPoint, Terrain},
};
use hydroflow_store::RunArchive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    Frame, PointValues, SampleCell, Sampling, SamplingSource, Wetness, elapsed_at, hydraulic_field,
    named_section,
};
use crate::{Result, fine_cells::divided_cells};

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(tag = "target", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProfileInput {
    Section {
        id: Label,
        frame_index: usize,
    },
    Segment {
        start: StudyPoint,
        end: StudyPoint,
        frame_index: usize,
    },
}

#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SampledProfile {
    pub source: SamplingSource,
    pub id: Option<Label>,
    pub start: StudyPoint,
    pub end: StudyPoint,
    pub length_m: Finite,
    pub frame_index: usize,
    pub elapsed_s: Option<u32>,
    pub units: ProfileUnits,
    pub spans: Vec<ProfileSpan>,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct ProfileUnits {
    pub distance: FieldUnit,
    pub bed: FieldUnit,
    pub depth: FieldUnit,
    pub surface: FieldUnit,
    pub velocity: FieldUnit,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct ProfileSpan {
    pub cell: SampleCell,
    pub start_distance_m: f64,
    pub end_distance_m: f64,
    pub bed_m: Finite,
    /// Water level. In a divided cell it comes from the wet fine cells, not from `bed_m` and the
    /// mean depth, and is null in a run that did not store it.
    pub surface_m: Option<Finite>,
    #[serde(flatten)]
    pub values: PointValues,
}

/// Read a directed profile at an exact stored instant. The spans follow the
/// same grid-edge walk as signed discharge, in start-to-end order. An archive
/// without saved snapshots still supplies its resolved bed elevations.
pub fn sample_profile(archive: &RunArchive, input: &ProfileInput) -> Result<SampledProfile> {
    let study = archive.study();
    let (id, start, end, frame_index) = match input {
        ProfileInput::Section { id, frame_index } => {
            let (start, end) = named_section(study, id)?;
            (Some(id.clone()), start, end, *frame_index)
        }
        ProfileInput::Segment {
            start,
            end,
            frame_index,
        } => (None, *start, *end, *frame_index),
    };
    let sampling = Sampling::new(&study.domain.grid, start, end)?;
    let source = SamplingSource::new(archive);
    let mut elapsed_s = None;
    let mut frame = None;
    // Divided cells of the study, with their level once a frame is read.
    let mut divided = BTreeMap::new();
    if let Some(reader) = archive.fields().filter(|fields| fields.frame_count() > 0) {
        elapsed_s = Some(elapsed_at(archive, frame_index)?);
        frame = Some(Frame::read(study, reader, frame_index, hydraulic_field)?);
        if study.domain.refinement.is_some() {
            let stored = reader.read_divided_level(frame_index)?;
            let level = |cell: usize| Finite::new(stored.as_ref()?[cell]).ok();
            divided = divided_cells(&study.hydraulic_study()?)
                .map(|cell| (cell, level(cell)))
                .collect();
        }
    }

    let mut spans = Vec::new();
    sampling.visit_spans(|span| {
        let bed_m = match &study.domain.terrain {
            Terrain::SyntheticFlat { elevation_m } => *elevation_m,
            Terrain::Grid { elevation_m } => elevation_m[span.index],
        };
        let values = PointValues::at(study, frame.as_ref().map(|frame| (frame, span.index)));
        let surface_m = if let Some(level) = divided.get(&span.index) {
            *level
        } else if matches!(values.wetness, Wetness::Wet | Wetness::ThinFilm) {
            values
                .depth_m
                .and_then(|depth| Finite::new(bed_m.get() + depth.get()).ok())
        } else {
            None
        };
        spans.push(ProfileSpan {
            cell: SampleCell {
                row: span.row,
                column: span.column,
            },
            start_distance_m: span.start_m,
            end_distance_m: span.end_m,
            bed_m,
            surface_m,
            values,
        });
    });
    Ok(SampledProfile {
        source,
        id,
        start,
        end,
        length_m: Finite::new(sampling.length())?,
        frame_index,
        elapsed_s,
        units: ProfileUnits {
            distance: FieldUnit::Metres,
            bed: FieldUnit::Metres,
            depth: FieldUnit::Metres,
            surface: FieldUnit::Metres,
            velocity: FieldUnit::MetresPerSecond,
        },
        spans,
    })
}

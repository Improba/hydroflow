//! Sample the exact stored field snapshots of a verified archive.

mod profile;
#[cfg(test)]
mod tests;

use hydroflow_model::{
    contract::{Finite, Label, Timestamp},
    manifest::{RunId, RunState},
    study::{FieldName, FieldUnit, Model, Numerics, ProbeApplicability, Study, StudyPoint},
};
use hydroflow_store::RunArchive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    ResultQuality, result_quality,
    series::{
        frame::{Frame, cell_index, share_frames, speed},
        section::Sampling,
    },
};
use crate::{
    Error, Result,
    fine_cells::{SECTION_NOTE, divided_mask},
};

pub use profile::{ProfileInput, ProfileSpan, ProfileUnits, SampledProfile, sample_profile};

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(tag = "target", rename_all = "snake_case", deny_unknown_fields)]
pub enum SeriesInput {
    Point { point: StudyPoint },
    Probe { id: Label },
    Section { id: Label },
    Segment { start: StudyPoint, end: StudyPoint },
}

#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SampledSeries {
    pub source: SamplingSource,
    pub data: SeriesData,
}

#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SamplingSource {
    pub run_id: RunId,
    pub state: RunState,
    pub quality: ResultQuality,
    pub model: Model,
    pub start_time_utc: Timestamp,
    pub stored_frames: usize,
    pub scheduled_frames: u32,
    pub period_s: u32,
    pub interval: Option<SampleInterval>,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SampleInterval {
    pub first_elapsed_s: u32,
    pub last_elapsed_s: u32,
}

impl SamplingSource {
    fn new(archive: &RunArchive) -> Self {
        let run = archive.manifest();
        let study = archive.study();
        let stored_frames = archive.fields().map_or(0, |fields| fields.frame_count());
        let interval = archive.fields().and_then(|fields| {
            Some(SampleInterval {
                first_elapsed_s: fields.elapsed_s(0)?,
                last_elapsed_s: fields.elapsed_s(stored_frames.checked_sub(1)?)?,
            })
        });
        Self {
            run_id: run.run_id.clone(),
            state: run.state,
            quality: result_quality(run),
            model: run.model,
            start_time_utc: study.conditions.start_time_utc.clone(),
            stored_frames,
            scheduled_frames: study.step_count() / study.outputs.every_steps.get() + 1,
            period_s: study.period_s(),
            interval,
        }
    }
}

#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SeriesData {
    Point {
        point: StudyPoint,
        id: Option<Label>,
        cell: Option<SampleCell>,
        applicability: ProbeApplicability,
        units: PointUnits,
        samples: Vec<PointSample>,
        peaks: PointPeaks,
    },
    Section {
        id: Option<Label>,
        start: StudyPoint,
        end: StudyPoint,
        unit: DischargeUnit,
        samples: Vec<SectionSample>,
        peak: Option<Peak>,
        /// What the discharge rests on. Omitted when the line meets no divided cell.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SampleCell {
    pub row: u32,
    pub column: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct PointUnits {
    pub depth: FieldUnit,
    pub velocity: FieldUnit,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub enum DischargeUnit {
    #[serde(rename = "m3/s")]
    CubicMetresPerSecond,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Wetness {
    Wet,
    Dry,
    ThinFilm,
    Missing,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct PointValues {
    pub depth_m: Option<Finite>,
    pub velocity_east_m_s: Option<Finite>,
    pub velocity_north_m_s: Option<Finite>,
    pub speed_m_s: Option<Finite>,
    pub wetness: Wetness,
}

impl PointValues {
    fn at(study: &Study, sample: Option<(&Frame, usize)>) -> Self {
        let value = |name| {
            let (frame, cell) = sample?;
            let values = frame.values(name)?;
            Finite::new(values[cell]).ok()
        };
        let depth_m = value(FieldName::Depth);
        let velocity_east_m_s = value(FieldName::VelocityEast);
        let velocity_north_m_s = value(FieldName::VelocityNorth);
        let speed_m_s = velocity_east_m_s
            .zip(velocity_north_m_s)
            .and_then(|(east, north)| speed(east.get(), north.get()));
        let wetness = match (&study.numerics, depth_m.map(Finite::get)) {
            (Numerics::Hydraulic { dry_depth, .. }, Some(depth)) if depth > *dry_depth => {
                Wetness::Wet
            }
            (Numerics::Hydraulic { .. }, Some(depth)) if depth > 0.0 => Wetness::ThinFilm,
            (Numerics::Hydraulic { .. }, Some(0.0)) => Wetness::Dry,
            _ => Wetness::Missing,
        };
        Self {
            depth_m,
            velocity_east_m_s,
            velocity_north_m_s,
            speed_m_s,
            wetness,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct PointSample {
    pub frame_index: usize,
    pub elapsed_s: u32,
    #[serde(flatten)]
    pub values: PointValues,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SectionSample {
    pub frame_index: usize,
    pub elapsed_s: u32,
    pub discharge_m3_s: Option<Finite>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct PointPeaks {
    pub depth: Option<Peak>,
    pub speed: Option<Peak>,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct Peak {
    pub frame_index: usize,
    pub elapsed_s: u32,
    pub value: Finite,
}

impl Peak {
    fn update(peak: &mut Option<Self>, frame_index: usize, elapsed_s: u32, value: Option<Finite>) {
        if let Some(value) = value
            && peak.is_none_or(|previous| value.get() > previous.value.get())
        {
            *peak = Some(Self {
                frame_index,
                elapsed_s,
                value,
            });
        }
    }
}

/// Sample one location or directed section at every stored instant. The verified
/// study bounds the archive frame count and grid size.
pub fn sample_series(archive: &RunArchive, input: &SeriesInput) -> Result<SampledSeries> {
    let study = archive.study();
    let data = match input {
        SeriesInput::Point { point } => point_series(archive, None, *point)?,
        SeriesInput::Probe { id } => {
            let probe = study
                .domain
                .probes
                .iter()
                .find(|probe| probe.id == *id)
                .ok_or_else(|| {
                    Error::NotFound(format!("probe {:?} is not in this run", id.as_str()))
                })?;
            point_series(archive, Some(id.clone()), probe.point)?
        }
        SeriesInput::Section { id } => {
            let (start, end) = named_section(study, id)?;
            section_series(archive, Some(id.clone()), start, end)?
        }
        SeriesInput::Segment { start, end } => section_series(archive, None, *start, *end)?,
    };
    Ok(SampledSeries {
        source: SamplingSource::new(archive),
        data,
    })
}

fn point_series(archive: &RunArchive, id: Option<Label>, point: StudyPoint) -> Result<SeriesData> {
    let study = archive.study();
    let location = cell_index(&study.domain.grid, point);
    let mut peaks = PointPeaks::default();
    let mut samples = Vec::new();
    if let Some(reader) = archive.fields() {
        let sample = |frame_index| {
            let frame = Frame::read(study, reader, frame_index, |name| {
                location.is_some() && hydraulic_field(name)
            })?;
            Ok(PointSample {
                frame_index,
                elapsed_s: elapsed_at(archive, frame_index)?,
                values: PointValues::at(study, location.map(|(_, _, index)| (&frame, index))),
            })
        };
        let parts = share_frames(reader.frame_count(), |frames| {
            frames.map(sample).collect::<Result<Vec<_>>>()
        })?;
        samples = parts.concat();
        for sample in &samples {
            let (at, elapsed_s, values) = (sample.frame_index, sample.elapsed_s, &sample.values);
            Peak::update(&mut peaks.depth, at, elapsed_s, values.depth_m);
            Peak::update(&mut peaks.speed, at, elapsed_s, values.speed_m_s);
        }
    }
    Ok(SeriesData::Point {
        point,
        id,
        cell: location.map(|(row, column, _)| SampleCell { row, column }),
        applicability: study.domain.probe_applicability(point),
        units: PointUnits {
            depth: FieldUnit::Metres,
            velocity: FieldUnit::MetresPerSecond,
        },
        samples,
        peaks,
    })
}

fn section_series(
    archive: &RunArchive,
    id: Option<Label>,
    start: StudyPoint,
    end: StudyPoint,
) -> Result<SeriesData> {
    let study = archive.study();
    let sampling = Sampling::new(&study.domain.grid, start, end)?;
    let mut peak = None;
    let mut samples = Vec::new();
    if let Some(reader) = archive.fields() {
        samples.reserve(reader.frame_count());
        for frame_index in 0..reader.frame_count() {
            let elapsed_s = elapsed_at(archive, frame_index)?;
            let frame = Frame::read(study, reader, frame_index, hydraulic_field)?;
            let discharge_m3_s = frame.discharge(&sampling);
            Peak::update(&mut peak, frame_index, elapsed_s, discharge_m3_s);
            samples.push(SectionSample {
                frame_index,
                elapsed_s,
                discharge_m3_s,
            });
        }
    }
    Ok(SeriesData::Section {
        id,
        start,
        end,
        unit: DischargeUnit::CubicMetresPerSecond,
        samples,
        peak,
        note: (sampling.meets(&divided_mask(study)?)).then(|| SECTION_NOTE.into()),
    })
}

fn named_section(study: &Study, id: &Label) -> Result<(StudyPoint, StudyPoint)> {
    let section = study
        .domain
        .sections
        .iter()
        .find(|section| section.id == *id)
        .ok_or_else(|| Error::NotFound(format!("section {:?} is not in this run", id.as_str())))?;
    Ok((section.start, section.end))
}

fn hydraulic_field(name: FieldName) -> bool {
    matches!(
        name,
        FieldName::Depth | FieldName::VelocityEast | FieldName::VelocityNorth
    )
}

fn elapsed_at(archive: &RunArchive, index: usize) -> Result<u32> {
    archive
        .fields()
        .and_then(|fields| fields.elapsed_s(index))
        .ok_or_else(|| Error::invalid(format!("field frame {index} is not stored")))
}

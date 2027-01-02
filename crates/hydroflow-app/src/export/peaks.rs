//! Per-cell maxima over the saved fields of a terminal run.

use hydroflow_model::{
    contract::Timestamp,
    manifest::{RunId, RunState},
    study::{FieldName, FieldUnit, Grid, Numerics},
};
use hydroflow_store::RunArchive;
use serde::{Deserialize, Serialize};

use super::{ResultQuality, result_quality};
use crate::{Error, Result};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PeakField {
    Depth,
    Speed,
}

impl PeakField {
    fn required_fields(self) -> &'static [FieldName] {
        match self {
            Self::Depth => &[FieldName::Depth],
            Self::Speed => &[FieldName::VelocityEast, FieldName::VelocityNorth],
        }
    }

    fn unit(self) -> FieldUnit {
        match self {
            Self::Depth => FieldUnit::Metres,
            Self::Speed => FieldUnit::MetresPerSecond,
        }
    }
}

/// Availability and wetness across the instants sampled for a cell.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum PeakCellState {
    /// There were no saved samples of the requested quantity.
    Missing = 0,
    /// Every saved depth was at or below the study's dry depth threshold.
    AllDry = 1,
    /// At least one saved depth exceeded the study's dry depth threshold.
    Wet = 2,
    /// Speed was available without a saved depth field.
    UnknownWetness = 3,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PeakMetadata {
    pub run_id: RunId,
    pub field: PeakField,
    pub unit: FieldUnit,
    pub grid: Grid,
    pub start_time_utc: Timestamp,
    pub quality: ResultQuality,
    pub state: RunState,
    /// Actual number of frames in the archive, including frames without the requested field.
    pub frame_count: usize,
    pub expected_frame_count: usize,
    /// Number of frames used to compute the requested peaks.
    pub sampled_frame_count: usize,
    /// Inclusive endpoints of the sampled interval, absent if there were no samples.
    pub first_elapsed_s: Option<u32>,
    pub last_elapsed_s: Option<u32>,
    pub period_s: u32,
    pub dry_depth_m: Option<f64>,
}

#[derive(Debug)]
pub struct PeakMap {
    pub metadata: PeakMetadata,
    /// Values in native storage order, with columns varying fastest. Missing entries
    /// use a zero placeholder and are identified by their state. All-dry cells retain
    /// their exact maxima, including any positive depth at or below the dry threshold.
    pub values: Vec<f64>,
    /// One state per value, in the same order.
    pub states: Vec<PeakCellState>,
}

/// Stream verified fields one saved instant at a time. Speed is the maximum of
/// the same-instant magnitudes of the two stored velocity components.
pub fn reduce_peak(archive: &RunArchive, field: PeakField) -> Result<PeakMap> {
    let study = archive.study();
    let run = archive.manifest();
    let have = |name| study.outputs.fields.iter().any(|entry| entry.name == name);
    let depth_available = have(FieldName::Depth);
    let dry_depth_m = match study.numerics {
        Numerics::Hydraulic { dry_depth, .. } => Some(dry_depth),
        Numerics::Dummy { .. } => None,
    };
    let reader = archive.fields();
    let frame_count = reader.map_or(0, |reader| reader.frame_count());
    let samples =
        reader.filter(|_| frame_count > 0 && field.required_fields().iter().copied().all(have));
    let sampled_frame_count = samples.map_or(0, |reader| reader.frame_count());
    let metadata = PeakMetadata {
        run_id: run.run_id.clone(),
        field,
        unit: field.unit(),
        grid: study.domain.grid.clone(),
        start_time_utc: study.conditions.start_time_utc.clone(),
        quality: result_quality(run),
        state: run.state,
        frame_count,
        expected_frame_count: (study.step_count() / study.outputs.every_steps.get() + 1) as usize,
        sampled_frame_count,
        first_elapsed_s: samples.and_then(|reader| reader.elapsed_s(0)),
        last_elapsed_s: samples.and_then(|reader| reader.elapsed_s(sampled_frame_count - 1)),
        period_s: study.period_s(),
        dry_depth_m,
    };
    let cells = metadata.grid.cell_count() as usize;
    let Some(reader) = samples else {
        return Ok(PeakMap {
            metadata,
            values: vec![0.0; cells],
            states: vec![PeakCellState::Missing; cells],
        });
    };

    let depth_threshold = dry_depth_m.filter(|_| depth_available);
    let initial_state = if depth_threshold.is_some() {
        PeakCellState::AllDry
    } else {
        PeakCellState::UnknownWetness
    };
    let mut values = vec![f64::NEG_INFINITY; cells];
    let mut states = vec![initial_state; cells];
    for frame in 0..sampled_frame_count {
        if let Some(threshold) = depth_threshold {
            let depths = reader.read_frame(FieldName::Depth, frame)?;
            for (cell, (state, depth)) in states.iter_mut().zip(depths).enumerate() {
                if depth < 0.0 {
                    return Err(Error::Conflict(format!(
                        "saved depth is negative at frame {frame}, cell {cell}"
                    )));
                }
                if depth > threshold {
                    *state = PeakCellState::Wet;
                }
                if field == PeakField::Depth {
                    values[cell] = values[cell].max(depth);
                }
            }
        }
        if field == PeakField::Speed {
            let east = reader.read_frame(FieldName::VelocityEast, frame)?;
            let north = reader.read_frame(FieldName::VelocityNorth, frame)?;
            for (cell, (value, (east, north))) in values
                .iter_mut()
                .zip(east.into_iter().zip(north))
                .enumerate()
            {
                let speed = libm::hypot(east, north);
                if !speed.is_finite() {
                    return Err(Error::Conflict(format!(
                        "saved velocity magnitude exceeds float64 range at frame {frame}, cell {cell}"
                    )));
                }
                *value = value.max(speed);
            }
        }
    }

    Ok(PeakMap {
        metadata,
        values,
        states,
    })
}

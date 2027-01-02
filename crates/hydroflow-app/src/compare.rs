use hydroflow_model::{
    manifest::RunId,
    study::{FieldName, FieldUnit, OutputField},
};
use hydroflow_store::{FieldReader, RunArchive};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Error, Result,
    export::{ResultQuality, result_quality},
};

const MEANS: &str = "At least one study has fine zones. The values compared are means over each study cell, \
     so a difference between the fine cells of a divided cell is not seen.";

/// Aggregate field differences between two archived runs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub left_run_id: RunId,
    pub right_run_id: RunId,
    pub left_quality: ResultQuality,
    pub right_quality: ResultQuality,
    pub frame_count: usize,
    /// Common quantities in the order declared by the left study.
    pub variables: Vec<VariableComparison>,
    /// What the differences cannot show. Omitted when neither study has fine zones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VariableComparison {
    pub name: FieldName,
    pub unit: FieldUnit,
    /// Number of paired values across all stored instants and cells.
    pub sample_count: u64,
    pub max_absolute_difference: f64,
    pub mean_absolute_difference: f64,
    /// Mean of right minus left in this variable's unit.
    pub signed_bias: f64,
}

/// Compares matching field samples on identical coordinates and stored UTC instants.
/// Each chunk is verified when read, and only one frame per run is held at a time.
pub fn compare(left: &RunArchive, right: &RunArchive) -> Result<Comparison> {
    let left_study = left.study();
    let right_study = right.study();
    let left_domain = &left_study.domain;
    let right_domain = &right_study.domain;
    if left_domain.projected_crs != right_domain.projected_crs
        || left_domain.vertical_datum != right_domain.vertical_datum
        || left_domain.grid != right_domain.grid
    {
        return Err(Error::invalid(
            "run coordinates differ; compare runs on the same grid and reference systems",
        ));
    }
    let left_fields = left
        .fields()
        .ok_or_else(|| Error::invalid("left run has no stored field frames"))?;
    let right_fields = right
        .fields()
        .ok_or_else(|| Error::invalid("right run has no stored field frames"))?;
    let frame_count = left_fields.frame_count();
    if frame_count == 0 || right_fields.frame_count() == 0 {
        return Err(Error::invalid("both runs must contain stored field frames"));
    }
    if left_study.conditions.start_time_utc != right_study.conditions.start_time_utc
        || frame_count != right_fields.frame_count()
        || (0..frame_count)
            .any(|index| left_fields.elapsed_s(index) != right_fields.elapsed_s(index))
    {
        return Err(Error::invalid(
            "run time axes differ; compare runs with the same stored UTC instants",
        ));
    }

    let mut variables = Vec::new();
    for field in &left_study.outputs.fields {
        let Some(other) = right_study
            .outputs
            .fields
            .iter()
            .find(|other| other.name == field.name)
        else {
            continue;
        };
        if field.dimensions != other.dimensions || field.unit != other.unit {
            return Err(Error::invalid(format!(
                "field {:?} differs in dimensions, sampling or unit",
                field.name
            )));
        }
        variables.push(compare_field(field, left_fields, right_fields)?);
    }
    if variables.is_empty() {
        return Err(Error::invalid("runs have no common field quantities"));
    }

    Ok(Comparison {
        left_run_id: left.manifest().run_id.clone(),
        right_run_id: right.manifest().run_id.clone(),
        left_quality: result_quality(left.manifest()),
        right_quality: result_quality(right.manifest()),
        frame_count,
        variables,
        note: [left_domain, right_domain]
            .iter()
            .any(|domain| domain.refinement.is_some())
            .then(|| MEANS.into()),
    })
}

fn compare_field(
    field: &OutputField,
    left: &FieldReader,
    right: &FieldReader,
) -> Result<VariableComparison> {
    let mut sample_count = 0;
    let mut scale = 0.0;
    let mut absolute_sum = 0.0;
    let mut signed_sum = 0.0;
    let mut signed_correction = 0.0;
    for frame in 0..left.frame_count() {
        let left_values = left.read_frame(field.name, frame)?;
        let right_values = right.read_frame(field.name, frame)?;
        // The layout verifies each frame length from the matched grid and field dimensions.
        sample_count += left_values.len() as u64;
        for (index, (left_value, right_value)) in
            left_values.into_iter().zip(right_values).enumerate()
        {
            let difference = right_value - left_value;
            if !difference.is_finite() {
                return Err(Error::invalid(format!(
                    "field {:?} difference exceeds float64 range at frame {frame}, sample {index}",
                    field.name
                )));
            }
            let magnitude = difference.abs();
            if magnitude == 0.0 {
                continue;
            }

            // Scale the running sums by the maximum magnitude to avoid overflow
            // when the sum of representable differences exceeds float64 range.
            if magnitude > scale {
                let ratio = scale / magnitude;
                absolute_sum *= ratio;
                signed_sum *= ratio;
                signed_correction *= ratio;
                scale = magnitude;
            }
            absolute_sum += magnitude / scale;
            let term = difference / scale;
            let updated = signed_sum + term;
            // Preserve small differences even when large terms cancel each other.
            signed_correction += if signed_sum.abs() >= term.abs() {
                (signed_sum - updated) + term
            } else {
                (term - updated) + signed_sum
            };
            signed_sum = updated;
        }
    }

    let count = sample_count as f64;
    Ok(VariableComparison {
        name: field.name,
        unit: field.unit,
        sample_count,
        max_absolute_difference: scale,
        mean_absolute_difference: (absolute_sum / count) * scale,
        signed_bias: ((signed_sum + signed_correction) / count) * scale,
    })
}

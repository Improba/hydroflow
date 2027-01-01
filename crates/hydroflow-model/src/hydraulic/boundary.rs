mod input;
mod segments;

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contract::{ContractError, Finite, Positive};

use super::HydraulicStudy;

/// Conditions that apply along each full side of the grid.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Boundaries {
    pub west: Boundary,
    pub east: Boundary,
    pub south: Boundary,
    pub north: Boundary,
}

/// Boundary condition for one side of the grid.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Boundary {
    /// Mirror wall.
    #[default]
    Wall,
    /// Free outflow with constant extrapolation of the interior state.
    Outflow,
    /// Solver-only partition from Study segments. True means free outflow.
    /// Faces run south to north on west/east and west to east on south/north.
    /// Persist the original Study. The verification JSON accepts full sides only.
    #[serde(skip)]
    Partition { outflow: Vec<bool> },
    /// Solver-only side with other conditions, in the face order above. Each
    /// face names its entry in parts, which follow the Study segments.
    #[serde(skip)]
    Segments {
        parts: Vec<Boundary>,
        faces: Vec<u32>,
    },
    /// Subcritical prescribed free-surface elevation in metres.
    Level {
        stage_m: Signal,
        #[serde(default = "zero_signal")]
        tangent_m_s: Signal,
    },
    /// Subcritical inflow with positive discharge per unit width in m²/s.
    Discharge {
        inflow_m2_s: Signal,
        #[serde(default = "zero_signal")]
        tangent_m_s: Signal,
    },
    /// Supercritical inflow with prescribed depth and discharge per unit width.
    SupercriticalInflow {
        depth_m: Signal,
        inflow_m2_s: Signal,
        #[serde(default = "zero_signal")]
        tangent_m_s: Signal,
    },
    /// River entering with a total discharge in m³/s, zero allowed. The segment
    /// shares it by conveyance below a common water level. Dry cells are accepted.
    RiverInflow {
        discharge_m3_s: Signal,
        /// Slope of the river before the grid, with the staggered scheme only. It sets the
        /// common level. Without it that level is critical, and the run warns.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "Positive")]
        slope: Option<f64>,
    },
    /// Water level outside the grid in metres. The bed above it lets water fall
    /// out. Supercritical water leaves freely unless the level can hold it.
    RiverLevel { stage_m: Signal },
    /// Outflow at the Manning normal depth of the given positive energy slope.
    /// No water enters. Dry cells are accepted.
    NormalDepth {
        #[schemars(with = "Positive")]
        slope: f64,
    },
    /// Couple to the opposite side and add the given offset to its bed elevation.
    Periodic {
        #[schemars(with = "Finite")]
        bed_offset_m: f64,
    },
}

/// Constant or sampled boundary input in the units of its field.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Signal {
    Constant(#[schemars(with = "Finite")] f64),
    Series {
        interpolation: Interpolation,
        /// Ordered sample times, starting at zero.
        #[schemars(length(min = 1))]
        samples: Vec<Sample>,
    },
}

/// Interpolation between time series knots. Both modes hold the final value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Interpolation {
    Linear,
    /// Right-continuous hold of the most recent sample.
    Hold,
}

/// One time series knot.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    #[schemars(schema_with = "super::nonnegative_schema")]
    pub time_s: f64,
    #[schemars(with = "Finite")]
    pub value: f64,
}

fn zero_signal() -> Signal {
    Signal::Constant(0.0)
}

impl Signal {
    /// Evaluate a validated signal at the given elapsed time in seconds.
    pub fn value_at(&self, t: f64) -> f64 {
        match self {
            Self::Constant(value) => *value,
            Self::Series {
                interpolation,
                samples,
            } => {
                let next = samples.partition_point(|sample| sample.time_s <= t);
                let start = samples[next.saturating_sub(1)];
                if next == 0 || *interpolation == Interpolation::Hold || t == start.time_s {
                    return start.value;
                }
                let Some(end) = samples.get(next) else {
                    return start.value;
                };
                let elapsed = t - start.time_s;
                let remaining = end.time_s - t;
                let duration = end.time_s - start.time_s;
                let (near, far, fraction) = if elapsed <= remaining {
                    (start.value, end.value, elapsed / duration)
                } else {
                    (end.value, start.value, remaining / duration)
                };
                let difference = far - near;
                let value = if difference.is_finite() {
                    difference.mul_add(fraction, near)
                } else {
                    // Opposite signs can make the endpoint difference overflow.
                    (far * 0.5 - near * 0.5).mul_add(fraction * 2.0, near)
                };
                value.clamp(near.min(far), near.max(far))
            }
        }
    }

    /// Value just before the given time, which a held sample still has there.
    pub(super) fn value_before(&self, t: f64) -> f64 {
        match self {
            Self::Series {
                interpolation: Interpolation::Hold,
                samples,
            } => {
                let next = samples.partition_point(|sample| sample.time_s < t);
                samples[next.saturating_sub(1)].value
            }
            _ => self.value_at(t),
        }
    }

    /// Change per second from the given time to the next knot, in a validated signal.
    pub fn rate_at(&self, t: f64) -> f64 {
        let Self::Series {
            interpolation: Interpolation::Linear,
            samples,
        } = self
        else {
            return 0.0;
        };
        let next = samples.partition_point(|sample| sample.time_s <= t);
        match (samples.get(next.wrapping_sub(1)), samples.get(next)) {
            (Some(start), Some(end)) => (end.value - start.value) / (end.time_s - start.time_s),
            _ => 0.0,
        }
    }

    /// Largest value of a validated signal.
    pub fn largest(&self) -> f64 {
        match self {
            Self::Constant(value) => *value,
            Self::Series { samples, .. } => (samples.iter())
                .map(|sample| sample.value)
                .fold(f64::NEG_INFINITY, f64::max),
        }
    }

    /// Return the first knot strictly after the given time in a validated signal.
    pub fn next_knot(&self, t: f64) -> Option<f64> {
        match self {
            Self::Constant(_) => None,
            Self::Series { samples, .. } => samples
                .get(samples.partition_point(|sample| sample.time_s <= t))
                .map(|sample| sample.time_s),
        }
    }

    fn validate(
        &self,
        field: impl fmt::Display,
        lower_limit: Option<f64>,
    ) -> Result<(), ContractError> {
        match self {
            Self::Constant(value) => {
                validate_value(format_args!("{field}.constant"), *value, lower_limit)
            }
            Self::Series { samples, .. } => {
                if samples.is_empty() {
                    return Err(ContractError::new(format!(
                        "{field}.series.samples must contain a sample at time 0"
                    )));
                }
                let mut previous = 0.0;
                for (index, sample) in samples.iter().enumerate() {
                    if !sample.time_s.is_finite() {
                        return Err(ContractError::new(format!(
                            "{field}.series.samples[{index}].time_s must be finite"
                        )));
                    }
                    if index == 0 && sample.time_s != 0.0 {
                        return Err(ContractError::new(format!(
                            "{field}.series.samples[0].time_s must be 0"
                        )));
                    }
                    if index > 0 && sample.time_s <= previous {
                        return Err(ContractError::new(format!(
                            "{field}.series.samples[{index}].time_s must be greater than {previous}"
                        )));
                    }
                    validate_value(
                        format_args!("{field}.series.samples[{index}].value"),
                        sample.value,
                        lower_limit,
                    )?;
                    previous = sample.time_s;
                }
                Ok(())
            }
        }
    }
}

impl Signal {
    /// A prescribed inflow never stops: its side would become a wall during the run.
    fn validate_inflow(&self, field: impl fmt::Display) -> Result<(), ContractError> {
        self.validate(&field, None)?;
        let refused = |place: fmt::Arguments<'_>| {
            Err(ContractError::new(format!(
                "{field}.{place} must be greater than 0. \
                 A discharge cannot stop, even for a while: use wall where no water enters"
            )))
        };
        match self {
            Self::Constant(value) if *value <= 0.0 => refused(format_args!("constant")),
            Self::Constant(_) => Ok(()),
            Self::Series { samples, .. } => {
                match samples.iter().position(|sample| sample.value <= 0.0) {
                    Some(index) => refused(format_args!("series.samples[{index}].value")),
                    None => Ok(()),
                }
            }
        }
    }
}

fn validate_value(
    field: impl fmt::Display,
    value: f64,
    lower_limit: Option<f64>,
) -> Result<(), ContractError> {
    if !value.is_finite() {
        return Err(ContractError::new(format!("{field} must be finite")));
    }
    if let Some(limit) = lower_limit
        && value <= limit
    {
        return Err(ContractError::new(format!(
            "{field} must be greater than {limit}"
        )));
    }
    Ok(())
}

impl Boundary {
    fn validate(&self, side: &str, length: usize, dry_depth: f64) -> Result<(), ContractError> {
        match self {
            // The segment checks need the bed cells beside the side.
            Self::Wall
            | Self::Outflow
            | Self::Periodic { .. }
            | Self::Segments { .. }
            | Self::NormalDepth { .. } => Ok(()),
            Self::RiverInflow { discharge_m3_s, .. } => {
                let field = format_args!("boundaries.{side}.river_inflow.discharge_m3_s");
                discharge_m3_s.validate(field, None)?;
                discharge_m3_s.require_nonnegative(field)
            }
            Self::RiverLevel { stage_m } => {
                stage_m.validate(format_args!("boundaries.{side}.river_level.stage_m"), None)
            }
            Self::Partition { outflow } => {
                if outflow.len() != length || !outflow.contains(&true) || !outflow.contains(&false)
                {
                    return Err(ContractError::new(format!(
                        "boundaries.{side} partition must contain {length} faces with both wall and free outflow"
                    )));
                }
                Ok(())
            }
            Self::Level {
                stage_m,
                tangent_m_s,
            } => {
                stage_m.validate(format_args!("boundaries.{side}.level.stage_m"), None)?;
                tangent_m_s.validate(format_args!("boundaries.{side}.level.tangent_m_s"), None)
            }
            Self::Discharge {
                inflow_m2_s,
                tangent_m_s,
            } => {
                inflow_m2_s
                    .validate_inflow(format_args!("boundaries.{side}.discharge.inflow_m2_s"))?;
                tangent_m_s.validate(
                    format_args!("boundaries.{side}.discharge.tangent_m_s"),
                    None,
                )
            }
            Self::SupercriticalInflow {
                depth_m,
                inflow_m2_s,
                tangent_m_s,
            } => {
                depth_m.validate(
                    format_args!("boundaries.{side}.supercritical_inflow.depth_m"),
                    Some(dry_depth),
                )?;
                inflow_m2_s.validate(
                    format_args!("boundaries.{side}.supercritical_inflow.inflow_m2_s"),
                    Some(0.0),
                )?;
                tangent_m_s.validate(
                    format_args!("boundaries.{side}.supercritical_inflow.tangent_m_s"),
                    None,
                )
            }
        }
    }
}

impl Boundaries {
    pub(super) fn validate(&self, study: &HydraulicStudy) -> Result<(), ContractError> {
        for (side, boundary, length) in [
            ("west", &self.west, study.ny),
            ("east", &self.east, study.ny),
            ("south", &self.south, study.nx),
            ("north", &self.north, study.nx),
        ] {
            boundary.validate(side, length, study.dry_depth)?;
        }
        self.validate_segments(study)?;
        validate_periodic_pair(
            ["west", "east"],
            [&self.west, &self.east],
            study
                .bed
                .chunks_exact(study.nx)
                .map(|row| (row[0], row[study.nx - 1])),
        )?;
        let last_row = (study.ny - 1) * study.nx;
        validate_periodic_pair(
            ["south", "north"],
            [&self.south, &self.north],
            (0..study.nx).map(|column| (study.bed[column], study.bed[last_row + column])),
        )
    }
}

fn validate_periodic_pair(
    [first, second]: [&str; 2],
    edges: [&Boundary; 2],
    beds: impl Iterator<Item = (f64, f64)>,
) -> Result<(), ContractError> {
    use Boundary::Periodic;

    match edges {
        [Periodic { bed_offset_m: a }, Periodic { bed_offset_m: b }] => {
            for (side, offset) in [(first, *a), (second, *b)] {
                validate_value(
                    format_args!("boundaries.{side}.periodic.bed_offset_m"),
                    offset,
                    None,
                )?;
            }
            if *a != -*b {
                return Err(ContractError::new(format!(
                    "boundaries.{first} and boundaries.{second} must have opposing periodic bed offsets, found {a} and {b}"
                )));
            }
            for (index, (bed_a, bed_b)) in beds.enumerate() {
                for (side, shifted_bed) in [(first, bed_b + a), (second, bed_a + b)] {
                    if !shifted_bed.is_finite() {
                        return Err(ContractError::new(format!(
                            "boundaries.{side}.periodic.bed_offset_m produces a nonfinite shifted bed at edge cell {index}"
                        )));
                    }
                }
            }
            Ok(())
        }
        [Periodic { .. }, _] => Err(ContractError::new(format!(
            "boundaries.{first} is periodic, so boundaries.{second} must also be periodic"
        ))),
        [_, Periodic { .. }] => Err(ContractError::new(format!(
            "boundaries.{second} is periodic, so boundaries.{first} must also be periodic"
        ))),
        _ => Ok(()),
    }
}

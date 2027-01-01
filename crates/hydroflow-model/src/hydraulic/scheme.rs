//! Numerical order and optional local physics beyond shallow water.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use super::{Boundaries, Boundary, HydraulicStudy, Signal};
use crate::contract::{ContractError, present};

/// Order of the shallow-water balances in space and time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Scheme {
    /// Forward Euler with piecewise constant depths. Used when no scheme is given.
    FirstOrder {},
    /// Heun steps with limited linear profiles in each cell.
    SecondOrder {
        /// Omit for shallow water everywhere.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        #[schemars(with = "Enrichment")]
        enrichment: Option<Enrichment>,
    },
    /// Experimental. Explicit scheme with depths in cells and speeds on faces. Refuses studies outside its scope.
    Staggered {},
}

/// Gravity built into the staggered scheme, m/s².
const STAGGERED_GRAVITY: f64 = 9.81;
/// Largest Courant number checked for the staggered scheme.
const STAGGERED_CFL: f64 = 0.9;

/// Experimental bed pressure added where vertical motion matters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Enrichment {
    /// Enrich where the neglected vertical acceleration exceeds this fraction of gravity. Zero enriches all water that is deep enough.
    #[schemars(schema_with = "threshold_schema")]
    pub threshold: f64,
}

fn threshold_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "number", "minimum": 0, "maximum": 1})
}

impl Scheme {
    pub fn enrichment(&self) -> Option<Enrichment> {
        match self {
            Self::FirstOrder {} | Self::Staggered {} => None,
            Self::SecondOrder { enrichment } => *enrichment,
        }
    }

    pub(super) fn validate(&self, study: &HydraulicStudy) -> Result<(), ContractError> {
        let boundaries = study.boundaries.as_ref();
        if matches!(self, Self::Staggered {}) {
            return validate_staggered(study, boundaries);
        }
        let Some(Enrichment { threshold }) = self.enrichment() else {
            return Ok(());
        };
        if !(0.0..=1.0).contains(&threshold) {
            return Err(ContractError::new(
                "scheme.enrichment.threshold must be between 0 and 1",
            ));
        }
        if boundaries.is_some_and(|b| {
            [&b.west, &b.east, &b.south, &b.north]
                .iter()
                .any(|side| matches!(side, Boundary::Periodic { .. }))
        }) {
            return Err(ContractError::new(
                "scheme.enrichment does not support periodic boundaries",
            ));
        }
        Ok(())
    }
}

/// Refuse everything that the staggered scheme does not compute.
fn validate_staggered(
    study: &HydraulicStudy,
    boundaries: Option<&Boundaries>,
) -> Result<(), ContractError> {
    let refuse = |why: String| Err(ContractError::new(format!("scheme staggered {why}")));
    if study.dx != study.dy {
        return refuse(format!(
            "needs square cells, found {} m by {} m",
            study.dx, study.dy
        ));
    }
    if study.gravity != STAGGERED_GRAVITY {
        return refuse(format!(
            "needs gravity {STAGGERED_GRAVITY}, found {}",
            study.gravity
        ));
    }
    if study.cfl > STAGGERED_CFL {
        return refuse(format!(
            "needs cfl at most {STAGGERED_CFL}, found {}",
            study.cfl
        ));
    }
    let Some(sides) = boundaries else {
        return Ok(());
    };
    for (name, side) in [
        ("west", &sides.west),
        ("east", &sides.east),
        ("south", &sides.south),
        ("north", &sides.north),
    ] {
        for (index, part) in side.parts().iter().enumerate() {
            let place = match side {
                Boundary::Segments { .. } => format!("{name}.segments[{index}]"),
                _ => name.into(),
            };
            let found = match part {
                Boundary::Wall
                | Boundary::Outflow
                | Boundary::RiverInflow { .. }
                | Boundary::RiverLevel { .. }
                | Boundary::NormalDepth { .. } => continue,
                Boundary::Level { tangent_m_s, .. }
                | Boundary::Discharge { tangent_m_s, .. }
                | Boundary::SupercriticalInflow { tangent_m_s, .. } => {
                    if is_zero(tangent_m_s) {
                        if let Some(time) = slow_inflow(part) {
                            return refuse(format!(
                                "needs boundaries.{place}.supercritical_inflow above the critical discharge sqrt(g) depth_m^1.5, which it is not at t={time} s"
                            ));
                        }
                        continue;
                    }
                    return refuse(format!(
                        "does not support boundaries.{place} with a nonzero tangent_m_s"
                    ));
                }
                Boundary::Periodic { .. } => "periodic",
                Boundary::Partition { .. } | Boundary::Segments { .. } => "a side divided again",
            };
            return refuse(format!("does not support boundaries.{place} with {found}"));
        }
    }
    Ok(())
}

/// First knot where a torrent given at a side is not one. Between two knots the discharge moves in a
/// straight line and the critical one is convex: the ends of the piece are enough.
fn slow_inflow(side: &Boundary) -> Option<f64> {
    let Boundary::SupercriticalInflow {
        depth_m,
        inflow_m2_s,
        ..
    } = side
    else {
        return None;
    };
    let mut times = vec![0.0];
    for signal in [depth_m, inflow_m2_s] {
        if let Signal::Series { samples, .. } = signal {
            times.extend(samples.iter().map(|sample| sample.time_s));
        }
    }
    times.sort_by(f64::total_cmp);
    let slow = |depth: f64, q: f64| q <= (STAGGERED_GRAVITY * depth).sqrt() * depth;
    times.into_iter().find(|&t| {
        slow(depth_m.value_at(t), inflow_m2_s.value_at(t))
            || slow(depth_m.value_before(t), inflow_m2_s.value_before(t))
    })
}

fn is_zero(signal: &Signal) -> bool {
    match signal {
        Signal::Constant(value) => *value == 0.0,
        Signal::Series { samples, .. } => samples.iter().all(|sample| sample.value == 0.0),
    }
}

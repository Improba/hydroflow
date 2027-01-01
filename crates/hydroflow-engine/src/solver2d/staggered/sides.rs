//! Conditions of a study as the engine takes them at a given time.

use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, Signal};

use crate::{
    Real,
    base::{Side, Sides},
};

/// West, east, south and north conditions.
pub(super) fn conditions(study: &HydraulicStudy) -> [&Boundary; 4] {
    match &study.boundaries {
        Some(b) => [&b.west, &b.east, &b.south, &b.north],
        None => [&Boundary::Wall; 4],
    }
}

/// Condition of each face of the sides at this time.
pub(super) fn sides_at(study: &HydraulicStudy, time: Real) -> Result<Sides, String> {
    // A river is a segment of a side, or a whole side.
    let imposed = |side: usize, part: usize, condition: &Boundary| {
        Ok(match condition {
            Boundary::Wall => Side::Wall,
            Boundary::Outflow => Side::Free,
            Boundary::Level { stage_m, .. } => Side::Level {
                eta: stage_m.value_at(time),
                speed: 0.0,
            },
            Boundary::Discharge { inflow_m2_s, .. } => Side::Discharge {
                q: inflow_m2_s.value_at(time),
                speed: None,
            },
            Boundary::RiverLevel { stage_m } => Side::RiverLevel {
                eta: stage_m.value_at(time),
            },
            Boundary::SupercriticalInflow {
                depth_m,
                inflow_m2_s,
                ..
            } => Side::Supercritical {
                q: inflow_m2_s.value_at(time),
                depth: depth_m.value_at(time),
            },
            Boundary::NormalDepth { slope } => Side::Normal { slope: *slope },
            Boundary::RiverInflow {
                discharge_m3_s,
                slope,
            } => Side::River {
                river: u32::try_from(4 * part + side).map_err(|_| "too many segments")?,
                slope: *slope,
                discharge: discharge_m3_s.value_at(time),
                rate: discharge_m3_s.rate_at(time),
            },
            // Validation refuses the others.
            other => return Err(format!("the staggered scheme does not support {other:?}")),
        })
    };
    let mut sides = Sides::default();
    for (d, (side, condition)) in sides.iter_mut().zip(conditions(study)).enumerate() {
        let count = if d < 2 { study.ny } else { study.nx };
        let parts = (condition.parts().iter().enumerate())
            .map(|(part, condition)| imposed(d, part, condition))
            .collect::<Result<Vec<_>, String>>()?;
        side.extend((0..count).map(|along| parts[condition.part_at(along)]));
    }
    Ok(sides)
}

/// First sample of any side signal strictly after `time`.
pub(super) fn next_knot(study: &HydraulicStudy, time: Real) -> Option<Real> {
    let parts = conditions(study).into_iter().flat_map(Boundary::parts);
    let signals = parts.flat_map(|part| match part {
        Boundary::Level { stage_m, .. } | Boundary::RiverLevel { stage_m } => [Some(stage_m), None],
        Boundary::Discharge { inflow_m2_s, .. } => [Some(inflow_m2_s), None],
        Boundary::RiverInflow { discharge_m3_s, .. } => [Some(discharge_m3_s), None],
        Boundary::SupercriticalInflow {
            depth_m,
            inflow_m2_s,
            ..
        } => [Some(depth_m), Some(inflow_m2_s)],
        _ => [None; 2],
    });
    signals
        .flatten()
        .filter_map(|signal: &Signal| signal.next_knot(time))
        .reduce(Real::min)
}

//! Warnings that a study calls for from the start, then those of its side volumes.

use hydroflow_engine::solver2d::BoundaryBalance;
use hydroflow_model::{
    hydraulic::{Boundary, HydraulicStudy, Scheme, Signal},
    study::{RefinementReport, Study},
};

use crate::{Result, fine_cells};

/// What the study alone tells. A resumed run states it again.
pub(in crate::worker) fn study_warnings(
    study: &Study,
    hydraulic: &HydraulicStudy,
    refinement: Option<&RefinementReport>,
) -> Result<Vec<String>> {
    let mut warnings = fine_cells::notes(study, refinement)?;
    warnings.extend(inflow_beside_outflow(hydraulic));
    Ok(warnings)
}

/// The staggered scheme exchanges the net discharge of two such faces with the outside: S-20 in
/// docs/science/limits.md. Only the run tells which way water crosses a level.
fn inflow_beside_outflow(study: &HydraulicStudy) -> Vec<String> {
    let Some(sides) = &study.boundaries else {
        return Vec::new();
    };
    if !matches!(study.scheme, Some(Scheme::Staggered {})) {
        return Vec::new();
    }
    let level = |side: &Boundary| matches!(side, Boundary::Level { .. });
    let enters = |side: &Boundary| match side {
        Boundary::Discharge { inflow_m2_s, .. } => flows(inflow_m2_s),
        side => level(side),
    };
    let leaves = |side: &Boundary| level(side) || matches!(side, Boundary::Outflow);
    let named = [
        ("west", &sides.west, study.ny),
        ("east", &sides.east, study.ny),
        ("south", &sides.south, study.nx),
        ("north", &sides.north, study.nx),
    ];
    let touching = |with_level: bool| {
        let here = named.iter().filter(|(_, side, faces)| {
            (1..*faces).any(|k| {
                let (a, b) = (side.at(k - 1), side.at(k));
                a != b
                    && (level(a) || level(b)) == with_level
                    && (enters(a) && leaves(b) || leaves(a) && enters(b))
            })
        });
        here.map(|(name, ..)| *name).collect::<Vec<_>>()
    };
    let mut warnings: Vec<String> = [(false, "touch"), (true, "can touch beside a level,")]
        .into_iter()
        .map(|(with_level, verb)| (touching(with_level), verb))
        .filter(|(names, _)| !names.is_empty())
        .map(|(names, verb)| {
            format!(
                "Side conditions: an inflow and an outflow {verb} on side {}. The speed along it \
                 can be wrong there.",
                names.join(", ")
            )
        })
        .collect();
    if !warnings.is_empty() {
        let trial = "Side conditions: in a trial the speed beside them was up to 14% off ten cells \
                     away, at one place, and 1.5% off on average beyond.";
        warnings.push(trial.into());
    }
    warnings
}

fn flows(discharge: &Signal) -> bool {
    match discharge {
        Signal::Constant(value) => *value != 0.0,
        Signal::Series { samples, .. } => samples.iter().any(|sample| sample.value != 0.0),
    }
}

pub(in crate::worker) fn physics_warnings(
    balance: BoundaryBalance,
) -> impl Iterator<Item = (f64, String)> {
    let mut warnings = [
        (
            balance.first_approximate_outflow_s,
            "Free outflow used approximate critical or subcritical extrapolation",
            "Review the outlet prescription.",
        ),
        (
            balance.first_backflow_s,
            "Free outflow admitted backflow",
            "Review the outlet prescription and diagnostics.backflow_m3.",
        ),
        (
            balance.first_loose_level_s,
            "Water left freely over a prescribed river level",
            "The level had no effect there. Review it against the bed.",
        ),
    ];
    warnings.sort_by(|(a, _, _), (b, _, _)| {
        a.unwrap_or(f64::INFINITY)
            .total_cmp(&b.unwrap_or(f64::INFINITY))
    });
    warnings.into_iter().filter_map(|(time, message, advice)| {
        time.map(|time| (time, format!("{message} from t={time:e} s. {advice}")))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn warned(parts: [Value; 2]) -> Vec<String> {
        let study: Study = serde_json::from_slice(include_bytes!(
            "../../../../hydroflow-model/examples/hydraulic.json"
        ))
        .unwrap();
        let mut study = study.hydraulic_study().unwrap();
        study.scheme = Some(Scheme::Staggered {});
        let mut faces = vec![0; study.ny];
        faces[0] = 1;
        study.boundaries = Some(hydroflow_model::hydraulic::Boundaries {
            west: Boundary::Segments {
                parts: parts
                    .map(|part| serde_json::from_value(part).unwrap())
                    .into(),
                faces,
            },
            ..Default::default()
        });
        inflow_beside_outflow(&study)
    }

    #[test]
    fn only_segments_that_may_exchange_both_ways_are_named() {
        let discharge = |q: f64| json!({"discharge": {"inflow_m2_s": {"constant": q}}});
        let level = |eta: f64| json!({"level": {"stage_m": {"constant": eta}}});
        let free = json!("outflow");
        let sure = warned([discharge(1.0), free.clone()]);
        assert!(sure.len() == 2 && sure[0].contains("outflow touch on side west"));
        for parts in [
            [discharge(1.0), level(1.0)],
            [level(1.0), level(2.0)],
            [level(1.0), free.clone()],
            [discharge(0.0), level(1.0)],
        ] {
            let found = warned(parts.clone());
            let quiet = parts[0] == discharge(0.0);
            assert_eq!(found.is_empty(), quiet, "{parts:?}");
            assert!(quiet || found[0].contains("can touch"));
            assert!(
                found
                    .iter()
                    .all(|text| text.len() + ", east, south, north".len() <= 160)
            );
        }
        for parts in [
            [level(1.0), level(1.0)],
            [discharge(1.0), discharge(2.0)],
            [discharge(0.0), free.clone()],
            [json!("wall"), level(1.0)],
        ] {
            assert!(warned(parts).is_empty());
        }
    }
}

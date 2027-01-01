//! Warnings that the sides of a run call for.

use hydroflow_engine::solver2d::{BoundaryBalance, Meeting};
use hydroflow_model::{
    hydraulic::HydraulicStudy,
    study::{RefinementReport, Study},
};

use crate::{
    Result, fine_cells,
    rivers::{self, place},
};

/// Most characters in a label.
const LABEL: usize = 160;
const TRIAL: &str = "Speed along the side can be wrong there. In a trial, 14% at one place ten cells \
                     away, 1.5% on average beyond, 62 to 100% closer, more on finer cells.";

/// Warnings that the study calls for before its first step, in a fixed order.
pub(in crate::worker) fn notes(
    study: &Study,
    hydraulic: &HydraulicStudy,
    refinement: Option<&RefinementReport>,
) -> Result<Vec<String>> {
    let mut notes = rivers::notes(hydraulic)?;
    notes.extend(fine_cells::notes(study, refinement)?);
    Ok(notes)
}

/// Labels that tell why a run failed, and the same in full. The staggered scheme may need a label
/// more for a cause too long for the first.
pub(super) fn failure_labels(time: f64, message: &str, staggered: bool) -> (Vec<String>, String) {
    let context = format!("Hydraulic calculation failed at t={time:e} s. ");
    let advice = " Review study inputs. See events for details.";
    let available = LABEL - context.len() - advice.len();
    let cause = if message.chars().count() > available {
        message.rsplit(": ").next().unwrap_or(message)
    } else {
        message
    };
    let printed = |most: usize| -> String {
        let clean = cause.chars().filter(|ch| !ch.is_ascii_control());
        clean.take(most).collect()
    };
    let labels = if staggered && cause.chars().count() > available {
        vec![
            format!("{context}The cause follows.{advice}"),
            printed(LABEL),
        ]
    } else {
        vec![format!("{context}{}{advice}", printed(available))]
    };
    (labels, format!("{context}{message}{advice}"))
}

/// Number of warnings in [`physics_warnings`].
pub(super) fn count(balance: BoundaryBalance) -> usize {
    let meetings = balance.first_meetings.iter().flatten().count();
    let outlets = [
        balance.first_approximate_outflow_s,
        balance.first_backflow_s,
        balance.first_loose_level_s,
        balance.torrential_inflow_s.map(|[first, _]| first),
        balance.first_torrential_level_s,
    ];
    outlets.iter().flatten().count() + meetings + usize::from(meetings > 0)
}

/// Warnings by the start of the step that called for them. A later step only adds to the end.
pub(in crate::worker) fn physics_warnings(
    balance: BoundaryBalance,
) -> impl Iterator<Item = (f64, String)> {
    let outlets = [
        (
            balance.first_approximate_outflow_s,
            "Free outflow used approximate critical or subcritical extrapolation",
            "The result may depend on the initial water. Review it.",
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
        (
            balance.first_torrential_level_s,
            "Water entered faster than its waves under a river level",
            "The level alone did not set the discharge. Review it.",
        ),
    ];
    let mut warnings: Vec<_> = (outlets.into_iter())
        .filter_map(|(time, message, advice)| {
            time.map(|time| (time, format!("{message} from t={time:e} s. {advice}")))
        })
        .collect();
    warnings.extend(balance.torrential_inflow_s.map(|[first, last]| {
        let message = format!(
            "River inflow met water below the critical depth from t={first:e} s to t={last:e} s. \
             If the river is a torrent, use supercritical_inflow."
        );
        (first, message)
    }));
    let meetings = (0..4).zip(balance.first_meetings);
    let meetings: Vec<_> = meetings
        .filter_map(|(side, meeting)| meeting.map(|meeting| (meeting.time_s, met(side, meeting))))
        .collect();
    let first = meetings.iter().map(|(time, _)| *time).reduce(f64::min);
    warnings.extend(meetings);
    warnings.extend(first.map(|time| (time, TRIAL.to_owned())));
    warnings.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    warnings.into_iter()
}

/// The staggered scheme exchanges the net discharge of two such faces with the outside: S-20 in
/// docs/science/limits.md.
fn met(side: usize, meeting: Meeting) -> String {
    let Meeting {
        time_s,
        parts,
        volumes_m3: [entered, left],
    } = meeting;
    let parts: Vec<_> = match parts {
        None => Vec::new(),
        Some([a, b]) if a == b => vec![a as usize],
        Some(parts) => parts.map(|part| part as usize).into(),
    };
    let place = place(side, &parts);
    format!(
        "Water entered beside water leaving on the {place}, t={time_s:e} s: \
         {entered:.2e} m3 in, {left:.2e} m3 out."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATE: f64 = 1.234_567_890_123_456_7e-3;

    fn meeting(time_s: f64, parts: Option<[u32; 2]>) -> Option<Meeting> {
        Some(Meeting {
            time_s,
            parts,
            volumes_m3: [1.234e-118, 0.5],
        })
    }

    #[test]
    fn warnings_fit_a_label_and_a_later_one_comes_last() {
        let mut balance = BoundaryBalance {
            first_approximate_outflow_s: Some(LATE),
            first_meetings: [None, None, None, meeting(LATE, Some([99_998, 99_997]))],
            ..Default::default()
        };
        let before: Vec<_> = physics_warnings(balance).collect();
        assert_eq!(before.len(), 3);
        balance.first_meetings[0] = meeting(2.0 * LATE, None);
        balance.first_backflow_s = Some(3.0 * LATE);
        balance.first_loose_level_s = Some(3.0 * LATE);
        balance.first_torrential_level_s = Some(3.0 * LATE);
        balance.torrential_inflow_s = Some([3.0 * LATE, 1e5 + LATE]);
        let after: Vec<_> = physics_warnings(balance).collect();
        assert_eq!(after.len(), count(balance));
        assert_eq!(after[..3], before);
        assert!(after[3].1.contains("on the west side, t="));
        for (_, text) in after {
            hydroflow_model::contract::Label::new(&text).unwrap();
        }
    }

    #[test]
    fn a_meeting_names_its_segments_as_the_study_orders_them() {
        let inside = met(2, meeting(0.0, Some([1, 1])).unwrap());
        assert!(inside.contains(
            "south side, segment 2 from the west, t=0e0 s: 1.23e-118 m3 in, 5.00e-1 m3 out."
        ));
        let across = met(1, meeting(0.0, Some([4, 3])).unwrap());
        assert!(across.contains("east side, segments 5 and 4 from the north"));
    }
}

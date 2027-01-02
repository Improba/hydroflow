//! Warnings that the sides of a run call for.

use hydroflow_engine::solver2d::{BoundaryBalance, Meeting};
use hydroflow_model::{
    hydraulic::HydraulicStudy,
    study::{RefinementReport, Study},
};

use crate::{
    Result, fine_cells,
    omissions::omissions,
    phrases::fill,
    rivers::{self, place},
};

pub(crate) const APPROXIMATE_OUTFLOW: &str = "Free outflow used approximate critical or subcritical extrapolation from t={} s. The \
     result may depend on the initial water. Review it.";
pub(crate) const BACKFLOW: &str = "Free outflow admitted backflow from t={} s. Review the outlet prescription and \
     diagnostics.backflow_m3.";
pub(crate) const LOOSE_LEVEL: &str = "Water left freely over a prescribed river level from t={} s. The level had no effect \
     there. Review it against the bed.";
pub(crate) const TORRENTIAL_INLET: &str = "Water below critical depth at a river inlet: first at {} s, last at {} s, with possible \
     gaps. Normal at a dry start. If it lasts, move the inlet.";
pub(crate) const MEETING: &str =
    "Water entered beside water leaving on the {}, t={} s: {} m3 in, {} m3 out.";
/// The side where water met first. Archives of earlier programs hold [`TRIAL`], without the side.
pub(crate) const NEAR: &str = "Speed can be wrong along the {}. In a trial, 14% at one place ten cells away, 1.5% \
     on average beyond, 62 to 100% closer, more on finer cells.";
pub(crate) const TRIAL: &str = "Speed along the side can be wrong there. In a trial, 14% at one place ten cells away, 1.5% \
     on average beyond, 62 to 100% closer, more on finer cells.";

/// Warnings that the study calls for before its first step, in a fixed order.
pub(in crate::worker) fn notes(
    study: &Study,
    hydraulic: &HydraulicStudy,
    refinement: Option<&RefinementReport>,
) -> Result<Vec<String>> {
    let mut notes: Vec<_> = omissions(study).collect();
    notes.extend(rivers::notes(hydraulic)?);
    notes.extend(fine_cells::notes(study, refinement)?);
    Ok(notes)
}

/// Number of warnings in [`physics_warnings`].
pub(super) fn count(balance: BoundaryBalance) -> usize {
    let meetings = balance.first_meetings.iter().flatten().count();
    let outlets = [
        balance.first_approximate_outflow_s,
        balance.first_backflow_s,
        balance.first_loose_level_s,
        balance.torrential_inflow_s.map(|[first, _]| first),
    ];
    outlets.iter().flatten().count() + meetings + usize::from(meetings > 0)
}

/// Warnings by the start of the step that called for them. A later step only adds to the end.
pub(in crate::worker) fn physics_warnings(
    balance: BoundaryBalance,
) -> impl Iterator<Item = (f64, String)> {
    let outlets = [
        (balance.first_approximate_outflow_s, APPROXIMATE_OUTFLOW),
        (balance.first_backflow_s, BACKFLOW),
        (balance.first_loose_level_s, LOOSE_LEVEL),
    ];
    let mut warnings: Vec<_> = (outlets.into_iter())
        .filter_map(|(time, message)| {
            time.map(|time| (time, fill(message, &[&format!("{time:e}")])))
        })
        .collect();
    warnings.extend(balance.torrential_inflow_s.map(|[first, last]| {
        // To the second past a quarter of an hour: the whole sentence must fit a label.
        let times = [first, last].map(|t| fine_cells::short(if t < 1e3 { t } else { t.round() }));
        (first, fill(TORRENTIAL_INLET, &[&times[0], &times[1]]))
    }));
    let meetings = (0..4).zip(balance.first_meetings);
    let meetings: Vec<_> = meetings
        .filter_map(|(side, meeting)| meeting.map(|meeting| (side, meeting)))
        .collect();
    let first = (meetings.iter()).min_by(|(_, a), (_, b)| a.time_s.total_cmp(&b.time_s));
    let near = first.map(|(side, at)| (at.time_s, fill(NEAR, &[&place(*side, &[])])));
    warnings
        .extend((meetings.iter()).map(|(side, meeting)| (meeting.time_s, met(*side, *meeting))));
    warnings.extend(near);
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
    let [entered, left] = [entered, left].map(|volume| format!("{volume:.2e}"));
    fill(MEETING, &[&place, &format!("{time_s:e}"), &entered, &left])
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
        balance.torrential_inflow_s = Some([415_694.076, 415_694.076]);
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

//! Warnings that the sides of a run call for.

use hydroflow_engine::solver2d::{BoundaryBalance, Meeting};

const TRIAL: &str = "Speed along the side can be wrong there. In a trial, 14% at one place ten cells \
                     away, 1.5% on average beyond, 62 to 100% closer, more on finer cells.";

/// Number of warnings in [`physics_warnings`].
pub(super) fn count(balance: BoundaryBalance) -> usize {
    let meetings = balance.first_meetings.iter().flatten().count();
    let outlets = [
        balance.first_approximate_outflow_s,
        balance.first_backflow_s,
        balance.first_loose_level_s,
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
    ];
    let mut warnings: Vec<_> = (outlets.into_iter())
        .filter_map(|(time, message, advice)| {
            time.map(|time| (time, format!("{message} from t={time:e} s. {advice}")))
        })
        .collect();
    let sides = ["west", "east", "south", "north"];
    let meetings = sides.iter().zip(balance.first_meetings);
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
/// docs/science/limits.md. Segments count from 1, as the study orders them along its edge.
fn met(side: &str, meeting: Meeting) -> String {
    let Meeting {
        time_s,
        parts,
        volumes_m3: [entered, left],
    } = meeting;
    let from = if matches!(side, "west" | "east") {
        "north"
    } else {
        "west"
    };
    let place = match parts {
        None => String::new(),
        Some([a, b]) if a == b => format!(", segment {} from the {from}", a + 1),
        Some([a, b]) => format!(", segments {} and {} from the {from}", a + 1, b + 1),
    };
    format!(
        "Water entered beside water leaving on the {side} side{place}, t={time_s:e} s: \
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
        let inside = met("south", meeting(0.0, Some([1, 1])).unwrap());
        assert!(inside.contains(
            "south side, segment 2 from the west, t=0e0 s: 1.23e-118 m3 in, 5.00e-1 m3 out."
        ));
        let across = met("east", meeting(0.0, Some([4, 3])).unwrap());
        assert!(across.contains("east side, segments 5 and 4 from the north"));
    }
}

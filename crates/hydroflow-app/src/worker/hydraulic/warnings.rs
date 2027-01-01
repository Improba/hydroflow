//! Warnings that the side volumes of a run call for.

use hydroflow_engine::solver2d::BoundaryBalance;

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

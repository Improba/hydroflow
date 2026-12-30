//! Evaluate every nonnegative tolerance at the breakpoints of both decision rules.

use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
struct Interval {
    lower_inclusive_m: f64,
    upper_exclusive_m: f64,
}

fn interval(lower: f64, upper: f64) -> Option<Interval> {
    (lower < upper).then_some(Interval {
        lower_inclusive_m: lower,
        upper_exclusive_m: upper,
    })
}

#[derive(Serialize)]
pub(super) struct Comparison {
    pub(super) eta_m: f64,
    pub(super) fine_error_m: f64,
    envelope_m: f64,
    eta_over_error: Option<f64>,
    absolute_difference_m: f64,
    zero_error_invariant_met: Option<bool>,
    within_factor_two: bool,
    false_acceptance_m: Option<Interval>,
    false_rejection_m: Option<Interval>,
}

impl Comparison {
    pub(super) fn new(eta: f64, error: f64) -> Result<Self, String> {
        let envelope = 2.0 * eta;
        if !envelope.is_finite() || !error.is_finite() || eta < 0.0 || error < 0.0 {
            return Err("invalid CAP-6 error or estimate".into());
        }
        let ratio = (error > 0.0).then(|| eta / error);
        if ratio.is_some_and(|x| !x.is_finite()) {
            return Err("nonfinite CAP-6 ratio".into());
        }
        Ok(Self {
            eta_m: eta,
            fine_error_m: error,
            envelope_m: envelope,
            eta_over_error: ratio,
            absolute_difference_m: (eta - error).abs(),
            zero_error_invariant_met: (error == 0.0).then_some(eta == 0.0),
            within_factor_two: envelope >= error && eta <= 2.0 * error,
            false_acceptance_m: interval(envelope, error),
            false_rejection_m: interval(error, envelope),
        })
    }

    pub(super) fn maxima(rows: &[Self]) -> Result<Self, String> {
        let eta = rows.iter().map(|r| r.eta_m).fold(0.0, f64::max);
        let error = rows.iter().map(|r| r.fine_error_m).fold(0.0, f64::max);
        Self::new(eta, error)
    }
}

pub(super) fn summary(scores: &[Comparison]) -> Value {
    // At equality, both rules accept. Each decision therefore stays the same
    // from a breakpoint up to (but excluding) the next distinct breakpoint.
    let mut bounds = vec![0.0];
    for score in scores {
        bounds.extend([score.envelope_m, score.fine_error_m]);
    }
    bounds.sort_by(f64::total_cmp);
    bounds.dedup();
    let mut counts = Vec::new();
    for (i, &epsilon) in bounds.iter().enumerate() {
        let mut accepted = 0;
        let mut false_acceptances = 0;
        let mut false_rejections = 0;
        for score in scores {
            let accept = score.envelope_m <= epsilon;
            let meets = score.fine_error_m <= epsilon;
            accepted += usize::from(accept);
            false_acceptances += usize::from(accept && !meets);
            false_rejections += usize::from(!accept && meets);
        }
        counts.push(json!({
            "lower_inclusive_m": epsilon,
            "upper_exclusive_m": bounds.get(i + 1),
            "accepted": accepted,
            "rejected": scores.len() - accepted,
            "false_acceptances": false_acceptances,
            "false_rejections": false_rejections,
            "abstentions": 0,
        }));
    }
    let factor = scores.iter().all(|s| s.within_factor_two);
    let no_false_acceptances = scores.iter().all(|s| s.false_acceptance_m.is_none());
    json!({
        "decisions": scores.len(),
        "abstentions": 0,
        "all_within_factor_two": factor,
        "zero_false_acceptances_for_all_tolerances": no_false_acceptances,
        "target_met": !scores.is_empty() && factor && no_false_acceptances,
        "counts_by_tolerance": counts,
    })
}

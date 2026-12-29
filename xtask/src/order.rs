//! Evaluate the observed convergence order over consecutive refined grids.
//!
//! Grid sizes are strictly increasing positive linear cell counts in the refined
//! direction. Each adjacent order is log(e_coarse / e_fine) / log(n_fine / n_coarse).
//! The minimum order decides the series and every error must be finite and positive.

// The engine does not exist yet. The tests exercise this metric for D1.
#![cfg_attr(not(test), allow(dead_code))]

/// Minimum number of grids in a convergence series.
pub const MIN_GRIDS: usize = 3;

/// Return the minimum observed order between adjacent grids.
pub fn observed_order(grids: &[i64], errors: &[f64]) -> Result<f64, String> {
    Ok(adjacent_orders(grids, errors)?
        .into_iter()
        .fold(f64::INFINITY, f64::min))
}

/// Return every adjacent observed order so the full series can be retained.
pub fn adjacent_orders(grids: &[i64], errors: &[f64]) -> Result<Vec<f64>, String> {
    if grids.len() != errors.len() {
        return Err(format!(
            "{} grids and {} errors; expected one error per grid",
            grids.len(),
            errors.len()
        ));
    }
    if grids.len() < MIN_GRIDS {
        return Err(format!(
            "at least {MIN_GRIDS} grids required; got {}",
            grids.len()
        ));
    }
    if grids[0] <= 0 || grids.windows(2).any(|w| w[0] >= w[1]) {
        return Err("grid cell counts must be strictly increasing positive integers".into());
    }
    if let Some(e) = errors.iter().find(|e| !(e.is_finite() && **e > 0.0)) {
        return Err(format!(
            "convergence order requires a finite positive error; got {e}"
        ));
    }
    let orders = grids.windows(2).zip(errors.windows(2)).map(|(n, e)| {
        let log_refinement = (((n[1] - n[0]) as f64) / (n[0] as f64)).ln_1p();
        (e[0].ln() - e[1].ln()) / log_refinement
    });
    Ok(orders.collect())
}

/// Check the series against a positive finite minimum order.
pub fn passes(grids: &[i64], errors: &[f64], min: f64) -> bool {
    min.is_finite() && min > 0.0 && observed_order(grids, errors).is_ok_and(|p| p >= min)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRIDS: [i64; 3] = [100, 200, 400];

    #[test]
    fn accepts_a_second_order_series() {
        let p = observed_order(&GRIDS, &[0.04, 0.01, 0.0025]).unwrap();
        assert!((p - 2.0).abs() < 1e-12, "{p}");
        assert!(passes(&GRIDS, &[0.04, 0.01, 0.0025], 1.8));
    }

    #[test]
    fn rejects_the_reviewers_counterexample() {
        let errors = [0.01, 1.0, 0.25];
        let p = observed_order(&GRIDS, &errors).unwrap();
        assert!(
            p < 0.0,
            "order {p}: the 200-cell grid contradicts convergence"
        );
        assert!((p + 6.643856189774724).abs() < 1e-9, "{p}");
        assert!(!passes(&GRIDS, &errors, 1.8));
    }

    #[test]
    fn rejects_nonpositive_or_nonfinite_errors() {
        for bad in [0.0, f64::NAN, f64::INFINITY, -0.1] {
            assert!(
                observed_order(&GRIDS, &[0.04, bad, 0.0025]).is_err(),
                "{bad}"
            );
            assert!(!passes(&GRIDS, &[0.04, bad, 0.0025], 1.8));
        }
    }

    #[test]
    fn rejects_invalid_grid_sequences() {
        assert!(
            observed_order(&[100, 200], &[0.04, 0.01]).is_err(),
            "two grids"
        );
        assert!(observed_order(&[100, 400, 200], &[0.04, 0.01, 0.02]).is_err());
        assert!(observed_order(&GRIDS, &[0.04, 0.01]).is_err());
    }
}

//! A pool belongs to one invocation. Callbacks always stay on the caller's
//! thread, including callbacks that borrow non-Send state.

use hydroflow_model::{hydraulic::HydraulicStudy, study::MAX_THREADS};
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::{BoundaryBalance, Restart, evolve};
use crate::Real;

/// As [`super::solve_with_balance`], returning the actual worker count too.
pub fn solve_threaded(
    study: &HydraulicStudy,
    threads: usize,
    mut observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real]) -> Result<(), String>,
) -> Result<(BoundaryBalance, usize), String> {
    let (pool, count) = create(threads)?;
    let balance = evolve::<true>(
        study,
        None,
        None,
        pool.as_ref(),
        |step, time, h, x, y, _| {
            observer(step, time, h, x, y)?;
            Ok(true)
        },
    )?;
    Ok((balance, count))
}

/// As [`super::integrate`], returning the actual number of workers. A single
/// worker uses the caller directly. Larger counts require a private pool.
pub fn integrate_threaded(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    threads: usize,
    observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real], BoundaryBalance) -> Result<bool, String>,
) -> Result<usize, String> {
    let (pool, count) = create(threads)?;
    evolve::<true>(study, restart, period_s, pool.as_ref(), observer)?;
    Ok(count)
}

fn create(threads: usize) -> Result<(Option<ThreadPool>, usize), String> {
    if !(1..=MAX_THREADS as usize).contains(&threads) {
        return Err(format!(
            "threads must be between 1 and {MAX_THREADS}, requested {threads}"
        ));
    }
    if threads == 1 {
        return Ok((None, 1));
    }
    let pool = ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .map_err(|why| format!("cannot start {threads} hydraulic workers: {why}"))?;
    let actual = pool.current_num_threads();
    if actual != threads {
        return Err(format!(
            "requested {threads} hydraulic workers, started {actual}"
        ));
    }
    Ok((Some(pool), actual))
}

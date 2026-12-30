//! A pool belongs to one invocation. The ordinary entry points keep
//! callbacks on the caller's thread, including non-Send observers.
//! The application opts into a worker-owned loop with a Send observer.

use hydroflow_model::{hydraulic::HydraulicStudy, study::MAX_THREADS};
use rayon::prelude::*;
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
    mut observer: impl FnMut(
        u64,
        Real,
        &[Real],
        &[Real],
        &[Real],
        BoundaryBalance,
    ) -> Result<bool, String>,
) -> Result<usize, String> {
    integrate_threaded_with_workers(
        study,
        restart,
        period_s,
        threads,
        |step, time, [h, qx, qy], balance, _| observer(step, time, h, qx, qy, balance),
    )
}

/// As [`integrate_threaded`], giving the caller's observer access to the
/// integration's private worker pool for independent block operations.
pub fn integrate_threaded_with_workers(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    threads: usize,
    mut observer: impl FnMut(
        u64,
        Real,
        [&[Real]; 3],
        BoundaryBalance,
        &Workers<'_>,
    ) -> Result<bool, String>,
) -> Result<usize, String> {
    let (pool, count) = create(threads)?;
    let workers = Workers(pool.as_ref());
    evolve::<true>(
        study,
        restart,
        period_s,
        pool.as_ref(),
        |step, time, h, qx, qy, balance| observer(step, time, [h, qx, qy], balance, &workers),
    )?;
    Ok(count)
}

/// Run an entire integration in one pool job. The observer may borrow the
/// application's output state but must permit execution on that worker.
/// This avoids waking the caller twice per accepted step, once for the
/// transport update and once for the diagnostic map. One thread stays local.
pub fn integrate_on_worker(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    threads: usize,
    mut observer: impl FnMut(
        u64,
        Real,
        [&[Real]; 3],
        BoundaryBalance,
        &Workers<'_>,
    ) -> Result<bool, String>
    + Send,
) -> Result<usize, String> {
    let (pool, count) = create(threads)?;
    let workers = Workers(pool.as_ref());
    let mut run = || {
        evolve::<true>(
            study,
            restart,
            period_s,
            pool.as_ref(),
            |step, time, h, qx, qy, balance| observer(step, time, [h, qx, qy], balance, &workers),
        )
    };
    match pool.as_ref() {
        Some(pool) => pool.install(run)?,
        None => run()?,
    };
    Ok(count)
}

/// Borrowed access to the workers assigned to this integration.
pub struct Workers<'a>(Option<&'a ThreadPool>);

impl Workers<'_> {
    /// The number of workers, including the serial case.
    pub fn count(&self) -> usize {
        self.0.map_or(1, ThreadPool::current_num_threads)
    }

    /// Process corresponding chunks of two columns with one scratch entry per
    /// chunk. The columns must have the same length and the size must be positive.
    /// A single worker visits chunks on the caller in ascending order.
    pub fn for_each_chunk_mut<T: Send, S: Send>(
        &self,
        size: usize,
        [left, right]: [&mut [T]; 2],
        scratch: &mut [S],
        visit: impl Fn(usize, [&mut [T]; 2], &mut S) + Send + Sync,
    ) {
        assert_eq!(left.len(), right.len());
        assert_eq!(left.len().div_ceil(size), scratch.len());
        if let Some(pool) = self.0 {
            pool.install(|| {
                left.par_chunks_mut(size)
                    .zip(right.par_chunks_mut(size))
                    .zip(scratch)
                    .with_min_len(5)
                    .enumerate()
                    .for_each(|(index, ((left, right), entry))| visit(index, [left, right], entry));
            });
        } else {
            for (index, ((left, right), entry)) in left
                .chunks_mut(size)
                .zip(right.chunks_mut(size))
                .zip(scratch)
                .enumerate()
            {
                visit(index, [left, right], entry);
            }
        }
    }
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

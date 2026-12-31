//! A pool belongs to one invocation. Callbacks always stay on the caller's
//! thread, including callbacks that borrow non-Send state.

use hydroflow_model::{hydraulic::HydraulicStudy, study::MAX_THREADS};
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::{BoundaryBalance, Enriched, Restart, evolve};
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
        |step, time, [h, x, y], _, _| {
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
        |step, time, [h, qx, qy], balance, _, _| observer(step, time, h, qx, qy, balance),
    )
}

/// As [`integrate_threaded`], giving the caller's observer access to the
/// integration's private worker pool for independent block operations, and to
/// the enriched part of the state.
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
        Enriched<'_>,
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
        |step, time, state, balance, enriched| {
            observer(step, time, state, balance, enriched, &workers)
        },
    )?;
    Ok(count)
}

/// Borrowed access to the workers assigned to this integration.
pub struct Workers<'a>(Option<&'a ThreadPool>);

impl Workers<'_> {
    /// Runs a callback on its caller with a private pool for block operations.
    /// A single worker uses the caller directly.
    pub fn with<T>(
        threads: usize,
        run: impl FnOnce(&Workers<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let (pool, _) = create(threads)?;
        run(&Workers(pool.as_ref()))
    }

    /// The number of workers, including the serial case.
    pub fn count(&self) -> usize {
        self.0.map_or(1, ThreadPool::current_num_threads)
    }

    /// Visit every item once with its index. A single worker visits items on the
    /// caller in ascending order.
    pub(crate) fn for_each_mut<T: Send>(
        &self,
        items: &mut [T],
        visit: impl Fn(usize, &mut T) + Sync,
    ) {
        if let Some(pool) = self.0 {
            pool.install(|| {
                items
                    .par_iter_mut()
                    .with_min_len(16)
                    .enumerate()
                    .for_each(|(index, item)| visit(index, item));
            });
        } else {
            for (index, item) in items.iter_mut().enumerate() {
                visit(index, item);
            }
        }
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

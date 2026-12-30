//! Deterministic integration of the first-order Saint-Venant scheme.
//! See docs/science/models/shallow-water-2d.md, sections 5 and 6.

mod boundary;
mod flux;
mod friction;
mod reconstruction;
mod repeat;
mod restart;
mod source;
mod state;
mod step;
mod sweep;
mod workers;

use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Stop};

use crate::Real;
pub use boundary::BoundaryBalance;
use boundary::OpenFaces;
pub use restart::Restart;
use state::{Axis, Grid, State};
use step::{advance, cfl_step};
use sweep::Sweep;
pub use workers::{integrate_threaded, solve_threaded};

/// Observe the initial state, then every accepted update, as borrowed arrays
/// (h, qx, qy) in the input's order. Boundaries default to walls.
/// Optional Manning friction acts after transport at the updated depth.
/// At and below dry_depth both discharges are zero, including at step 0.
/// For an entirely dry grid, advance straight to a time target or use one
/// second per stationary update if only a step count was requested.
/// Observer errors propagate immediately.
pub fn solve(
    study: &HydraulicStudy,
    observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real]) -> Result<(), String>,
) -> Result<(), String> {
    solve_with_balance(study, observer).map(|_| ())
}

/// As [`solve`], also returning applied open boundary volumes and warning times.
pub fn solve_with_balance(
    study: &HydraulicStudy,
    observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real]) -> Result<(), String>,
) -> Result<BoundaryBalance, String> {
    run::<true>(study, observer)
}

fn run<const REUSE: bool>(
    study: &HydraulicStudy,
    mut observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real]) -> Result<(), String>,
) -> Result<BoundaryBalance, String> {
    evolve::<REUSE>(study, None, None, None, |step, time, h, qx, qy, _| {
        observer(step, time, h, qx, qy)?;
        Ok(true)
    })
}

/// Observe the initial or restored state, then every accepted update with
/// cumulative physical boundary volumes. Return false to end normally at
/// this state or an error to abort. A positive output period additionally
/// clips steps to its absolute multiples in seconds, including after resume.
/// A restart never resets the step budget, clock or boundary diagnostics.
pub fn integrate(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real], BoundaryBalance) -> Result<bool, String>,
) -> Result<(), String> {
    evolve::<true>(study, restart, period_s, None, observer).map(|_| ())
}

fn evolve<const REUSE: bool>(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    pool: Option<&rayon::ThreadPool>,
    mut observer: impl FnMut(
        u64,
        Real,
        &[Real],
        &[Real],
        &[Real],
        BoundaryBalance,
    ) -> Result<bool, String>,
) -> Result<BoundaryBalance, String> {
    if period_s == Some(0) {
        return Err("output period must be positive".into());
    }
    let manning = study
        .resolved_manning()
        .map_err(|error| error.to_string())?
        .filter(|coefficients| coefficients.iter().any(|&n| n > 0.0));
    if let Some(saved) = restart {
        saved.check(study, period_s)?;
    }
    let mut grid = Grid::new(study);
    grid.parallel = pool.is_some();
    let mut maxima = if grid.parallel {
        vec![[0.0; 2]; grid.bed.len().div_ceil(Grid::BLOCK)]
    } else {
        Vec::new()
    };
    let mut x = Sweep::new(&grid, Axis::X)?;
    let mut y = Sweep::new(&grid, Axis::Y)?;
    let mut open = OpenFaces::new(&grid);
    let (step, mut time, mut state) = if let Some(saved) = restart {
        open.balance = saved.balance;
        (saved.step, saved.time, saved.state())
    } else {
        (0, 0.0, State::initial(study))
    };
    if REUSE {
        grid.repeated = grid.find_repetition(&state, manning.as_deref());
    }
    let mut next = state.clone();
    if !observer(step, time, &state.h, &state.qx, &state.qy, open.balance)? {
        return Ok(open.balance);
    }

    for index in step + 1..=MAX_STEPS {
        let mut update = || -> Result<Real, String> {
            let context = |why: String| format!("step {index} at t={time}: {why}");
            let traces = open
                .prepare(study, &state, time, &mut x, &mut y)
                .map_err(context)?;
            let limit = cfl_step(
                &grid,
                &state,
                study.gravity,
                study.cfl,
                study.dry_depth,
                traces.speeds,
                &mut maxima,
            )
            .map_err(context)?;
            let (dt, end) = restart::window(time, study.stop, period_s, traces.next_knot, limit);
            if !end.is_finite() || end <= time {
                return Err(context(format!("time failed to advance with dt={dt}")));
            }
            if limit.is_some() {
                if grid.parallel {
                    let (east, north) = rayon::join(
                        || x.evaluate(&grid, &state, study.gravity, study.dry_depth),
                        || y.evaluate(&grid, &state, study.gravity, study.dry_depth),
                    );
                    // Prefer the same error as the serial x-then-y sweep.
                    east.and(north).map_err(context)?;
                } else {
                    x.evaluate(&grid, &state, study.gravity, study.dry_depth)
                        .map_err(context)?;
                    y.evaluate(&grid, &state, study.gravity, study.dry_depth)
                        .map_err(context)?;
                }
                let fallback = sweep::prepare_update(&mut grid, &mut x, &mut y);
                advance(&grid, &state, &mut next, &x, &y, dt, study.dry_depth).map_err(context)?;
                if let Some(axis) = fallback
                    && axis.repeated_state(&grid, &next)
                {
                    grid.repeated = Some(axis);
                }
                if let Some(coefficients) = &manning {
                    friction::apply(&grid, &mut next, coefficients, dt, study.gravity);
                }
                if let Some(axis) = grid.repeated {
                    axis.replicate(&grid, &mut next);
                }
                open.accumulate(dt).map_err(context)?;
                std::mem::swap(&mut state, &mut next);
            }
            Ok(end)
        };
        time = match pool {
            Some(pool) => pool.install(update)?,
            None => update()?,
        };
        if !observer(index, time, &state.h, &state.qx, &state.qy, open.balance)? {
            return Ok(open.balance);
        }
        let done = match study.stop {
            Stop::Steps(count) => index == count,
            Stop::Time(target) => time == target,
        };
        if done {
            return Ok(open.balance);
        }
    }
    Err(format!(
        "stop time not reached after {MAX_STEPS} steps at t={time}"
    ))
}

#[cfg(test)]
mod tests;

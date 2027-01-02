//! Deterministic integration of the Saint-Venant equations. This module runs
//! the first-order scheme and hands the others to [`second`] and [`staggered`].
//! See docs/science/models/shallow-water-2d.md, sections 5 to 7.

mod active;
mod boundary;
mod flux;
mod friction;
pub mod perimeter;
mod reconstruction;
mod repeat;
mod restart;
mod second;
mod source;
mod staggered;
mod state;
mod step;
mod sweep;
mod workers;

use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Scheme, Stop};

use crate::Real;
use boundary::OpenFaces;
pub use boundary::{BoundaryBalance, Meeting};
pub use restart::Restart;
pub use second::{Enriched, EnrichedState};
pub use staggered::{FineState, OpeningFlow, OpeningState, RiverEntry, river_entries};
use state::{Axis, Grid, State};
use step::{advance, first_order_limit, top_speeds};
use sweep::Sweep;
pub use workers::{Workers, integrate_threaded, integrate_threaded_with_workers, solve_threaded};

/// Times a step may start again with half its length.
const RETRIES: usize = 40;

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
    evolve::<REUSE>(study, None, None, None, |step, time, [h, qx, qy], _, _| {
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
    mut observer: impl FnMut(
        u64,
        Real,
        &[Real],
        &[Real],
        &[Real],
        BoundaryBalance,
    ) -> Result<bool, String>,
) -> Result<(), String> {
    let observe = |step, time, [h, qx, qy]: [&[Real]; 3], balance, _: Enriched<'_>| {
        observer(step, time, h, qx, qy, balance)
    };
    evolve::<true>(study, restart, period_s, None, observe).map(|_| ())
}

fn evolve<const REUSE: bool>(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    pool: Option<&rayon::ThreadPool>,
    mut observer: impl FnMut(
        u64,
        Real,
        [&[Real]; 3],
        BoundaryBalance,
        Enriched<'_>,
    ) -> Result<bool, String>,
) -> Result<BoundaryBalance, String> {
    if period_s == Some(0) {
        return Err("output period must be positive".into());
    }
    if let Some(saved) = restart {
        saved.check(study, period_s)?;
    }
    match study.scheme {
        None | Some(Scheme::FirstOrder {}) => {}
        Some(Scheme::SecondOrder { .. }) => {
            return second::evolve(study, restart, period_s, pool, observer);
        }
        Some(Scheme::Staggered {}) => {
            return staggered::evolve(study, restart, period_s, pool, observer);
        }
    }
    let manning = study
        .resolved_manning()
        .map_err(|error| error.to_string())?
        .filter(|coefficients| coefficients.iter().any(|&n| n > 0.0));
    let mut grid = Grid::new(study);
    grid.active = pool.map(|_| active::Active::new(grid.bed.len()));
    let mut x = Sweep::new(&grid, Axis::X)?;
    let mut y = Sweep::new(&grid, Axis::Y)?;
    let mut open = OpenFaces::new(study, &grid);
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
    if !observer(step, time, state.fields(), open.balance, Enriched::NONE)? {
        return Ok(open.balance);
    }

    for index in step + 1..=MAX_STEPS {
        let mut update = || -> Result<Real, String> {
            let context = |why: String| format!("step {index} at t={time}: {why}");
            let traces = open
                .prepare(study, &state, time, &mut x, &mut y)
                .map_err(context)?;
            let speeds = top_speeds(&mut grid, &state, traces.speeds).map_err(context)?;
            let evaluate = |grid: &Grid, x: &mut Sweep, y: &mut Sweep| -> Result<(), String> {
                if grid.active.is_none() {
                    x.evaluate(grid, &state)?;
                    return y.evaluate(grid, &state);
                }
                let (east, north) =
                    rayon::join(|| x.evaluate(grid, &state), || y.evaluate(grid, &state));
                // Prefer the same error as the serial x-then-y sweep.
                east.and(north)
            };
            let noted = open.balance;
            let mut most: Option<Real> = None;
            // On a repetition mismatch the symmetry test must still
            // see the projected transport result before friction.
            let fused = grid.active.is_some() && grid.repeated.is_none();
            let mut fallback = None;
            for _ in 0..=RETRIES {
                let capped = |limit: Option<Real>| match (limit, most) {
                    (Some(limit), Some(most)) => Some(limit.min(most)),
                    _ => limit.or(most),
                };
                let window = |limit| {
                    let limit = capped(limit);
                    restart::window(time, study.stop, period_s, traces.next_knot, limit)
                };
                let (limit, dt, end) = open
                    .fit(
                        study,
                        time,
                        speeds,
                        window,
                        |speeds| first_order_limit(&grid, study.cfl, speeds),
                        Some(&mut |axis, face, flow| match axis {
                            Axis::X => x.store(face, flow),
                            Axis::Y => y.store(face, flow),
                        }),
                    )
                    .map_err(context)?;
                if !end.is_finite() || end <= time {
                    return Err(context(format!("time failed to advance with dt={dt}")));
                }
                if limit.is_none() {
                    return Ok(end);
                }
                if most.is_none() {
                    evaluate(&grid, &mut x, &mut y).map_err(context)?;
                    fallback = sweep::prepare_update(&mut grid, &mut x, &mut y);
                }
                let damping = if fused { manning.as_deref() } else { None };
                let near =
                    advance(&grid, &state, &mut next, &x, &y, dt, damping).map_err(context)?;
                let repeated = fallback.filter(|axis| axis.repeated_state(&grid, &next));
                if repeated.is_some() {
                    grid.repeated = repeated;
                }
                if !fused && let Some(coefficients) = &manning {
                    friction::apply(&grid, &mut next, coefficients, dt, study.gravity);
                }
                let near = if fused {
                    near
                } else {
                    step::within(&grid, &next, dt).map_err(context)?
                };
                if near {
                    if let Some(axis) = grid.repeated {
                        axis.replicate(&grid, &mut next);
                    }
                    open.accumulate(dt).map_err(context)?;
                    std::mem::swap(&mut state, &mut next);
                    return Ok(end);
                }
                // Gravity took the water too far. Start again from the same state.
                if fallback.is_some() {
                    grid.repeated = None;
                }
                open.balance = noted;
                most = Some(0.5 * dt);
            }
            Err(context(
                "water still crosses a cell in the shortest step".into(),
            ))
        };
        time = match pool {
            Some(pool) => pool.install(update)?,
            None => update()?,
        };
        if !observer(index, time, state.fields(), open.balance, Enriched::NONE)? {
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

//! Single-threaded verification of the first-order Saint-Venant scheme.
//! See docs/science/models/shallow-water-2d.md, sections 5 and 6.

mod flux;
mod friction;
mod reconstruction;
mod source;
mod state;
mod step;
mod sweep;

use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Stop};

use crate::Real;
use state::{Axis, Grid, State};
use step::{advance, cfl_step};
use sweep::Sweep;

/// Observe the initial state, then every accepted update, as borrowed arrays
/// (h, qx, qy) in the input's order. All boundaries are walls.
/// Optional Manning friction acts after transport at the updated depth.
/// At and below dry_depth both discharges are zero, including at step 0.
/// For an entirely dry grid, advance straight to a time target or use one
/// second per stationary update if only a step count was requested.
/// Observer errors propagate immediately.
pub fn solve(
    study: &HydraulicStudy,
    mut observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real]) -> Result<(), String>,
) -> Result<(), String> {
    let manning = study
        .resolved_manning()
        .map_err(|error| error.to_string())?
        .filter(|coefficients| coefficients.iter().any(|&n| n > 0.0));
    let grid = Grid::new(study);
    let mut x = Sweep::new(&grid, Axis::X)?;
    let mut y = Sweep::new(&grid, Axis::Y)?;
    let mut state = State::initial(study);
    let mut next = state.clone();
    let mut time = 0.0;
    observer(0, time, &state.h, &state.qx, &state.qy)?;

    for index in 1..=MAX_STEPS {
        let context = |why: String| format!("step {index} at t={time}: {why}");
        let limit =
            cfl_step(&grid, &state, study.gravity, study.cfl, study.dry_depth).map_err(context)?;
        let (dt, end) = match (study.stop, limit) {
            (Stop::Time(target), None) => (target - time, target),
            (Stop::Time(target), Some(dt)) if target - time <= dt => (target - time, target),
            (_, Some(dt)) => (dt, time + dt),
            (Stop::Steps(_), None) => (1.0, time + 1.0),
        };
        if !end.is_finite() || end <= time {
            return Err(context(format!("time failed to advance with dt={dt}")));
        }
        if limit.is_some() {
            x.evaluate(&grid, &state, study.gravity, study.dry_depth)
                .map_err(context)?;
            y.evaluate(&grid, &state, study.gravity, study.dry_depth)
                .map_err(context)?;
            advance(&grid, &state, &mut next, &x, &y, dt, study.dry_depth).map_err(context)?;
            if let Some(coefficients) = &manning {
                friction::apply(&grid, &mut next, coefficients, dt, study.gravity);
            }
            std::mem::swap(&mut state, &mut next);
        }
        time = end;
        observer(index, time, &state.h, &state.qx, &state.qy)?;
        let done = match study.stop {
            Stop::Steps(count) => index == count,
            Stop::Time(target) => time == target,
        };
        if done {
            return Ok(());
        }
    }
    Err(format!(
        "stop time not reached after {MAX_STEPS} steps at t={time}"
    ))
}

#[cfg(test)]
mod tests;

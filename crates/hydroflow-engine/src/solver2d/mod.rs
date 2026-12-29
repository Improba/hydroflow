//! Single-threaded, wet-bed verification of the first-order Saint-Venant scheme.
//! See docs/science/models/shallow-water-2d.md, sections 5 and 6.

mod flux;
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
/// (h, qx, qy) in the input's order. No friction. All boundaries are walls.
/// A cell reaching dry_depth stops the run before publishing the failed step.
/// Observer errors propagate immediately.
pub fn solve(
    study: &HydraulicStudy,
    mut observer: impl FnMut(u64, Real, &[Real], &[Real], &[Real]) -> Result<(), String>,
) -> Result<(), String> {
    study.validate().map_err(|error| error.to_string())?;
    let grid = Grid::new(study);
    let mut x = Sweep::new(&grid, Axis::X)?;
    let mut y = Sweep::new(&grid, Axis::Y)?;
    let mut state = State::initial(study);
    let mut next = State::initial(study);
    let mut time = 0.0;
    observer(0, time, &state.h, &state.qx, &state.qy)?;

    for index in 1..=MAX_STEPS {
        let context = |why: String| format!("step {index} at t={time}: {why}");
        let limit = cfl_step(&grid, &state, study.gravity, study.cfl).map_err(context)?;
        let (dt, end) = match study.stop {
            Stop::Time(target) if target - time <= limit => (target - time, target),
            _ => (limit, time + limit),
        };
        if !end.is_finite() || end <= time {
            return Err(context(format!("time failed to advance with dt={dt}")));
        }
        x.evaluate(&grid, &state, study.gravity).map_err(context)?;
        y.evaluate(&grid, &state, study.gravity).map_err(context)?;
        advance(&grid, &state, &mut next, &x, &y, dt, study.dry_depth).map_err(context)?;
        std::mem::swap(&mut state, &mut next);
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

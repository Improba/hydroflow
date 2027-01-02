//! External trace measurements for the frozen inclined-plane strips.

mod inputs;
mod references;
#[cfg(test)]
mod tests;

use super::cases::Setup;
use super::{
    Cli, Frame, MetricValue, Outcome, Run, Scratch, attach_measurements, compensated_sum,
    run_with_observer,
};
use crate::model::Case;
use hydroflow_model::hydraulic::MAX_STEPS;
use inputs::{Axis, Grid, Plane};
use std::path::Path;

const L03: &str = "l03-lame-mince-forte-pente";
const L04: &str = "l04-pente-uniforme-rapports";
const FINAL: &str = "final-state-reference";
const ALL_STEPS: &str = "all-accepted-states";

pub(super) fn supports(id: &str) -> bool {
    matches!(id, L03 | L04)
}

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let setup = inputs::setup(case)?;
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    if case.id == L03 {
        let depth = thin_sheet(root, case, &setup, cli, &scratch, outcome)?;
        attach_measurements(case, outcome, [(depth, FINAL)])
    } else {
        references::check_uniform_flow(root, case)?;
        let [terminal, recurrence] = uniform_slope(&setup, cli, &scratch, outcome)?;
        attach_measurements(
            case,
            outcome,
            [(vec![terminal], FINAL), (vec![recurrence], ALL_STEPS)],
        )
    }
}

fn thin_sheet(
    root: &Path,
    case: &Case,
    setup: &Setup,
    cli: &Cli,
    scratch: &Scratch,
    outcome: &mut Outcome,
) -> Result<Vec<MetricValue>, String> {
    let plane = Plane::new(setup, "inflow_depth_m")?;
    let discharge = setup.number("inflow_discharge_m2_s")?;
    let grids = inputs::thin_grids(setup)?;
    // Preflight every locked artefact before starting the first external run.
    let profiles = references::bernoulli(root, case, &grids)?;
    let mut measurements = Vec::with_capacity(grids.len());
    for ((along, dx), profile) in grids.into_iter().zip(profiles) {
        let mut worst = 0.0_f64;
        for axis in Axis::BOTH {
            let grid = plane.grid(along, dx, axis);
            let input = plane.thin_study(grid, discharge);
            let (run, frame) = run_with_observer(
                cli,
                &scratch.0,
                outcome.runs.len(),
                &input,
                MAX_STEPS,
                |_, _, _| Ok(()),
            )
            .map_err(|error| format!("{}: {error}", input.label))?;
            outcome.runs.push(Run::Hydraulic(run));
            worst = worst.max(
                depth_error(grid, &frame, &profile)
                    .map_err(|error| format!("{}: {error}", input.label))?,
            );
        }
        measurements.push(MetricValue::scalar(&format!("l1-depth-{along}"), worst));
    }
    Ok(measurements)
}

fn uniform_slope(
    setup: &Setup,
    cli: &Cli,
    scratch: &Scratch,
    outcome: &mut Outcome,
) -> Result<[MetricValue; 2], String> {
    let plane = Plane::new(setup, "normal_depth_m")?;
    let roughness = setup.number("manning_n")?;
    let mut terminal = 0.0_f64;
    let mut recurrence = 0.0_f64;
    for (ratio, along, dx) in inputs::uniform_grids(setup)? {
        for axis in Axis::BOTH {
            let grid = plane.grid(along, dx, axis);
            let input = plane.periodic_study(grid, ratio, roughness);
            let mut reference = Recurrence::new(plane, roughness);
            let (run, frame) = run_with_observer(
                cli,
                &scratch.0,
                outcome.runs.len(),
                &input,
                MAX_STEPS,
                |_, time, frame| reference.observe(axis, time, frame),
            )
            .map_err(|error| format!("{}: {error}", input.label))?;
            outcome.runs.push(Run::Hydraulic(run));
            terminal = terminal.max(
                velocity_error(grid, &frame, reference.normal)
                    .map_err(|error| format!("{}: {error}", input.label))?,
            );
            recurrence = recurrence.max(reference.max_error);
        }
    }
    Ok([
        MetricValue::scalar("velocity-relative-error", terminal),
        MetricValue::scalar("manning-recurrence-relative-error", recurrence),
    ])
}

fn depth_error(grid: Grid, frame: &Frame, profile: &[f64]) -> Result<f64, String> {
    let mut worst = 0.0_f64;
    for row in 0..grid.across {
        let error = compensated_sum(
            profile
                .iter()
                .enumerate()
                .map(|(k, reference)| (frame.h[grid.index(row, k)] - reference).abs()),
        ) * grid.dx;
        if !error.is_finite() {
            return Err(format!("invalid final depth error in row {row}"));
        }
        worst = worst.max(error);
    }
    Ok(worst)
}

fn velocity_error(grid: Grid, frame: &Frame, normal: f64) -> Result<f64, String> {
    let (longitudinal, _) = grid.axis.momenta(frame);
    let mut worst = 0.0_f64;
    for row in 0..grid.across {
        let total = compensated_sum((0..grid.along).map(|k| {
            let cell = grid.index(row, k);
            longitudinal[cell] / frame.h[cell]
        }));
        let error = (total / grid.along as f64 / normal - 1.0).abs();
        if !error.is_finite() {
            return Err(format!("invalid final longitudinal velocity in row {row}"));
        }
        worst = worst.max(error);
    }
    Ok(worst)
}

struct Recurrence {
    acceleration: f64,
    depth: f64,
    normal: f64,
    time: f64,
    speed: f64,
    max_error: f64,
}

impl Recurrence {
    fn new(plane: Plane, roughness: f64) -> Self {
        Self {
            acceleration: plane.gravity * plane.slope,
            depth: plane.depth,
            normal: libm::pow(plane.depth, 2.0 / 3.0) * plane.slope.sqrt() / roughness,
            time: 0.0,
            speed: 0.0,
            max_error: 0.0,
        }
    }

    fn observe(&mut self, axis: Axis, time: f64, frame: &Frame) -> Result<(), String> {
        // The trace reader has already checked the accepted step sequence.
        // Solve u + (g S dt / u_n^2) u^2 = u_previous + g S dt using its
        // cancellation-free root, independently of the engine friction update.
        let impulse = self.acceleration * (time - self.time);
        let rhs = self.speed + impulse;
        let term = 4.0 * impulse * rhs / self.normal.powi(2);
        self.speed = 2.0 * rhs / (1.0 + (1.0 + term).sqrt());
        self.time = time;

        let (longitudinal, transverse) = axis.momenta(frame);
        for (cell, ((&h, &q), &qt)) in frame.h.iter().zip(longitudinal).zip(transverse).enumerate()
        {
            let errors = [
                (h / self.depth - 1.0).abs(),
                ((q / h - self.speed) / self.normal).abs(),
                (qt / h / self.normal).abs(),
            ];
            for error in errors {
                if !error.is_finite() {
                    return Err(format!(
                        "invalid Manning recurrence measurement at cell {cell}"
                    ));
                }
                self.max_error = self.max_error.max(error);
            }
        }
        Ok(())
    }
}

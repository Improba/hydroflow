//! M01. Score the first steady observation only, never the forcing station.

mod inputs;
mod reduction;
#[cfg(test)]
mod tests;

use super::wet::{self, Frame, HydraulicRun, compensated_sum};
use super::{Cli, Comparison, Measurement, Outcome, Run, hash_file};
use crate::model::{Case, Threshold};
use hydroflow_model::hydraulic::HydraulicStudy;
use inputs::{Experiment, Provenance};
use reduction::{Changes, Profile, Score};
use serde::Serialize;
use std::path::Path;
use std::time::Instant;

const NX: usize = 996;
const NY: usize = 27;
const DX: f64 = 0.015;
const GRAVITY: f64 = 9.81;
const INTERVAL_S: u32 = 10;
const TIMEOUT_S: u32 = 2000;
const REQUIRED: usize = 3;
const RELATIVE_CHANGE: f64 = 1e-10;
const METRIC: &str = "maximum-upstream-stage-error";

#[derive(Serialize)]
pub struct CordobaRun {
    run_id: String,
    experiment: usize,
    provenance: Box<Provenance>,
    inlet_x_m: f64,
    prescribed_inflow_m2_s: f64,
    held_out_row: usize,
    outlet_x_m: f64,
    outlet_stage_m: f64,
    maximum_secant_deg: f64,
    steps: u64,
    elapsed_s: u32,
    initial_volume_m3: f64,
    history: Vec<Sample>,
    first_steady_s: Option<u32>,
    last_sidewall_profile: Box<Profile>,
    steady_score: Option<Box<Score>>,
    execution_error: Option<String>,
}

#[derive(Serialize)]
struct Sample {
    time_s: u32,
    cumulative_steps: u64,
    changes: Changes,
    consecutive_intervals: usize,
    volume_m3: f64,
    cumulative_inflow_m3: f64,
    cumulative_outflow_m3: f64,
    cumulative_residual_m3: f64,
    volume_scale_m3: f64,
    relative_residual: f64,
    window: HydraulicRun,
}

pub(super) fn evaluate(root: &Path, case: &Case, cli: &Cli) -> Outcome {
    let start = Instant::now();
    let mut outcome = Outcome::default();
    if let Err(error) = evaluate_all(root, case, cli, &mut outcome) {
        outcome.verdict = "execution-error";
        outcome.reason = Some(error);
    }
    outcome.duration_s = Some(start.elapsed().as_secs_f64());
    outcome
}

fn evaluate_all(root: &Path, case: &Case, cli: &Cli, outcome: &mut Outcome) -> Result<(), String> {
    let threshold = inputs::registered(root, case)?;
    let (experiments, provenance) = inputs::load(root, cli)?;
    let mut failures = Vec::new();
    let mut timed_out = Vec::new();
    let mut maxima = Vec::new();
    check_cli(cli)?;
    for experiment in experiments {
        let run = experiment.run(cli, &provenance);
        if let Some(error) = &run.execution_error {
            failures.push(format!("{} at {} s: {error}", run.run_id, run.elapsed_s));
        } else if let Some(score) = &run.steady_score {
            maxima.push(score.maximum_absolute_error_m);
        } else {
            timed_out.push(run.experiment);
        }
        outcome.runs.push(Run::Cordoba(run));
        check_cli(cli)?;
    }
    if !failures.is_empty() {
        return Err(failures.join(" | "));
    }
    verdict(outcome, threshold, &timed_out, &maxima)
}

fn check_cli(cli: &Cli) -> Result<(), String> {
    if hash_file(&cli.path).map_err(|e| format!("hash M01 CLI: {e}"))? != cli.sha256 {
        return Err("M01 executable changed after capability discovery".into());
    }
    Ok(())
}

fn verdict(
    outcome: &mut Outcome,
    threshold: &Threshold,
    timed_out: &[usize],
    maxima: &[f64],
) -> Result<(), String> {
    if !timed_out.is_empty() {
        outcome.verdict = "fail";
        outcome.reason = Some(format!(
            "M01 no convergence by {TIMEOUT_S} s in experiments {timed_out:?}. No aggregate score."
        ));
        return Ok(());
    }
    if maxima.len() != 8 || maxima.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err("M01 requires eight complete steady scores".into());
    }
    let value = maxima.iter().copied().fold(0.0, f64::max);
    let comparison = Comparison::new(value, threshold)?;
    outcome.verdict = if comparison.passed {
        "pass"
    } else {
        outcome.reason =
            Some("M01 maximum upstream stage error exceeds the order1 threshold".into());
        "fail"
    };
    outcome.metrics.push(Measurement {
        name: METRIC.into(),
        value,
        basis: "first-steady-sidewall-stage-minus-observed",
        grids: vec![],
        errors: maxima.to_vec(),
        adjacent_orders: vec![],
        comparisons: vec![comparison],
    });
    Ok(())
}

impl Experiment {
    fn run(&self, cli: &Cli, provenance: &Provenance) -> CordobaRun {
        let mut study = self.study();
        let mut report = CordobaRun {
            run_id: format!("cordoba-{}", self.id),
            experiment: self.id,
            provenance: Box::new(provenance.clone()),
            inlet_x_m: self.x_in,
            prescribed_inflow_m2_s: self.q,
            held_out_row: self.outlet_row(),
            outlet_x_m: self.x_in + NX as f64 * DX,
            outlet_stage_m: self.outlet_stage,
            maximum_secant_deg: self.maximum_secant(),
            steps: 0,
            elapsed_s: 0,
            initial_volume_m3: volume(&study.h),
            history: vec![],
            first_steady_s: None,
            last_sidewall_profile: Box::new(self.profile(&study)),
            steady_score: None,
            execution_error: None,
        };
        if let Err(error) = report.advance(self, &mut study, cli) {
            report.execution_error = Some(error);
        }
        report
    }
}

fn volume(h: &[f64]) -> f64 {
    compensated_sum(h.iter().copied()) * DX * DX
}

// Both boundary totals are positive magnitudes. A positive residual means surplus water.
fn balance(initial: f64, current: f64, inflow: f64, outflow: f64) -> Result<(f64, f64), String> {
    let residual = compensated_sum([current, -initial, -inflow, outflow].into_iter());
    let scale = current.max(initial).max(inflow).max(outflow);
    if !residual.is_finite() || !scale.is_finite() || scale <= 0.0 {
        return Err("invalid cumulative volume balance".into());
    }
    Ok((residual, scale))
}

impl CordobaRun {
    fn advance(
        &mut self,
        input: &Experiment,
        study: &mut HydraulicStudy,
        cli: &Cli,
    ) -> Result<(), String> {
        input.check_faces(&study.h, &study.qx)?;
        while self.elapsed_s < TIMEOUT_S {
            // Fixed boundary data and bed. The local clock restarts at zero.
            let (window, frame) = wet::run_endpoints(cli, study)?;
            let sample = self.reduce(window, study, &frame)?;
            self.steps = sample.cumulative_steps;
            self.elapsed_s = sample.time_s;
            let steady = sample.consecutive_intervals == REQUIRED;
            self.history.push(sample);
            study.h = frame.h;
            study.qx = frame.qx;
            study.qy = frame.qy;
            *self.last_sidewall_profile = input.profile(study);
            input.check_faces(&study.h, &study.qx)?;
            if steady {
                self.first_steady_s = Some(self.elapsed_s);
                self.steady_score = Some(Box::new(input.score(&self.last_sidewall_profile)?));
                break;
            }
        }
        Ok(())
    }

    fn reduce(
        &self,
        window: HydraulicRun,
        previous: &HydraulicStudy,
        frame: &Frame,
    ) -> Result<Sample, String> {
        let changes = Changes::between(previous, frame)?;
        let consecutive_intervals = changes.streak(
            self.history
                .last()
                .map_or(0, |sample| sample.consecutive_intervals),
        );
        let flow = window
            .boundary_balance
            .as_ref()
            .ok_or("missing M01 boundary ledger")?;
        if flow.inflow_m3 <= 0.0 {
            return Err("no inflow despite a strictly positive prescribed discharge".into());
        }
        let balances = self
            .history
            .iter()
            .filter_map(|s| s.window.boundary_balance.as_ref())
            .chain(std::iter::once(flow));
        let inflow = compensated_sum(balances.clone().map(|b| b.inflow_m3));
        let outflow = compensated_sum(balances.map(|b| b.outflow_m3));
        let current = volume(&frame.h);
        let (residual, scale) = balance(self.initial_volume_m3, current, inflow, outflow)?;
        Ok(Sample {
            time_s: self.elapsed_s + INTERVAL_S,
            cumulative_steps: self.steps + window.steps,
            changes,
            consecutive_intervals,
            volume_m3: current,
            cumulative_inflow_m3: inflow,
            cumulative_outflow_m3: outflow,
            cumulative_residual_m3: residual,
            volume_scale_m3: scale,
            relative_residual: residual.abs() / scale,
            window,
        })
    }
}

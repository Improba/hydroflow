//! Scientific verification for the first-order wet-bed studies.

mod cases;
mod invariants;
mod trace;

use super::{Cli, Comparison, Measurement, Outcome, Run, Scratch, read_response, sha256};
use crate::model::{Case, Metric};
use hydroflow_model::hydraulic::HydraulicStudy;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

struct StudyRun {
    label: String,
    study: HydraulicStudy,
}

#[derive(Debug)]
struct Frame {
    h: Vec<f64>,
    qx: Vec<f64>,
    qy: Vec<f64>,
}

#[derive(Default)]
struct MetricValue {
    name: String,
    value: f64,
    grids: Vec<i64>,
    errors: Vec<f64>,
    adjacent_orders: Vec<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Summary {
    steps: u64,
    elapsed_s: f64,
}

#[derive(Serialize)]
pub struct HydraulicRun {
    run_id: String,
    nx: usize,
    ny: usize,
    cells: usize,
    steps: u64,
    elapsed_s: f64,
    threads: u32,
    cli_duration_s: f64,
    trace_duration_s: f64,
    study_sha256: String,
    trace_sha256: String,
}

pub(super) fn evaluate(root: &Path, case: &Case, cli: &Cli) -> Option<Outcome> {
    let start = Instant::now();
    let mut outcome = Outcome::default();
    let result = match cases::studies(case) {
        Ok(Some(studies)) => measure(root, case, cli, studies, &mut outcome),
        Ok(None) => return None,
        Err(error) => Err(error),
    };
    match result {
        Ok(())
            if outcome
                .metrics
                .iter()
                .flat_map(|m| &m.comparisons)
                .all(|c| c.passed) =>
        {
            outcome.verdict = "pass";
        }
        Ok(()) => {
            outcome.verdict = "fail";
            outcome.reason =
                Some("one or more measurements violated a first-order threshold".into());
        }
        Err(error) => {
            outcome.verdict = "execution-error";
            outcome.reason = Some(error);
        }
    }
    outcome.duration_s = Some(start.elapsed().as_secs_f64());
    Some(outcome)
}

fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    studies: Vec<StudyRun>,
    outcome: &mut Outcome,
) -> Result<(), String> {
    if studies.is_empty() || case.metric.is_empty() {
        return Err("scientific verification requires studies and metrics".into());
    }
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    let mut reducer = invariants::AllSteps::new(case)?;
    let mut frames = Vec::with_capacity(studies.len());
    for (index, study) in studies.iter().enumerate() {
        let run = run(cli, &scratch.0, index, study, &mut reducer)
            .map_err(|error| format!("{}: {error}", study.label))?;
        outcome.runs.push(Run::Hydraulic(run.0));
        frames.push(run.1);
    }

    let mut by_name = BTreeMap::new();
    let all_steps = reducer.metrics();
    let final_metrics = cases::final_metrics(root, case, &studies, &frames)?;
    for (values, basis) in [
        (all_steps, "all-accepted-states"),
        (final_metrics, "final-state-reference"),
    ] {
        for value in values {
            let name = value.name.clone();
            if by_name.insert(name.clone(), (value, basis)).is_some() {
                return Err(format!("duplicate scientific measurement for {name}"));
            }
        }
    }
    outcome.metrics = case
        .metric
        .iter()
        .map(|metric| {
            let (value, basis) = by_name
                .remove(&metric.name)
                .ok_or_else(|| format!("missing scientific measurement for {}", metric.name))?;
            compare(metric, value, basis)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some((name, _)) = by_name.first_key_value() {
        return Err(format!("unexpected scientific measurement {name}"));
    }
    Ok(())
}

fn compare(
    metric: &Metric,
    measured: MetricValue,
    basis: &'static str,
) -> Result<Measurement, String> {
    let value = metric
        .target
        .map_or(measured.value, |target| (measured.value - target).abs());
    let comparisons = metric
        .threshold
        .iter()
        .filter(|threshold| threshold.config == "order1")
        .map(|threshold| Comparison::new(value, threshold))
        .collect::<Result<Vec<_>, _>>()?;
    if comparisons.is_empty() {
        return Err(format!("{} has no first-order threshold", metric.name));
    }
    Ok(Measurement {
        name: measured.name,
        value,
        basis,
        grids: measured.grids,
        errors: measured.errors,
        adjacent_orders: measured.adjacent_orders,
        comparisons,
    })
}

fn run(
    cli: &Cli,
    scratch: &Path,
    index: usize,
    input: &StudyRun,
    reducer: &mut invariants::AllSteps,
) -> Result<(HydraulicRun, Frame), String> {
    let study = &input.study;
    study
        .validate()
        .map_err(|error| format!("invalid study: {error}"))?;
    if matches!(reducer, invariants::AllSteps::Symmetry { .. }) && study.nx != study.ny {
        return Err("depth transposition requires a square grid".into());
    }
    let study_path = scratch.join(format!("study-{index}.json"));
    let output_name = format!("run-{index}");
    let bytes = serde_json::to_vec(study).map_err(|error| format!("encode study: {error}"))?;
    let study_sha256 = sha256(&bytes);
    fs::write(&study_path, bytes).map_err(|error| format!("write study: {error}"))?;
    let start = Instant::now();
    let summary: Summary = read_response(
        Command::new(&cli.path)
            .arg("verify-2d")
            .arg(&study_path)
            .arg(scratch.join(&output_name))
            .output()
            .map_err(|error| format!("launch verification CLI: {error}"))?,
    )?;
    let cli_duration_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let (frame, trace_sha256) = trace::read(scratch, &output_name, study, &summary, |frame| {
        reducer.observe(study, frame)
    })?;
    Ok((
        HydraulicRun {
            run_id: input.label.clone(),
            nx: study.nx,
            ny: study.ny,
            cells: study.h.len(),
            steps: summary.steps,
            elapsed_s: summary.elapsed_s,
            threads: 1,
            cli_duration_s,
            trace_duration_s: start.elapsed().as_secs_f64(),
            study_sha256,
            trace_sha256,
        },
        frame,
    ))
}

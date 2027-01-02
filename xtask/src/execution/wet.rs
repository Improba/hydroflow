//! Scientific verification for first-order shallow-water studies.

mod adaptive;
mod basins;
mod boundaries;
mod cases;
mod channels;
mod invariants;
mod manning;
pub(super) mod oracle_inputs;
mod regression;
mod slopes;
mod trace;
pub(super) mod workers;

use super::{Cli, Comparison, Measurement, Outcome, Run, Scratch, read_response, sha256};
use crate::model::{Case, Metric};
use hydroflow_model::hydraulic::{Boundary, HydraulicStudy, MAX_STEPS};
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
pub(super) struct Frame {
    pub(super) h: Vec<f64>,
    pub(super) qx: Vec<f64>,
    pub(super) qy: Vec<f64>,
}

#[derive(Default)]
struct MetricValue {
    name: String,
    value: f64,
    grids: Vec<i64>,
    errors: Vec<f64>,
    adjacent_orders: Vec<f64>,
}

impl MetricValue {
    fn scalar(name: &str, value: f64) -> Self {
        Self {
            name: name.into(),
            value,
            ..Self::default()
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Summary {
    steps: u64,
    elapsed_s: f64,
    #[serde(default, deserialize_with = "present")]
    boundary_balance: Option<BoundaryBalance>,
    #[serde(default, deserialize_with = "present")]
    requested_threads: Option<u32>,
    #[serde(default, deserialize_with = "present")]
    effective_threads: Option<u32>,
}

fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BoundaryBalance {
    pub(super) inflow_m3: f64,
    pub(super) outflow_m3: f64,
    backflow_m3: f64,
    #[serde(deserialize_with = "Option::deserialize")]
    first_backflow_s: Option<f64>,
    #[serde(deserialize_with = "Option::deserialize")]
    first_approximate_outflow_s: Option<f64>,
}

impl Summary {
    fn validate_threads(&self, requested: Option<u32>) -> Result<(), String> {
        if self.requested_threads == requested && self.effective_threads == requested {
            return Ok(());
        }
        Err(format!(
            "worker-count metadata disagrees with invocation {:?}: reported requested {:?}, effective {:?}",
            requested, self.requested_threads, self.effective_threads
        ))
    }

    fn validate_boundary_balance(&self, study: &HydraulicStudy) -> Result<(), String> {
        let balance = match (&study.boundaries, &self.boundary_balance) {
            (None, None) => return Ok(()),
            (Some(boundaries), Some(balance)) => (boundaries, balance),
            (Some(_), None) => return Err("CLI omitted required boundary_balance".into()),
            (None, Some(_)) => return Err("CLI returned unexpected boundary_balance".into()),
        };
        let (boundaries, balance) = balance;
        for (name, value) in [
            ("inflow_m3", balance.inflow_m3),
            ("outflow_m3", balance.outflow_m3),
            ("backflow_m3", balance.backflow_m3),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("invalid boundary_balance.{name}: {value}"));
            }
        }
        for (name, time) in [
            ("first_backflow_s", balance.first_backflow_s),
            (
                "first_approximate_outflow_s",
                balance.first_approximate_outflow_s,
            ),
        ] {
            if let Some(time) = time
                && !(time.is_finite() && time >= 0.0 && time < self.elapsed_s)
            {
                return Err(format!("invalid boundary_balance.{name}: {time} s"));
            }
        }
        if balance.backflow_m3 > balance.inflow_m3
            || (balance.backflow_m3 > 0.0 && balance.first_backflow_s.is_none())
        {
            return Err("inconsistent free-outlet backflow volume or warning".into());
        }
        let free_outflow = [
            &boundaries.west,
            &boundaries.east,
            &boundaries.south,
            &boundaries.north,
        ]
        .into_iter()
        .any(|face| matches!(face, Boundary::Outflow));
        if !free_outflow
            && (balance.backflow_m3 != 0.0
                || balance.first_backflow_s.is_some()
                || balance.first_approximate_outflow_s.is_some())
        {
            return Err("CLI reported free-outlet diagnostics with no free outlet".into());
        }
        Ok(())
    }
}

#[derive(Clone, Serialize)]
pub struct HydraulicRun {
    run_id: String,
    nx: usize,
    ny: usize,
    cells: usize,
    pub(super) steps: u64,
    elapsed_s: f64,
    threads: u32,
    cli_duration_s: f64,
    trace_duration_s: f64,
    pub(super) study_sha256: String,
    pub(super) trace_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    intervals: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    wetting_probes: Vec<invariants::WettingProbe>,
    #[serde(skip_serializing_if = "Option::is_none")]
    input_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    conservation: Option<manning::Conservation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) boundary_balance: Option<BoundaryBalance>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    worker_identity: Option<Box<workers::IdentityEvidence>>,
}

pub(super) fn evaluate(root: &Path, case: &Case, cli: &Cli) -> Option<Outcome> {
    let start = Instant::now();
    let mut outcome = Outcome::default();
    let result = if case.id == workers::CASE {
        workers::measure(root, case, cli, &mut outcome)
    } else if regression::handles(&case.id) {
        regression::measure(root, case, cli, &mut outcome)
    } else if basins::supports(&case.id) {
        basins::measure(root, case, cli, &mut outcome)
    } else if matches!(case.id.as_str(), manning::A03 | manning::L07) {
        manning::measure(root, case, cli, &mut outcome)
    } else if boundaries::supports(&case.id) {
        boundaries::measure(root, case, cli, &mut outcome)
    } else if channels::supports(&case.id) {
        channels::measure(root, case, cli, &mut outcome)
    } else if slopes::supports(&case.id) {
        slopes::measure(root, case, cli, &mut outcome)
    } else {
        match cases::studies(case) {
            Ok(Some(studies)) => measure(root, case, cli, studies, &mut outcome),
            Ok(None) => return None,
            Err(error) => Err(error),
        }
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
    for (index, input) in studies.iter().enumerate() {
        let study = &input.study;
        if matches!(reducer, invariants::AllSteps::Symmetry { .. }) && study.nx != study.ny {
            return Err("depth transposition requires a square grid".into());
        }
        let mut probes = invariants::WettingProbe::for_case(&case.id, study)?;
        let (mut run, frame) = run_with_observer(
            cli,
            &scratch.0,
            index,
            input,
            step_cap(&case.id),
            |index, time, frame| {
                reducer.observe(study, index, frame);
                for probe in &mut probes {
                    probe.observe(index, time, frame);
                }
                Ok(())
            },
        )
        .map_err(|error| format!("{}: {error}", input.label))?;
        run.wetting_probes = probes;
        outcome.runs.push(Run::Hydraulic(run));
        frames.push(frame);
    }
    if case.id == cases::WAVE && std::env::var_os("HYDROFLOW_A12_OUTPUT").is_some() {
        adaptive::retain(root, case, &studies, &frames, outcome)?;
    }
    let all_steps = reducer.metrics();
    let final_metrics = cases::final_metrics(root, case, &studies, &frames)?;
    attach_measurements(
        case,
        outcome,
        [
            (all_steps, "all-accepted-states"),
            (final_metrics, "final-state-reference"),
        ],
    )
}

fn step_cap(id: &str) -> u64 {
    match id {
        cases::STOKER | cases::TRANSPOSE | cases::A06 | cases::A06_INVARIANTS => 900,
        _ => MAX_STEPS,
    }
}

// Neumaier compensation retains roundoff residuals in iteration order.
pub(super) fn compensated_sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut total: f64 = 0.0;
    let mut correction = 0.0;
    for value in values {
        let next = total + value;
        correction += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    total + correction
}

fn attach_measurements(
    case: &Case,
    outcome: &mut Outcome,
    groups: impl IntoIterator<Item = (Vec<MetricValue>, &'static str)>,
) -> Result<(), String> {
    if case.metric.is_empty() {
        return Err("scientific verification requires metrics".into());
    }
    let mut by_name = BTreeMap::new();
    for (values, basis) in groups {
        for value in values {
            let name = value.name.clone();
            if by_name.insert(name.clone(), (value, basis)).is_some() {
                return Err(format!("duplicate scientific measurement for {name}"));
            }
        }
    }
    let metrics = case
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
    outcome.metrics = metrics;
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

fn run_with_observer(
    cli: &Cli,
    scratch: &Path,
    index: usize,
    input: &StudyRun,
    max_steps: u64,
    observe: impl FnMut(u64, f64, &Frame) -> Result<(), String>,
) -> Result<(HydraulicRun, Frame), String> {
    run_with_worker_count(cli, scratch, index, input, max_steps, None, observe)
}

fn run_with_worker_count(
    cli: &Cli,
    scratch: &Path,
    index: usize,
    input: &StudyRun,
    max_steps: u64,
    requested_threads: Option<u32>,
    observe: impl FnMut(u64, f64, &Frame) -> Result<(), String>,
) -> Result<(HydraulicRun, Frame), String> {
    execute_trace(
        cli,
        scratch,
        index,
        input,
        max_steps,
        Trace::All(requested_threads),
        observe,
    )
}

enum Trace {
    All(Option<u32>),
    Endpoints,
}

pub(super) fn run_endpoints(
    cli: &Cli,
    study: &HydraulicStudy,
) -> Result<(HydraulicRun, Frame), String> {
    let scratch = Scratch::new().map_err(|why| why.to_string())?;
    let input = StudyRun {
        label: "window".into(),
        study: study.clone(),
    };
    execute_trace(
        cli,
        &scratch.0,
        0,
        &input,
        hydroflow_model::hydraulic::MAX_STEPS,
        Trace::Endpoints,
        |_, _, _| Ok(()),
    )
}

fn execute_trace(
    cli: &Cli,
    scratch: &Path,
    index: usize,
    input: &StudyRun,
    max_steps: u64,
    mode: Trace,
    observe: impl FnMut(u64, f64, &Frame) -> Result<(), String>,
) -> Result<(HydraulicRun, Frame), String> {
    let (subcommand, requested_threads) = match mode {
        Trace::All(count) => ("verify-2d", count),
        Trace::Endpoints => ("verify-2d-final", None),
    };
    let study = &cli.with_scheme(&input.study);
    study
        .validate()
        .map_err(|error| format!("invalid study: {error}"))?;
    let study_path = scratch.join(format!("study-{index}.json"));
    let output_name = format!("run-{index}");
    let bytes = serde_json::to_vec(study).map_err(|error| format!("encode study: {error}"))?;
    let study_sha256 = sha256(&bytes);
    fs::write(&study_path, bytes).map_err(|error| format!("write study: {error}"))?;
    let start = Instant::now();
    let mut command = Command::new(&cli.path);
    command
        .arg(subcommand)
        .arg(&study_path)
        .arg(scratch.join(&output_name));
    if let Some(count) = requested_threads {
        command.arg("--threads").arg(count.to_string());
    }
    let summary: Summary = read_response(
        command
            .output()
            .map_err(|error| format!("launch verification CLI: {error}"))?,
    )?;
    let cli_duration_s = start.elapsed().as_secs_f64();
    summary.validate_threads(requested_threads)?;
    summary.validate_boundary_balance(study)?;
    let start = Instant::now();
    let (frame, trace_sha256) = trace::read(
        scratch,
        &output_name,
        study,
        &summary,
        max_steps,
        mode,
        observe,
    )?;
    let trace_duration_s = start.elapsed().as_secs_f64();
    fs::remove_dir_all(scratch.join(&output_name))
        .and_then(|()| fs::remove_file(study_path))
        .map_err(|error| format!("remove verified temporary run: {error}"))?;
    Ok((
        HydraulicRun {
            run_id: input.label.clone(),
            nx: study.nx,
            ny: study.ny,
            cells: study.h.len(),
            steps: summary.steps,
            elapsed_s: summary.elapsed_s,
            threads: summary.effective_threads.unwrap_or(1),
            cli_duration_s,
            trace_duration_s,
            study_sha256,
            trace_sha256,
            intervals: None,
            wetting_probes: Vec::new(),
            input_sha256: None,
            conservation: None,
            boundary_balance: summary.boundary_balance,
            worker_identity: None,
        },
        frame,
    ))
}
